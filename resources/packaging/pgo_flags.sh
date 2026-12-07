#!/bin/bash
# Prints the rustc flag to build with the PGO profile `make publish` commits, or nothing when there
# is none or this rustc can't read it (e.g. written by a newer LLVM). rustc then only warns and
# builds without it, so the profile is tried on an empty program first.
set -euo pipefail

PROFILE="$(cd "$(dirname "$0")/../.." && pwd)/resources/pgo/merged.profdata"
if [ ! -f "$PROFILE" ]; then
    echo "No PGO profile, building without it" >&2
    exit 0
fi

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
# Optimized, as the profile is only read by the optimization passes
if ! ERRORS=$(echo 'fn main() {}' | rustc -C opt-level=2 -C "profile-use=$PROFILE" --emit=obj \
    -o "$WORK/check.o" - 2>&1) || [ -n "$ERRORS" ]; then
    echo "PGO profile not usable by $(rustc --version), building without it:" >&2
    echo "$ERRORS" >&2
    exit 0
fi

echo "Building with PGO profile $PROFILE" >&2
# Absolute, as rustc runs from the folder of each crate
echo "-C profile-use=$PROFILE"
