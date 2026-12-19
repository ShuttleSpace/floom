#!/usr/bin/env python3
"""Check repository metadata, root package coverage and satellite CI coverage."""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REQUIRED_REPOSITORY = "https://github.com/ShuttleSpace/floom"
WORKSPACES = [
    "Cargo.toml",
    "crates/ecosystem/plugins/Cargo.toml",
    "crates/ecosystem/floom-ui/Cargo.toml",
    "crates/ecosystem/floom-editor/Cargo.toml",
]


def metadata(manifest: str) -> dict:
    out = subprocess.check_output(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--manifest-path", manifest],
        cwd=ROOT,
        text=True,
        stderr=subprocess.DEVNULL,
    )
    return json.loads(out)


def packages_in_list(text: str, start: str, end: str) -> set[str]:
    body = text.split(start, 1)[1].split(end, 1)[0]
    return set(re.findall(r"--package=([A-Za-z0-9_-]+)", body))


def main() -> int:
    errors: list[str] = []
    root_pkgs = set()
    all_count = 0
    for manifest in WORKSPACES:
        data = metadata(manifest)
        all_count += len(data["packages"])
        for pkg in data["packages"]:
            repo = pkg.get("repository")
            if repo != REQUIRED_REPOSITORY:
                errors.append(f"{manifest}: {pkg['name']} repository is {repo!r}, expected {REQUIRED_REPOSITORY!r}")
            license = pkg.get("license")
            if license != "MIT":
                errors.append(f"{manifest}: {pkg['name']} license is {license!r}, expected 'MIT'")
        if manifest == "Cargo.toml":
            root_pkgs = {pkg["name"] for pkg in data["packages"]}

    # Every root package outside examples is on the 2.0 lint/test track, and
    # both lists agree with each other (the detailed pairwise check is parity).
    examples = {
        pkg["name"]
        for pkg in metadata("Cargo.toml")["packages"]
        if "/examples/" in pkg["manifest_path"].replace("\\", "/")
    }
    expected = root_pkgs - examples
    gate = (ROOT / "scripts/gate.sh").read_text()
    ci = (ROOT / ".github/workflows/ci-core.yml").read_text()
    gate_pkgs = packages_in_list(gate, "FLOOM2_PACKAGES=(", "\n)")
    ci_pkgs = packages_in_list(ci, "FLOOM2_PACKAGES: >-", "\n    steps:")
    for label, listed in (("gate", gate_pkgs), ("ci", ci_pkgs)):
        missing = sorted(expected - listed)
        unknown = sorted(listed - root_pkgs)
        if missing:
            errors.append(f"{label} FLOOM2_PACKAGES misses root packages: {missing}")
        if unknown:
            errors.append(f"{label} FLOOM2_PACKAGES names unknown packages: {unknown}")

    # Each satellite is a real workspace with format, lint and test coverage.
    satellites = []
    for manifest in sorted((ROOT / "crates/ecosystem").glob("*/Cargo.toml")):
        if re.search(r"(?m)^\[workspace\]\s*$", manifest.read_text()):
            satellites.append(manifest.parent.name)
    plugins_ci = (ROOT / ".github/workflows/ci-plugins.yml").read_text()
    for marker in ["cargo fmt --all --check", "cargo test --workspace", "cargo clippy --workspace"]:
        if marker not in plugins_ci:
            errors.append(f"ci-plugins.yml has no `{marker}` check")
    if "crates/ecosystem/*/Cargo.toml" not in plugins_ci:
        errors.append("ci-plugins.yml no longer discovers every satellite workspace")
    if not satellites:
        errors.append("no satellite workspaces found")
    for name in satellites:
        if name == "plugins":
            if "PLUGIN_MANIFEST: crates/ecosystem/plugins/Cargo.toml" not in plugins_ci:
                errors.append("ci-plugins.yml does not cover the plugins workspace")
        elif f"crates/ecosystem/{name}" not in plugins_ci:
            errors.append(f"ci-plugins.yml does not explicitly lint {name}")
    if errors:
        for error in errors:
            print(f"FAIL governance: {error}", file=sys.stderr)
        return 1
    print(
        f"ok: {all_count} packages across {len(WORKSPACES)} workspaces point at "
        f"{REQUIRED_REPOSITORY}; {len(expected)} root non-example packages are in both tracks; "
        f"{len(satellites)} satellites have MIT metadata and CI coverage"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
