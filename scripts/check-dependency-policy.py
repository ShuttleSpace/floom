#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
# SPDX-FileCopyrightText: The Floem Authors
"""Keep tooling out of the default app graph and design systems off backend edges."""
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FACADE = ROOT / "crates/app/floom/Cargo.toml"
FORBIDDEN_DEFAULT = {
    "floom-devtools", "floom-hot-reload", "floom-snapshot", "floom-testkit",
    "floom-accuracy", "floom-mcp", "floom-cli",
}
BACKEND_OR_TOOLING = {
    "floom-app", "floom-devtools", "floom-hot-reload", "floom-snapshot",
    "floom-testkit", "floom-accuracy", "floom-mcp", "floom-cli",
    "floom-renderer-software", "floom-renderer-vello", "floom-renderer-tui",
    "floom-renderer-web", "floom-platform-desktop", "floom-platform-android",
    "floom-platform-web", "floom-platform-tui", "floom-platform-ios",
    "floom-platform-harmony", "floom-platform-embedded",
}


def errors() -> list[str]:
    out: list[str] = []
    facade = tomllib.loads(FACADE.read_text())
    features = facade.get("features", {})
    if features.get("default") != []:
        out.append("floom default feature must stay [] so an app opts into its stack")
    deps = facade.get("dependencies", {})
    bad_default = sorted(
        name for name, spec in deps.items()
        if not spec.get("optional", False) and name in FORBIDDEN_DEFAULT
    )
    if bad_default:
        out.append(f"tooling crate(s) in default dependency table: {bad_default}")
    devtools = " ".join(features.get("devtools", []))
    for name in ("floom-devtools", "floom-hot-reload"):
        if f"dep:{name}" not in devtools:
            out.append(f"devtools feature no longer gates {name}")

    tree = subprocess.check_output(
        [
            "cargo", "tree", "--manifest-path", str(FACADE), "--offline",
            "--edges", "normal", "--no-default-features", "--prefix", "none",
            "--format", "{p}",
        ],
        cwd=ROOT,
        text=True,
        stderr=subprocess.DEVNULL,
    )
    graph_names = {line.split()[0] for line in tree.splitlines() if line.strip()}
    # floom-inspector is deliberately not in FORBIDDEN_DEFAULT: the facade
    # re-exports the protocol crate as `floom::inspector`.
    leaked = sorted(graph_names & FORBIDDEN_DEFAULT)
    if leaked:
        out.append(f"default app dependency graph contains tooling: {leaked}")

    meta = subprocess.check_output(
        [
            "cargo", "metadata", "--manifest-path",
            "crates/ecosystem/floom-ui/Cargo.toml",
            "--no-deps", "--format-version", "1",
        ],
        cwd=ROOT,
        text=True,
        stderr=subprocess.DEVNULL,
    )
    import json

    ui_packages = json.loads(meta)["packages"]
    for pkg in ui_packages:
        shipped = {
            d["name"] for d in pkg.get("dependencies", [])
            if d.get("kind") in (None, "normal", "build")
        }
        violations = sorted(shipped & BACKEND_OR_TOOLING)
        if violations:
            out.append(f"{pkg['name']} crosses the design-system boundary: {violations}")
        if pkg["name"] in {"floom-material", "floom-cupertino", "floom-fluent"}:
            for required in ("floom-design", "floom-ui-composites"):
                if required not in shipped:
                    out.append(f"{pkg['name']} no longer builds on {required}")
    return out


def main() -> int:
    problems = errors()
    if problems:
        for problem in problems:
            print(f"FAIL dependencies: {problem}", file=sys.stderr)
        return 1
    print("ok: default app graph has no tooling or concrete backend; design systems stay within the boundary")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
