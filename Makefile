
run:
	@RUSTC_WRAPPER=sccache mold --run pnpm tauri dev -- -- -v

build:
	@# Cross-language LTO with the bundled C code when clang matches the LLVM of rustc
	@eval "$$(resources/packaging/xlto_env.sh)" && mold --run pnpm tauri build

lint:
	@echo "Linting frontend"
	@pnpm lint
	@echo "Linting macros project"
	@cd src-tauri-macros && cargo clippy
	@echo "Linting backend"
	@cd src-tauri && RUSTC_WRAPPER=sccache cargo clippy --all-targets

clean:
	@rm -Rf node_modules dist && cd src-tauri && cargo clean

release:
	@python resources/scripts/release.py 

setup-toolchain:
	@paru -S $(shell bash -c 'source resources/packaging/arch/PKGBUILD && printf "%s " "$${makedepends[@]}" "$${depends[@]}"')

update:
	@python resources/scripts/update-dependencies.py

catalog:
	@python resources/scripts/update-catalog.py

publish:
	@RUSTC_WRAPPER=sccache python resources/scripts/publish.py

test:
	@pnpm test
	@cd src-tauri && RUSTC_WRAPPER=sccache mold --run cargo test --lib --bins --tests

pgo:
	@# The tests instrumented for PGO, Rust and the bundled C code when clang matches the LLVM of
	@# rustc: `make publish` merges and commits the profiles they leave
	@cargo pgo --version >/dev/null 2>&1 || { echo "cargo-pgo not installed: cargo install cargo-pgo"; exit 1; }
	@pnpm test
	@cd src-tauri && eval "$$(../resources/packaging/xlto_env.sh --pgo-generate "$$PWD/target/pgo-profiles")" && \
		RUSTC_WRAPPER=sccache mold --run cargo pgo test -- --lib --bins --tests

dump:
	@./src-tauri/target/debug/strength-coach-for-garmin --dump

decode:
	@test -n "$(FILE)" || { echo "Usage: make decode FILE=<path.fit> [FILE=\"a.fit b.fit\"]"; exit 1; }
	@./src-tauri/target/debug/strength-coach-for-garmin --decode $(FILE)