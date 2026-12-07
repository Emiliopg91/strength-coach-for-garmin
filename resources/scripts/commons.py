"""Project-wide path and environment constants."""

import os
from pathlib import Path

# --- Root ---
PROJ_DIR = Path(__file__).resolve().parents[2]

# --- Tauri / Rust ---
SRC_DIR = PROJ_DIR / "src"
SRC_TAURI_DIR = PROJ_DIR / "src-tauri"
SRC_TAURI_SRC_DIR = PROJ_DIR / "src-tauri/src"
CARGO_TOML_FILE = SRC_TAURI_DIR / "Cargo.toml"
CARGO_LOCK_FILE = SRC_TAURI_DIR / "Cargo.lock"
TAURI_CONF_FILE = SRC_TAURI_DIR / "tauri.conf.json"
# Where `cargo pgo test` (run by `make test`) leaves the raw profiles of the test run
PGO_PROFILES_DIR = SRC_TAURI_DIR / "target" / "pgo-profiles"
# Built by `make publish` with the publish-check profile, only to read its shared libraries
BIN_FILE = SRC_TAURI_DIR / "target" / "publish-check" / "strength-coach-for-garmin"

# --- Node / pnpm ---
PACKAGE_JSON_PATH = PROJ_DIR / "package.json"
PNPM_LOCK_FILE = PROJ_DIR / "pnpm-lock.yaml"

# --- Resources ---
RESOURCES_DIR = PROJ_DIR / "resources"
DDL_DIR = RESOURCES_DIR / "ddl"
CATALOG_TRANSLATIONS_DIR = RESOURCES_DIR / "translations" / "catalog"
EXERCISES_YAML_FILE = CATALOG_TRANSLATIONS_DIR / "exercises.yaml"
CATEGORIES_YAML_FILE = CATALOG_TRANSLATIONS_DIR / "categories.yaml"
ARCH_DIR = RESOURCES_DIR / "packaging" / "arch"
PKGBUILD_PATH = ARCH_DIR / "PKGBUILD"
INSTALL_PATH = ARCH_DIR / "strength-coach-for-garmin.install"

SCRIPTS_DIR = RESOURCES_DIR / "scripts"
SET_VERSION_SCRIPT = SCRIPTS_DIR / "set_version.py"

# Profile of the release's test run, merged and committed with the version bump
PGO_PROFILE_FILE = RESOURCES_DIR / "pgo" / "merged.profdata"

VERSIONS_DIR = RESOURCES_DIR / "versions"
CURRENT_VERSIONS_FILE = VERSIONS_DIR / "current.yaml"
PREVIOUS_VERSIONS_FILE = VERSIONS_DIR / "previous.yaml"

# --- Dist ---
DIST_DIR = PROJ_DIR / "dist"
PKGBUILD_DIST_PATH = DIST_DIR / "PKGBUILD"
INSTALL_DIST_FILE = DIST_DIR / "strength-coach-for-garmin.install"
CHANGELOG_MD_FILE = DIST_DIR / "changelog.md"

# --- Environment ---
ENV_C = {**os.environ, "LANG": "C"}
