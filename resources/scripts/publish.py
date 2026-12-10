import json
import os
import re
from pathlib import Path
import requests
import subprocess
import sys
import time

from commons import SET_VERSION_SCRIPT, PACKAGE_JSON_PATH, CARGO_TOML_FILE, PROJ_DIR, SRC_DIR, SRC_TAURI_SRC_DIR, PKGBUILD_PATH, PGO_PROFILES_DIR, PGO_PROFILE_FILE
from extract_dependencies import do_extract
from rust_version import required_rust_version

REPO_URL = "https://github.com/Emiliopg91/strength-coach-for-garmin"
REPO_API = "https://api.github.com/repos/Emiliopg91/strength-coach-for-garmin"
# The steps of the release workflow that publish each part of the release
RELEASE_STEPS = {
    "GitHub release": "Create GitHub release",
    "Debian package": "Upload Debian package to GitHub release",
    "RPM package": "Upload RPM package to GitHub release",
    "AppImage": "Upload AppImage to GitHub release",
}
# Unauthenticated, the GitHub API allows 60 requests an hour, which polling every 5s spends in 5
# minutes: then nothing moves until the hour is over. A token, as `gh auth token` prints, lifts it
GITHUB_TOKEN = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
POLL_SECONDS = 5


def github_get(path):
    """GET of the GitHub API, or None when it fails, as when the rate limit is hit."""
    headers = {"Accept": "application/vnd.github+json"}
    if GITHUB_TOKEN:
        headers["Authorization"] = f"Bearer {GITHUB_TOKEN}"
    try:
        r = requests.get(f"{REPO_API}/{path}", headers=headers, timeout=10)
    except requests.RequestException:
        return None
    return r.json() if r.status_code == 200 else None


def wait_until(what, check):
    """Polls `check` until it returns something, which it returns."""
    print(f"Waiting for {what}...")
    t0 = time.time()
    while True:
        result = check()
        if result:
            print(f"✅ {what} after {int(time.time() - t0)}s")
            return result
        time.sleep(POLL_SECONDS)


def find_release_run(sha):
    """The run of the release workflow the push of `sha` started, once GitHub lists it."""
    runs = github_get(f"actions/runs?head_sha={sha}&event=push")
    return next((r for r in runs["workflow_runs"] if r["name"] == "Release"), None) if runs else None


def run_jobs(run_id):
    """The jobs of the run, or None when the API fails. Exits when a job failed or was cancelled."""
    jobs = github_get(f"actions/runs/{run_id}/jobs")
    if not jobs:
        return None
    for job in jobs["jobs"]:
        failed = next((s["name"] for s in job["steps"] if s["conclusion"] in ("failure", "cancelled")), None)
        if failed or job["conclusion"] in ("failure", "cancelled"):
            print(f"❌ Job '{job['name']}' failed at step '{failed}': {job['html_url']}")
            sys.exit(1)
    return jobs["jobs"]


def step_succeeded(jobs, step_name):
    """Whether a job of `jobs` ran the step well. Exits when it was skipped."""
    for job in jobs or []:
        step = next((s for s in job["steps"] if s["name"] == step_name), None)
        if step and step["conclusion"] == "skipped":
            print(f"❌ Step '{step_name}' was skipped: {job['html_url']}")
            sys.exit(1)
        if step and step["conclusion"] == "success":
            return True
    return False


def aur_published(version):
    """Whether AUR serves `version` of the package."""
    try:
        r = requests.get("https://aur.archlinux.org/rpc/?v=5&type=info&arg=strength-coach-for-garmin", timeout=10)
    except requests.RequestException:
        return False
    # Empty until the first release of the package reaches AUR
    results = r.json()["results"] if r.status_code == 200 else []
    return bool(results) and results[0]["Version"].startswith(f"{version}-1")


def llvm_profdata():
    """`llvm-profdata` of rustc's LLVM (llvm-tools-preview) when installed, else the one in PATH."""
    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    host = subprocess.check_output(["rustc", "--print", "host-tuple"], text=True).strip()
    bundled = Path(sysroot) / "lib" / "rustlib" / host / "bin" / "llvm-profdata"
    return str(bundled) if bundled.exists() else "llvm-profdata"


def merge_pgo_profile():
    """Merges the raw profiles of the `just pgo` run into `PGO_PROFILE_FILE`, if it left any."""
    raw_profiles = sorted(PGO_PROFILES_DIR.glob("*.profraw"))
    if not raw_profiles:
        print(f"No PGO profiles in {PGO_PROFILES_DIR}, the PGO profile is left as it was")
        return False
    print(f"Merging {len(raw_profiles)} PGO profiles into {PGO_PROFILE_FILE}...")
    PGO_PROFILE_FILE.parent.mkdir(parents=True, exist_ok=True)
    subprocess.check_call([llvm_profdata(), "merge", "-o", PGO_PROFILE_FILE, *raw_profiles])
    return True


if __name__ == "__main__":
    if subprocess.check_output(["git", "branch", "--show-current"], text=True).strip() != "main":
        print("ERROR: Releases are only allowed in main branch")
        sys.exit(1)

    # The PGO profile of an interrupted run is regenerated below
    changes = subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=all", "--", ":(top)", f":(exclude,top){PGO_PROFILE_FILE.relative_to(PROJ_DIR)}"], text=True)
    if len(changes.strip().splitlines()) > 0:
        print("ERROR: The repository has uncommited changes")
        sys.exit(1)

    todos = {}
    for file in [*SRC_TAURI_SRC_DIR.rglob("*.rs"), *SRC_DIR.rglob("*.ts"), *SRC_DIR.rglob("*.tsx")]:
        with open(file, "r", encoding="utf-8") as f:
            local_todo = []
            for i, line in enumerate(f, start=1):
                if "TODO" in line:
                    local_todo.append((i, line.rstrip()))
            if len(local_todo) > 0:
                todos[str(file).replace(str(PROJ_DIR),"")[1:]]=local_todo

    if todos:
        print("TODOs not allowed in release, found:")
        for file,todos in todos.items():
            print(f"    {file}")
            for line_num, line_content in todos:
                print(f"        Line {str(line_num).ljust(4, " ")} -> {line_content}")
            print("")
        sys.exit(1)

    # Cheapest checks first, so a failure shows up before the long compilations.
    # eslint --fix and tsc, before formatting so its fixes go in the same commit
    subprocess.check_call(["pnpm", "lint"])
    subprocess.check_call(["pnpm", "prettier", "--write", SRC_DIR])
    subprocess.check_call(["cargo", "fmt"], cwd=SRC_TAURI_SRC_DIR)

    if len(subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=no"], text=True).strip().splitlines()) > 0:
        subprocess.check_call(["git", "commit", "-am", "[chore] Check and format before release"])

    # Same command as `just lint`, so it reuses its cache
    subprocess.check_call(
        ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
        cwd=CARGO_TOML_FILE.parent,
    )

    subprocess.check_call(["just", "test"])
    # The profile of an instrumented release run goes in the release commit. `just pgo` clears the
    # profiles of older runs before
    subprocess.check_call(["just", "pgo"])
    pgo = merge_pgo_profile()

    # The AUR package is built from source: this binary only feeds `ldd` for the PKGBUILD
    # dependencies, so it skips LTO and bundling. It still builds the release code paths
    subprocess.check_call(["pnpm", "build"])
    subprocess.check_call(
        ["mold", "--run", "cargo", "build", "--profile", "publish-check", "--features", "tauri/custom-protocol"],
        cwd=CARGO_TOML_FILE.parent,
    )

    dependencies = do_extract()
    rust_version, rust_version_package = required_rust_version()
    print(f"Rust {'.'.join(map(str, rust_version))} required by {rust_version_package}")
    with open(PKGBUILD_PATH, "r", encoding="utf-8") as f:
        lines = f.readlines()
    for idx,line in enumerate(lines):
        if line.startswith("makedepends=("):
            # Arch versions rust with epoch 1: without it any version would satisfy the constraint
            lines[idx] = re.sub(
                r"'rust(>=[^']*)?'",
                f"'rust>=1:{'.'.join(map(str, rust_version))}'",
                line,
            )
        if line.startswith("depends=("):
            deps_str = ""
            for dep in dependencies:
                deps_str = deps_str + f"'{dep}' "
            if deps_str.endswith(" "):
                deps_str = deps_str[0:-1]
            lines[idx] = f"depends=({deps_str})\n"
    with open(PKGBUILD_PATH, "w", encoding="utf-8") as f:
        f.write("".join(lines))

    if len(subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=no"], text=True).strip().splitlines()) > 0:
        subprocess.check_call(["git", "commit", "-am", "[chore] Update PKGBUILD"])

    subprocess.check_call(["python", SET_VERSION_SCRIPT])

    with open(PACKAGE_JSON_PATH, "r", encoding="utf-8") as f:
        version = json.load(f)["version"]

    if pgo:
        # Untracked until the first release that includes it, which `commit -a` would leave out
        subprocess.check_call(["git", "add", PGO_PROFILE_FILE])
    subprocess.check_call(["git", "commit", "-am", f"[release] {version}"])
    subprocess.check_call(["git", "push"])

    sha = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    if not GITHUB_TOKEN:
        print("⚠️ No GITHUB_TOKEN nor GH_TOKEN: the GitHub API allows 60 requests an hour, about 5 minutes of checks")
    run = wait_until("the release workflow to start", lambda: find_release_run(sha))
    print(f"Release workflow: {run['html_url']}")
    # Checked together, each marked done as soon as it is out: the release job creates the GitHub
    # release and pushes the PKGBUILD to AUR, the packages are built from the tag later
    checks = {name: (lambda jobs, step=step: step_succeeded(jobs, step)) for name, step in RELEASE_STEPS.items()}
    checks["AUR package"] = lambda jobs: aur_published(version)
    print(f"Waiting for {', '.join(checks)}...")
    t0 = time.time()
    while checks:
        jobs = run_jobs(run["id"])
        for name, check in list(checks.items()):
            if check(jobs):
                print(f"✅ {name} published after {int(time.time() - t0)}s")
                del checks[name]
        if checks:
            time.sleep(POLL_SECONDS)
    print(f"✅ {version} published in {REPO_URL}/releases/tag/{version}")

    subprocess.check_call(["git", "pull"])
