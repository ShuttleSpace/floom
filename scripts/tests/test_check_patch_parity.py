#!/usr/bin/env python3
"""Positive and negative tests for scripts/check-patch-parity.py."""
from __future__ import annotations

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
CHECKER = REPO / "scripts" / "check-patch-parity.py"
FIXTURES = Path(__file__).resolve().parent / "fixtures" / "patch-parity"
PATCH_KEYS = ("floem-winit", "floem-winit-core", "dpi")


def run_checker(
    root: Path,
    editor: Path,
    ui: Path,
    *extra: str,
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            sys.executable,
            str(CHECKER),
            "--root-manifest",
            str(root),
            "--editor-manifest",
            str(editor),
            "--ui-manifest",
            str(ui),
            *extra,
        ],
        text=True,
        capture_output=True,
        check=False,
    )


class PatchParityTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.tree = Path(self.temp.name) / "patch-parity"
        shutil.copytree(FIXTURES, self.tree)

    def manifest(self, workspace: str) -> Path:
        return self.tree / workspace / "Cargo.toml"

    def run_fixture(self, *extra: str) -> subprocess.CompletedProcess[str]:
        return run_checker(
            self.manifest("root"),
            self.manifest("editor"),
            self.manifest("ui"),
            *extra,
        )

    def test_three_workspaces_match(self) -> None:
        result = self.run_fixture()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("ok: patch parity matches root across root, editor, ui", result.stdout)

    def test_missing_declaration_is_reported(self) -> None:
        editor = self.manifest("editor")
        lines = [line for line in editor.read_text().splitlines() if not line.startswith("dpi =")]
        editor.write_text("\n".join(lines) + "\n")
        result = self.run_fixture()
        self.assertEqual(result.returncode, 1)
        self.assertIn("missing", result.stderr)
        self.assertIn("dpi", result.stderr)

    def test_vendor_path_drift_is_reported(self) -> None:
        alt = self.tree / "vendor" / "other" / "dpi"
        shutil.copytree(self.tree / "vendor" / "floem-winit" / "dpi", alt)
        editor = self.manifest("editor")
        editor.write_text(
            editor.read_text().replace("../vendor/floem-winit/dpi", "../vendor/other/dpi")
        )
        result = self.run_fixture()
        self.assertEqual(result.returncode, 1)
        self.assertIn("path drift", result.stderr)

    def test_package_identity_error_is_reported(self) -> None:
        target = self.tree / "vendor" / "floem-winit" / "winit-core" / "Cargo.toml"
        target.write_text(target.read_text().replace('name = "floem-winit-core"', 'name = "wrong-core"'))
        result = self.run_fixture()
        self.assertEqual(result.returncode, 1)
        self.assertIn("identity", result.stderr)
        self.assertIn("wrong-core", result.stderr)

    def test_duplicate_key_is_reported(self) -> None:
        editor = self.manifest("editor")
        editor.write_text(
            editor.read_text()
            + 'floem-winit = { path = "../vendor/floem-winit/winit" }\n'
        )
        result = self.run_fixture()
        self.assertEqual(result.returncode, 1)
        self.assertIn("invalid TOML", result.stderr)

    def test_invalid_declaration_is_reported(self) -> None:
        editor = self.manifest("editor")
        editor.write_text(
            editor.read_text().replace(
                'dpi = { path = "../vendor/floem-winit/dpi" }',
                'dpi = { git = "https://example.invalid/dpi" }',
            )
        )
        result = self.run_fixture()
        self.assertEqual(result.returncode, 1)
        self.assertIn("invalid declaration", result.stderr)

    def test_extra_declaration_is_reported(self) -> None:
        extra = self.tree / "vendor" / "floem-winit" / "extra"
        extra.mkdir()
        (extra / "Cargo.toml").write_text(
            '[package]\nname = "extra"\nversion = "0.1.0"\nedition = "2021"\n'
        )
        editor = self.manifest("editor")
        editor.write_text(
            editor.read_text() + 'extra = { path = "../vendor/floem-winit/extra" }\n'
        )
        result = self.run_fixture()
        self.assertEqual(result.returncode, 1)
        self.assertIn("extra", result.stderr)

    def test_generated_absolute_path_drift_is_reported(self) -> None:
        generated = self.tree / "generated" / "Cargo.toml"
        generated.parent.mkdir()
        alt = self.tree / "vendor" / "other" / "dpi"
        shutil.copytree(self.tree / "vendor" / "floem-winit" / "dpi", alt)
        generated.write_text(
            '[package]\nname = "generated"\nversion = "0.1.0"\nedition = "2021"\n\n'
            '[patch."https://github.com/lapce/winit"]\n'
            f'floem-winit = {{ path = "{(self.tree / "vendor/floem-winit/winit").resolve()}" }}\n'
            f'floem-winit-core = {{ path = "{(self.tree / "vendor/floem-winit/winit-core").resolve()}" }}\n'
            f'dpi = {{ path = "{alt.resolve()}" }}\n'
        )
        result = self.run_fixture("--generated-manifest", str(generated), "--skip-workspaces")
        self.assertEqual(result.returncode, 1)
        self.assertIn("generated", result.stderr)
        self.assertIn("path drift", result.stderr)

    def test_explicit_owner_exception_is_reported(self) -> None:
        editor = self.manifest("editor")
        lines = [line for line in editor.read_text().splitlines() if not line.startswith("dpi =")]
        editor.write_text("\n".join(lines) + "\n")
        exceptions = Path(self.temp.name) / "exceptions.json"
        exceptions.write_text(
            json.dumps(
                [
                    {
                        "workspace": "editor",
                        "package": "dpi",
                        "kind": "missing",
                        "reason": "fixture exception approved for this test",
                    }
                ]
            )
        )
        result = self.run_fixture("--exceptions", str(exceptions))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("EXCEPTION (Owner-approved): editor dpi", result.stdout)
        self.assertIn("fixture exception approved for this test", result.stdout)


if __name__ == "__main__":
    unittest.main()
