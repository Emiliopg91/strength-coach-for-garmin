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

# Without version, so an update replaces the file and keeps what points to it, such as the autostart
# entry, and without spaces, which GitHub replaces in the names of the release files
APPIMAGE="$BUNDLE_DIR/Strength_Coach_for_Garmin.AppImage"
mv "$BUNDLE_DIR"/*.AppImage "$APPIMAGE"
echo "Built $APPIMAGE"
