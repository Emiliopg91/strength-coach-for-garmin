#!/bin/bash
# Builds the Debian package with the real dependencies of the binary: the shared libraries it links
# (resolved by dpkg-shlibdeps against the system it is built on) plus the commands it spawns, listed
# in tauri.conf.json. Meant to run on the oldest system to support (see the release workflow).
set -euo pipefail

cd "$(dirname "$0")/../../.."
CONF=src-tauri/tauri.conf.json
BIN=src-tauri/target/release/strength-coach-for-garmin

# Profile of the tests, committed by `just publish` when it has cargo-pgo, if this rustc reads it
RUSTFLAGS="${RUSTFLAGS:-} $(resources/packaging/pgo_flags.sh)"
export RUSTFLAGS
# Cross-language LTO with the bundled C code when clang matches the LLVM of rustc
eval "$(resources/packaging/xlto_env.sh)"

pnpm install --frozen-lockfile
pnpm tauri build --no-bundle

# dpkg-shlibdeps needs a debian/control in the working dir
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/debian"
printf 'Source: strength-coach-for-garmin\n\nPackage: strength-coach-for-garmin\nArchitecture: any\n' >"$WORK/debian/control"
SHLIBS=$(cd "$WORK" && dpkg-shlibdeps -O -e "$OLDPWD/$BIN" 2>/dev/null | sed -n 's/^shlibs:Depends=//p')
echo "Shared library dependencies: $SHLIBS"

# The config merge replaces arrays, so the command dependencies are carried over
OVERRIDE=$(SHLIBS="$SHLIBS" python3 - "$CONF" <<'PY'
import json, os, sys
deps = json.load(open(sys.argv[1]))["bundle"]["linux"]["deb"]["depends"]
deps += [d.strip() for d in os.environ["SHLIBS"].split(",") if d.strip()]
print(json.dumps({"bundle": {"linux": {"deb": {"depends": deps}}}}))
PY
)

pnpm tauri bundle --bundles deb --config "$OVERRIDE"

# Named after the package, as Debian tools expect, instead of the product name Tauri uses
BUILT=$(ls src-tauri/target/release/bundle/deb/*.deb)
DEB="$(dirname "$BUILT")/$(dpkg-deb --field "$BUILT" Package)_$(dpkg-deb --field "$BUILT" Version)_$(dpkg-deb --field "$BUILT" Architecture).deb"
mv "$BUILT" "$DEB"
dpkg-deb --field "$DEB" Depends
echo "Built $DEB"
