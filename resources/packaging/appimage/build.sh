#!/bin/bash
# Bundles the release binary as an AppImage, with the libraries of the system it is built on. Meant to
# run after deb/build.sh, whose binary it reuses, on the oldest system to support.
set -euo pipefail

cd "$(dirname "$0")/../../.."
BUNDLE_DIR=src-tauri/target/release/bundle/appimage

# The bundling tools are AppImages themselves, and containers have no FUSE to mount them
export APPIMAGE_EXTRACT_AND_RUN=1

rm -rf "$BUNDLE_DIR"
pnpm tauri bundle --bundles appimage

# Named as the Debian package, instead of the product name Tauri uses
BUILT=$(ls "$BUNDLE_DIR"/*.AppImage)
APPIMAGE="$BUNDLE_DIR/strength-coach-for-garmin_${BUILT##*/Strength Coach for Garmin_}"
mv "$BUILT" "$APPIMAGE"
echo "Built $APPIMAGE"
