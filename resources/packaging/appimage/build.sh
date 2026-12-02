#!/bin/bash
# Bundles the release binary as an AppImage, with the libraries of the system it is built on, and the
# .zsync file that lets tools such as AppImageUpdate download only what changed. Meant to run after
# deb/build.sh, whose binary it reuses, on the oldest system to support.
set -euo pipefail

cd "$(dirname "$0")/../../.."
BUNDLE_DIR=src-tauri/target/release/bundle/appimage
# Without version, so an update replaces the file and keeps what points to it, such as the autostart
# entry, and without spaces, which GitHub replaces in the names of the release files
NAME=Strength_Coach_for_Garmin.AppImage

# The bundling tools are AppImages themselves, and containers have no FUSE to mount them
export APPIMAGE_EXTRACT_AND_RUN=1

# Embedded in the AppImage: where to find the .zsync file of the latest GitHub release. Read by the
# linuxdeploy plugin, under either name depending on its version
export LDAI_UPDATE_INFORMATION="gh-releases-zsync|Emiliopg91|strength-coach-for-garmin|latest|$NAME.zsync"
export UPDATE_INFORMATION="$LDAI_UPDATE_INFORMATION"

rm -rf "$BUNDLE_DIR"
pnpm tauri bundle --bundles appimage

mv "$BUNDLE_DIR"/*.AppImage "$BUNDLE_DIR/$NAME"

cd "$BUNDLE_DIR"
# The bundler ignores the update information silently if the variable is renamed. With the variable
# to extract and run, the AppImage would launch the app instead of answering
if [ "$(env -u APPIMAGE_EXTRACT_AND_RUN "./$NAME" --appimage-updateinformation)" != "$UPDATE_INFORMATION" ]; then
    echo "The AppImage has no update information" >&2
    exit 1
fi

# Generated after the renaming, as it holds the name of the file to download
rm -f ./*.zsync
zsyncmake -u "$NAME" -o "$NAME.zsync" "$NAME"
echo "Built $BUNDLE_DIR/$NAME and its .zsync"
