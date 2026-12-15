set shell := ["bash", "-euo", "pipefail", "-c"]
set quiet

# Runs the app in dev mode, with verbose logs. The first recipe, so `just` alone runs it; `just --list`
# lists them all
run:
    RUSTC_WRAPPER=sccache mold --run pnpm tauri dev -- -- -v

# Builds the release bundle, with cross-language LTO with the bundled C code when clang matches the
# LLVM of rustc
build:
    eval "$(resources/packaging/xlto_env.sh)" && mold --run pnpm tauri build

# Frontend and backend tests
test:
    pnpm test
    cd src-tauri && RUSTC_WRAPPER=sccache mold --run cargo test --lib --bins --tests

# Regenerates the TypeScript bindings in src/utils/backend from the backend sources, without
# starting the app
bindings:
    cd src-tauri && UPDATE_BINDINGS=1 RUSTC_WRAPPER=sccache mold --run cargo test --lib tests::bindings

# Gathers the PGO profile `just publish` merges and commits: the release binary, built as the
# release but instrumented (Rust, and the bundled C code when clang matches the LLVM of rustc), runs
# the workload of src-tauri/src/pgo.rs. Built as the release because the profile names each Rust
# function after its crate, which cargo hashes from the features and targets of the build
pgo:
    #!/usr/bin/env bash
    set -euo pipefail
    PROFILES="$PWD/src-tauri/target/pgo-profiles"
    export RUSTFLAGS="${RUSTFLAGS:-} -Cprofile-generate=$PROFILES"
    eval "$(resources/packaging/xlto_env.sh --pgo-generate "$PROFILES")"
    RUSTC_WRAPPER=sccache mold --run pnpm tauri build --no-bundle
    # Left by the build scripts and proc macros, instrumented too as there is no --target
    rm -rf -- "${PROFILES:?}"
    src-tauri/target/release/strength-coach-for-garmin --pgo-workload src-tauri/src/tests/fixtures

# eslint, tsc and clippy
lint:
    echo "Linting frontend"
    pnpm lint
    echo "Linting macros project"
    cd src-tauri-macros && cargo clippy
    echo "Linting backend"
    cd src-tauri && RUSTC_WRAPPER=sccache cargo clippy --all-targets

clean:
    rm -Rf node_modules dist
    cd src-tauri && cargo clean

# Installs the build and runtime dependencies of the AUR package
setup-toolchain:
    paru -S $(source resources/packaging/arch/PKGBUILD && printf "%s " "${makedepends[@]}" "${depends[@]}")

# Updates the dependencies
update:
    python resources/scripts/update-dependencies.py

# Updates the exercise catalog
catalog:
    python resources/scripts/update-catalog.py

# Checks, tests and commits a new version, which the CI then releases
publish:
    RUSTC_WRAPPER=sccache python resources/scripts/publish.py

# Generates the release artifacts (run by the CI)
release:
    python resources/scripts/release.py

# Copies the files of a plugged device into ./dump
dump:
    ./src-tauri/target/debug/strength-coach-for-garmin --dump

# Dumps the content of FIT files
decode +files:
    ./src-tauri/target/debug/strength-coach-for-garmin --decode {{files}}

dev:
    rm -Rf ~/.local/share/strength-coach-for-garmin/profiles/develop
    cp -R ~/.local/share/strength-coach-for-garmin/profiles/${USER} ~/.local/share/strength-coach-for-garmin/profiles/develop
    ST4G_PROFILE=develop {{just_executable()}} run
