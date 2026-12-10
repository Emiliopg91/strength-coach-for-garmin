#!/bin/bash
# Installs what the build.sh of deb, rpm and appimage need on a bare Debian or Ubuntu system (run as
# root): the Tauri build dependencies, Rust through rustup, Node.js and pnpm.
set -euo pipefail

NODE_MAJOR=26

export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends \
    build-essential ca-certificates curl dpkg-dev file git pkg-config python3 xz-utils \
    libdbus-1-dev libgtk-3-dev librsvg2-dev libsoup-3.0-dev libssl-dev libwebkit2gtk-4.1-dev \
    libxdo-dev
# Only for the AppImage: the tools its bundler runs
apt-get install -y --no-install-recommends \
    desktop-file-utils libgdk-pixbuf2.0-bin libglib2.0-bin patchelf wget zsync

curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable

# clang, lld and llvm-ar of the LLVM version rustc uses, for cross-language LTO and PGO of the bundled
# C code (xlto_env.sh), under the plain names it looks for. Optional: without them the build only
# leaves the C code out
LLVM_MAJOR=$("$HOME/.cargo/bin/rustc" -vV | sed -n 's/^LLVM version: \([0-9]*\).*/\1/p')
apt-get install -y --no-install-recommends gnupg lsb-release software-properties-common wget
if curl -fsSL https://apt.llvm.org/llvm.sh | bash -s -- "$LLVM_MAJOR" &&
    apt-get install -y --no-install-recommends "clang-$LLVM_MAJOR" "lld-$LLVM_MAJOR" "llvm-$LLVM_MAJOR"; then
    for tool in clang clang++ ld.lld llvm-ar; do
        ln -sf "/usr/lib/llvm-$LLVM_MAJOR/bin/$tool" /usr/local/bin/
    done
else
    echo "No LLVM $LLVM_MAJOR packages for this system, building without cross-language LTO" >&2
fi

NODE_VERSION=$(curl -fsSL https://nodejs.org/dist/index.json |
    python3 -c "import json,sys; print(next(r['version'] for r in json.load(sys.stdin) if r['version'].startswith('v$NODE_MAJOR.')))")
curl -fsSL "https://nodejs.org/dist/$NODE_VERSION/node-$NODE_VERSION-linux-x64.tar.xz" |
    tar -xJ -C /usr/local --strip-components=1
npm install -g pnpm@12
