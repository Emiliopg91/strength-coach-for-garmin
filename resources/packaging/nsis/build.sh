#!/bin/bash
# Builds the release binary for 64-bit Windows, the only one supported, and bundles it as an NSIS
# installer, 64-bit as well, for the current user so it needs no administrator. Run on Windows from
# Git Bash, or on Linux with `--runner cargo-xwin`: the arguments are passed to `tauri build`. Needs an
# NSIS with the amd64 stubs, which the official one for Windows lacks: the AUR package or that of
# https://github.com/negrutiu/nsis, in PATH or in NSIS_PATH.
# Without the PGO profile: it is gathered on Linux, whose functions have other names.
set -euo pipefail

cd "$(dirname "$0")/../../.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' src-tauri/Cargo.toml | head -n1)
TARGET=x86_64-pc-windows-msvc
OUT_DIR="${CARGO_TARGET_DIR:-src-tauri/target}/$TARGET/release/bundle/nsis"

rm -rf "$OUT_DIR"
pnpm tauri build --target "$TARGET" "$@"

# Named after the package, as the rest of them, instead of the product name Tauri uses
INSTALLER="$OUT_DIR/strength-coach-for-garmin_${VERSION}_x64-setup.exe"
mv "$OUT_DIR"/*-setup.exe "$INSTALLER"
echo "Built $INSTALLER"
