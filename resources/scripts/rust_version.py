"""
Minimum Rust version that builds the project: the highest one required by any crate of the
dependency graph (the project itself included), from `cargo metadata`.
"""
import json
import subprocess

from commons import CARGO_TOML_FILE

# Rust version each edition was stabilized in: the minimum for crates that declare no rust-version
EDITION_RUST_VERSIONS = {
    "2015": (1, 0),
    "2018": (1, 31),
    "2021": (1, 56),
    "2024": (1, 85),
}

# The PKGBUILD only builds for this platform, so crates of other platforms don't count
TARGET = "x86_64-unknown-linux-gnu"


def parse_version(version: str) -> tuple[int, ...]:
    return tuple(int(part) for part in version.split("."))


def required_rust_version() -> tuple[tuple[int, ...], str]:
    """
    Highest Rust version required by the crates built, with the crate requiring it.
    """
    metadata = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET],
            cwd=CARGO_TOML_FILE.parent,
            text=True,
        )
    )
    # Only the packages of the resolved graph, not every one Cargo.lock lists
    resolved = {node["id"] for node in metadata["resolve"]["nodes"]}

    required = ((0,), "")
    for package in metadata["packages"]:
        if package["id"] not in resolved:
            continue
        version = max(
            parse_version(package["rust_version"]) if package.get("rust_version") else (0,),
            EDITION_RUST_VERSIONS.get(package["edition"], (0,)),
        )
        if version > required[0]:
            required = (version, f"{package['name']} {package['version']}")
    return required


if __name__ == "__main__":
    version, package = required_rust_version()
    print(f"{'.'.join(map(str, version))} (required by {package})")
