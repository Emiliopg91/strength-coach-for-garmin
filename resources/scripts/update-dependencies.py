import json
import subprocess
import sys
import toml
import yaml

from commons import SRC_TAURI_DIR, PACKAGE_JSON_PATH, PNPM_LOCK_FILE, CARGO_TOML_FILE, CURRENT_VERSIONS_FILE, CARGO_LOCK_FILE


if len(subprocess.check_output(["git", "status", "--porcelain"], text=True).strip().splitlines()) > 0:
    print("ERROR: The repository has uncommited changes")
    sys.exit(1)

subprocess.run(["pnpm", "update"], check=True)
subprocess.run(["cargo", "update"], check=True, cwd=SRC_TAURI_DIR)

node_packages = {}
with open(PACKAGE_JSON_PATH, "r", encoding="utf-8") as f:
    package_json = json.load(f)
with open(PNPM_LOCK_FILE, "r", encoding="utf-8") as f:
    content = yaml.safe_load(f)
    for package in content["packages"]:
        sep=package.rfind("@")
        name = package[0:sep]
        version = package[sep+1:]
        if name in package_json["dependencies"] or name in package_json["devDependencies"]:
            node_packages[name] = version


rust_packages = {}
with open(CARGO_TOML_FILE, "r", encoding="utf-8") as f:
    cargo_toml = toml.load(f)
# Those of every platform
tables = [cargo_toml, *cargo_toml["target"].values()]
direct = {name for table in tables for kind in ("dependencies", "build-dependencies") for name in table.get(kind, {})}
with open(CARGO_LOCK_FILE, "r", encoding="utf-8") as f:
    packages = toml.load(f)["package"]
# The project lists its dependencies as "<name>", plus " <version>" if the lock has several
root = next(p for p in packages if p["name"] == cargo_toml["package"]["name"])
for dependency in root["dependencies"]:
    name, _, version = dependency.partition(" ")
    if name in direct:
        rust_packages[name] = version or next(p["version"] for p in packages if p["name"] == name)


versions = {
    "node": node_packages,
    "rust": rust_packages
}
with open(CURRENT_VERSIONS_FILE, "w", encoding="utf-8") as f:
    yaml.safe_dump(versions,f)

