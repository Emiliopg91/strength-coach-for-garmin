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

# Clang and lld of the LLVM rustc is built on, for the cross-language LTO (see cross_lto.sh),
# downloaded unless installed. Not fatal: without them the packages are built without it
LLVM_MAJOR=$("$HOME/.cargo/bin/rustc" -vV | sed -n 's/^LLVM version: \([0-9]*\).*/\1/p')
if [ ! -x "/usr/lib/llvm-$LLVM_MAJOR/bin/clang" ] || [ ! -x "/usr/lib/llvm-$LLVM_MAJOR/bin/ld.lld" ]; then
    # The tools llvm.sh runs, part of the download too
    if ! { apt-get install -y --no-install-recommends gnupg lsb-release software-properties-common wget &&
        curl -fsSL https://apt.llvm.org/llvm.sh | bash -s -- "$LLVM_MAJOR"; }; then
        echo "Could not download clang and lld of LLVM $LLVM_MAJOR, building without cross-language LTO" >&2
    fi
fi

NODE_VERSION=$(curl -fsSL https://nodejs.org/dist/index.json |
    python3 -c "import json,sys; print(next(r['version'] for r in json.load(sys.stdin) if r['version'].startswith('v$NODE_MAJOR.')))")
curl -fsSL "https://nodejs.org/dist/$NODE_VERSION/node-$NODE_VERSION-linux-x64.tar.xz" |
    tar -xJ -C /usr/local --strip-components=1
npm install -g pnpm@12
