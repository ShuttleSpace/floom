#!/usr/bin/env python3
"""Check [patch] declarations for target path, package identity and key parity."""
from __future__ import annotations

import argparse
import json
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
PATCH_URL = "https://github.com/lapce/winit"


@dataclass(frozen=True)
class Entry:
    url: str
    key: str
    path: Path
    package: str | None


@dataclass(frozen=True)
class Finding:
    workspace: str
    url: str
    package: str
    kind: str
    message: str


class ManifestError(Exception):
    pass


def package_name(target: Path) -> str | None:
    manifest = target / "Cargo.toml"
    try:
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError):
        return None
    package = data.get("package")
    if isinstance(package, dict) and isinstance(package.get("name"), str):
        return package["name"]
    return None


def load_patches(manifest: Path) -> dict[tuple[str, str], Entry]:
    try:
        text = manifest.read_text(encoding="utf-8")
    except OSError as error:
        raise ManifestError(f"{manifest}: cannot read: {error}") from error
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError as error:
        raise ManifestError(
            f"{manifest}: invalid TOML (duplicate or malformed declaration): {error}"
        ) from error
    patches = data.get("patch", {})
    if not isinstance(patches, dict):
        raise ManifestError(f"{manifest}: `[patch]` is not a table")
    entries: dict[tuple[str, str], Entry] = {}
    for url, table in patches.items():
        if not isinstance(table, dict):
            raise ManifestError(f"{manifest}: `[patch.{url!r}]` is not a table")
        for key, spec in table.items():
            if not isinstance(spec, dict) or not isinstance(spec.get("path"), str):
                raise ManifestError(
                    f"{manifest}: invalid declaration {url!r} {key!r}: "
                    "expected `{ path = \"...\" }`"
                )
            target = (manifest.parent / spec["path"]).resolve()
            entries[(url, key)] = Entry(url, key, target, package_name(target))
    return entries


def identity_findings(workspace: str, entries: dict[tuple[str, str], Entry]) -> list[Finding]:
    findings: list[Finding] = []
    for (url, key), entry in sorted(entries.items()):
        if entry.package is None:
            findings.append(
                Finding(
                    workspace,
                    url,
                    key,
                    "identity",
                    f"target {entry.path} has no readable [package].name",
                )
            )
        elif entry.package != key:
            findings.append(
                Finding(
                    workspace,
                    url,
                    key,
                    "identity",
                    f"declared key {key!r} targets package {entry.package!r} at {entry.path}",
                )
            )
    return findings


def compare(
    workspace: str,
    manifest: Path,
    root: dict[tuple[str, str], Entry],
    other: dict[tuple[str, str], Entry],
) -> list[Finding]:
    findings = identity_findings(workspace, other)
    for (url, key), expected in sorted(root.items()):
        actual = other.get((url, key))
        if actual is None:
            findings.append(
                Finding(
                    workspace,
                    url,
                    key,
                    "missing",
                    f"{manifest} has no declaration for {key!r}",
                )
            )
            continue
        if actual.path != expected.path:
            findings.append(
                Finding(
                    workspace,
                    url,
                    key,
                    "path drift",
                    f"{manifest} points {key!r} at {actual.path}, root points at {expected.path}",
                )
            )
        if expected.package is not None and actual.package != expected.package:
            findings.append(
                Finding(
                    workspace,
                    url,
                    key,
                    "identity",
                    f"{manifest} resolves {key!r} to package {actual.package!r}, "
                    f"root resolves to {expected.package!r}",
                )
            )
    for (url, key), actual in sorted(other.items()):
        if (url, key) not in root:
            findings.append(
                Finding(
                    workspace,
                    url,
                    key,
                    "extra",
                    f"{manifest} declares {key!r} under {url!r}, which root does not declare",
                )
            )
    return findings


def load_exceptions(path: Path | None) -> list[dict[str, str]]:
    if path is None:
        return []
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ManifestError(f"{path}: cannot read exceptions: {error}") from error
    if not isinstance(data, list):
        raise ManifestError(f"{path}: exceptions must be a JSON list")
    exceptions: list[dict[str, str]] = []
    for index, item in enumerate(data):
        if not isinstance(item, dict):
            raise ManifestError(f"{path}: exception {index} is not an object")
        for field in ("workspace", "package", "reason"):
            if not isinstance(item.get(field), str) or not item[field].strip():
                raise ManifestError(
                    f"{path}: exception {index} needs a non-empty string `{field}`"
                )
        exceptions.append(item)
    return exceptions


def matches(exception: dict[str, str], finding: Finding) -> bool:
    if exception["workspace"] != finding.workspace:
        return False
    if exception["package"] != finding.package:
        return False
    if exception.get("url") and exception["url"] != finding.url:
        return False
    if exception.get("kind") and exception["kind"] != finding.kind:
        return False
    return True


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root-manifest", type=Path, default=REPO / "Cargo.toml")
    parser.add_argument(
        "--editor-manifest",
        type=Path,
        default=REPO / "crates/ecosystem/floom-editor/Cargo.toml",
    )
    parser.add_argument(
        "--ui-manifest", type=Path, default=REPO / "crates/ecosystem/floom-ui/Cargo.toml"
    )
    parser.add_argument(
        "--generated-manifest",
        type=Path,
        action="append",
        default=[],
        help="generated TSX manifest to compare with root (repeatable)",
    )
    parser.add_argument(
        "--skip-workspaces",
        action="store_true",
        help="only check root and --generated-manifest entries",
    )
    parser.add_argument(
        "--exceptions",
        type=Path,
        help="JSON list of Owner-approved exceptions: workspace, package, reason, optional url/kind",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(sys.argv[1:] if argv is None else argv)
    try:
        exceptions = load_exceptions(args.exceptions)
        root_manifest = args.root_manifest.resolve()
        root = load_patches(root_manifest)
        findings = identity_findings("root", root)
        checked = ["root"]
        if not args.skip_workspaces:
            for label, manifest in (
                ("editor", args.editor_manifest),
                ("ui", args.ui_manifest),
            ):
                resolved = manifest.resolve()
                findings.extend(compare(label, resolved, root, load_patches(resolved)))
                checked.append(label)
        for manifest in args.generated_manifest:
            resolved = manifest.resolve()
            findings.extend(compare("generated", resolved, root, load_patches(resolved)))
            checked.append(f"generated ({resolved})")
    except ManifestError as error:
        print(f"FAIL patch-parity: {error}", file=sys.stderr)
        return 1

    failures: list[Finding] = []
    applied: list[tuple[Finding, dict[str, str]]] = []
    for finding in findings:
        exception = next((item for item in exceptions if matches(item, finding)), None)
        if exception is None:
            failures.append(finding)
        else:
            applied.append((finding, exception))

    for finding, exception in applied:
        print(
            f"EXCEPTION (Owner-approved): {finding.workspace} {finding.package}: "
            f"{finding.kind} — {finding.message} [reason: {exception['reason']}]"
        )
    for exception in exceptions:
        if not any(exception is used for _, used in applied):
            print(
                "EXCEPTION (Owner-approved, no matching finding): "
                f"{exception['workspace']} {exception['package']} — {exception['reason']}"
            )
    for finding in failures:
        print(
            f"FAIL patch-parity: {finding.workspace}: {finding.kind}: "
            f"{finding.package} ({finding.url}): {finding.message}",
            file=sys.stderr,
        )
    if failures:
        print(
            f"patch parity: {len(failures)} finding(s) across {', '.join(checked)}",
            file=sys.stderr,
        )
        return 1
    suffix = f"; {len(applied)} Owner-approved exception(s) reported" if applied else ""
    print(
        f"ok: patch parity matches root across {', '.join(checked)} "
        f"({len(root)} declaration(s)){suffix}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
