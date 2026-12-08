#!/bin/bash
# Sourced before a release build: sets up cross-language LTO, so the linker optimizes the Rust code
# together with the C the dependencies build with `cc` (SQLite above all, called once per row). The C
# is compiled to bitcode by clang and lld links both. Their LLVM must be the one rustc is built on,
# as older LLVM can't read newer bitcode: without such clang and lld, the build goes on without it.
# Sets XLTO=1 when enabled.

XLTO=0

cross_lto_setup() {
    local llvm clang lld
    llvm=$(rustc -vV | sed -n 's/^LLVM version: \([0-9]*\).*/\1/p')

    # Debian and Ubuntu (apt.llvm.org) keep each version apart, Arch has the one rustc uses
    for clang in "/usr/lib/llvm-$llvm/bin/clang" clang; do
        clang=$(command -v "$clang") || continue
        [ "$("$clang" -dumpversion | cut -d. -f1)" = "$llvm" ] && break
        clang=
    done
    for lld in "/usr/lib/llvm-$llvm/bin/ld.lld" ld.lld; do
        lld=$(command -v "$lld") || continue
        "$lld" --version | grep -q "^LLD $llvm\." && break
        lld=
    done
    if [ -z "$clang" ] || [ -z "$lld" ]; then
        echo "No clang and lld of LLVM $llvm, building without cross-language LTO" >&2
        return
    fi

    echo "Cross-language LTO with $clang and $lld (LLVM $llvm)" >&2
    export CC="$clang" CXX="${clang}++"
    export CFLAGS="${CFLAGS:-} -flto=thin" CXXFLAGS="${CXXFLAGS:-} -flto=thin"
    # lld, which has LLVM's LTO built in, instead of mold, which would need the gold plugin
    export RUSTFLAGS="${RUSTFLAGS:-} -C linker-plugin-lto -C linker=$clang -C link-arg=--ld-path=$lld"
    # The whole LTO in lld, at O3 (its default is O2), instead of rustc's fat LTO first: running the
    # optimization pipeline twice adds a second "CG Profile" module flag under PGO, which the
    # verifier rejects ("module flag identifiers must be unique")
    export CARGO_PROFILE_RELEASE_LTO=off
    export RUSTFLAGS="$RUSTFLAGS -C link-arg=-Wl,--lto-O3"
    XLTO=1
}

cross_lto_setup
unset -f cross_lto_setup
