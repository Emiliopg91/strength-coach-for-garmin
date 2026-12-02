#!/bin/bash
# Bundles the release binary as an RPM package with its real dependencies: the shared libraries it
# links and the glibc version it needs, plus the commands it and its launcher spawn, listed in
# tauri.conf.json. They are required by library or file name unless the package has the same name in
# Fedora and openSUSE. Meant to run after deb/build.sh, whose binary it reuses.
set -euo pipefail

cd "$(dirname "$0")/../../.."
CONF=src-tauri/tauri.conf.json
BIN=src-tauri/target/release/strength-coach-for-garmin
BUNDLE_DIR=src-tauri/target/release/bundle/rpm

# The config merge replaces arrays, so the command dependencies are carried over
OVERRIDE=$(python3 - "$CONF" "$BIN" <<'PY'
import json, re, subprocess, sys

conf, binary = sys.argv[1:]
deps = json.load(open(conf))["bundle"]["linux"]["rpm"]["depends"]

dynamic = subprocess.check_output(["readelf", "-dW", binary], text=True)
# The loader comes with glibc, and Tauri adds GTK and WebKitGTK by itself
deps += [
    f"{lib}()(64bit)"
    for lib in re.findall(r"\(NEEDED\).*\[(.+)\]", dynamic)
    if not lib.startswith(("ld-linux", "libgtk-3.", "libwebkit2gtk-"))
]

versions = subprocess.check_output(["readelf", "-VW", binary], text=True)
glibc = max(re.findall(r"GLIBC_(\d+)\.(\d+)", versions), key=lambda v: tuple(map(int, v)))
deps.append(f"libc.so.6(GLIBC_{'.'.join(glibc)})(64bit)")

print(json.dumps({"bundle": {"linux": {"rpm": {"depends": deps}}}}))
PY
)
echo "Dependencies: $OVERRIDE"

rm -rf "$BUNDLE_DIR"
pnpm tauri bundle --bundles rpm --config "$OVERRIDE"

# Named after the package, as RPM tools expect, instead of the product name Tauri uses
BUILT=$(ls "$BUNDLE_DIR"/*.rpm)
RPM="$BUNDLE_DIR/strength-coach-for-garmin-${BUILT##*/Strength Coach for Garmin-}"
mv "$BUILT" "$RPM"
echo "Built $RPM"
