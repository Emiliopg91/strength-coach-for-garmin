#!/bin/bash
# Prints the exports to build with cross-language LTO: the C code built from source (the bundled
# SQLite and aws-lc, the TLS crypto of rustls) is compiled by clang to LLVM bitcode and optimized at
# link time together with the Rust code, so calls between them can be inlined. The C code also gets
# the PGO profile `just publish` commits, when clang can read it. Use it as
# `eval "$(resources/packaging/xlto_env.sh)"` after setting RUSTFLAGS, CFLAGS and CXXFLAGS.
#
# With `--pgo-generate <dir>` it prints instead the exports to instrument the C code for PGO, so the
# instrumented Rust build of `just pgo` writes its counters to the profiles in <dir> too.
#
# Prints nothing in either mode, and the build leaves the C code out and keeps the fat LTO of the
# release profile, unless clang, llvm-ar and a linker able to do LTO are installed and clang uses
# the same LLVM major version as rustc: the linker can't read bitcode written by a newer LLVM, nor
# rustc's profiling runtime the counters of another LLVM.
#
# The linker does ThinLTO over the Rust and the C code: rustc builds without LTO of its own
# (CARGO_PROFILE_RELEASE_LTO=off) and the C code gets -flto=thin. With the fat LTO of the release
# profile rustc would run the LTO passes before the linker runs them again: with PGO, both add the
# "CG Profile" flag and lld rejects the module. As cargo hashes the LTO setting into the crate names
# the Rust profile is keyed by, `--pgo-generate` sets it too, so the profile matches the build.
#
# Static C functions are named in the profile after the source path the build script gave clang:
# relative for SQLite, so they match on any machine, but absolute for aws-lc, whose static functions
# only match when the crates sit in the same folder as when the profile was made.
set -euo pipefail
skip() { echo "Leaving the C code out of LTO and PGO: $1" >&2; exit 0; }
command -v clang >/dev/null || skip "clang not installed"
RUST_LLVM=$(rustc -vV | sed -n 's/^LLVM version: \([0-9]*\).*/\1/p')
CLANG_LLVM=$(clang -dumpversion | cut -d. -f1)
[ "$RUST_LLVM" = "$CLANG_LLVM" ] || skip "rustc uses LLVM $RUST_LLVM and clang LLVM $CLANG_LLVM"
# The LLVM triple of rustc, not its host name: distributions patch it (Arch uses x86_64-pc-linux-gnu)
# and the linker warns when the modules it merges have different triples
TARGET=$(echo '' | rustc --crate-type=lib --crate-name=triple --emit=llvm-ir -o - - |
    sed -n 's/^target triple = "\(.*\)"/\1/p')
[ -n "$TARGET" ] || skip "can't read the LLVM target triple of rustc"

command -v llvm-ar >/dev/null || skip "llvm-ar not installed"
# mold, the linker of the other builds, needs the LLVM plugin, which clang hands it when linking
# with -flto. lld reads bitcode by itself, but `mold --run` (just build) would turn it into mold.
if command -v mold >/dev/null && [ -f "$(dirname "$(readlink -f "$(command -v clang)")")/../lib/LLVMgold.so" ]; then
    LINK_ARGS="-Clink-arg=-fuse-ld=mold -Clink-arg=-flto"
elif command -v ld.lld >/dev/null; then
    LINK_ARGS="-Clink-arg=-fuse-ld=lld"
else
    skip "neither lld nor mold with the LLVM plugin (LLVMgold.so) installed"
fi
if [ "${1:-}" = "--pgo-generate" ]; then
    [ -n "${2:-}" ] || { echo "Usage: $0 --pgo-generate <profiles dir>" >&2; exit 1; }
    echo "Instrumenting the C code for PGO (LLVM $RUST_LLVM)" >&2
    C_PGO="--target=$TARGET -fprofile-generate=$2"
    cat <<EOF
export CARGO_PROFILE_RELEASE_LTO=off
export CC=clang
export CXX=clang++
export CFLAGS="${CFLAGS:-} $C_PGO"
export CXXFLAGS="${CXXFLAGS:-} $C_PGO"
EOF
    exit 0
fi

# Same CPU as the Rust code: code built for more CPU features than its caller can't be inlined there
MARCH=""
case "${RUSTFLAGS:-}" in *target-cpu=native*) MARCH="-march=native" ;; esac
C_FLAGS="-flto=thin --target=$TARGET $MARCH"

PROFILE="$(cd "$(dirname "$0")/../.." && pwd)/resources/pgo/merged.profdata"
# The profile holds every Rust function too, and the C functions not run by the tests: only
# a profile clang can't read is worth a warning
PGO_FLAGS="-fprofile-use=$PROFILE -Wno-profile-instr-unprofiled -Wno-profile-instr-out-of-date"
if [ -f "$PROFILE" ]; then
    WORK=$(mktemp -d)
    trap 'rm -rf "$WORK"' EXIT
    if ERRORS=$(echo 'int main(void) { return 0; }' | clang -x c -O2 $PGO_FLAGS -c -o "$WORK/check.o" - 2>&1) \
        && [ -z "$ERRORS" ]; then
        C_FLAGS="$C_FLAGS $PGO_FLAGS"
        echo "Building the C code with PGO profile $PROFILE" >&2
    else
        echo "PGO profile not usable by clang $(clang -dumpversion), building the C code without it:" >&2
        echo "$ERRORS" >&2
    fi
fi

echo "Building with cross-language LTO (LLVM $RUST_LLVM)" >&2
cat <<EOF
export CARGO_PROFILE_RELEASE_LTO=off
export CC=clang
export CXX=clang++
export AR=llvm-ar
export CFLAGS="${CFLAGS:-} $C_FLAGS"
export CXXFLAGS="${CXXFLAGS:-} $C_FLAGS"
export RUSTFLAGS="${RUSTFLAGS:-} -Clinker-plugin-lto -Clinker=clang $LINK_ARGS"
EOF
