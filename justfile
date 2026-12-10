set shell := ["bash", "-euo", "pipefail", "-c"]
set quiet

# Lists the recipes
_default:
    just --list --unsorted

# Runs the app in dev mode, with verbose logs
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

# The tests instrumented for PGO, Rust and the bundled C code when clang matches the LLVM of rustc:
# `just publish` merges and commits the profiles they leave
pgo:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo pgo --version >/dev/null 2>&1 || { echo "cargo-pgo not installed: cargo install cargo-pgo"; exit 1; }
    pnpm test
    cd src-tauri
    eval "$(../resources/packaging/xlto_env.sh --pgo-generate "$PWD/target/pgo-profiles")"
    RUSTC_WRAPPER=sccache mold --run cargo pgo test -- --lib --bins --tests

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
