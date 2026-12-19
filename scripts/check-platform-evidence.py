#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
# SPDX-FileCopyrightText: The Floem Authors
"""Check every platform ledger has items 1..8 with a documented status and evidence."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STATUSES = {"pass", "partial", "device-gated", "fail", "n/a"}


def main() -> int:
    errors: list[str] = []
    readme = (ROOT / "docs/gates/README.md").read_text()
    for status in sorted(STATUSES):
        if f"| `{status}` |" not in readme:
            errors.append(f"docs/gates/README.md does not document status `{status}`")
    for name in ("macos", "linux", "windows", "android", "ios", "ohos"):
        path = ROOT / "docs/gates" / f"{name}.md"
        rows = {}
        for lineno, line in enumerate(path.read_text().splitlines(), 1):
            if not line.startswith("| "):
                continue
            cells = [c.strip() for c in re.split(r"(?<!\\)\|", line.strip("|"))]
            if not cells[0].isdigit():
                continue
            if len(cells) != 4:
                errors.append(f"{path.relative_to(ROOT)}:{lineno}: row needs 4 cells, got {len(cells)}")
                continue
            item = int(cells[0])
            if item in rows:
                errors.append(f"{path.relative_to(ROOT)}:{lineno}: duplicate item {item}")
            rows[item] = (lineno, cells)
            status_cell = cells[2]
            match = re.match(r"^\s*(?:\*\*)?([a-z/-]+)(?:\*\*)?(?:\s*:|\s*$)", status_cell)
            if not match or match.group(1) not in STATUSES:
                errors.append(f"{path.relative_to(ROOT)}:{lineno}: unknown status {status_cell!r}")
                status = None
            else:
                status = match.group(1)
            evidence = cells[3]
            if not evidence:
                errors.append(f"{path.relative_to(ROOT)}:{lineno}: empty evidence")
            elif status in {"pass", "partial", "fail"} and "`" not in evidence:
                errors.append(f"{path.relative_to(ROOT)}:{lineno}: {status} evidence names no command or path")
        missing = sorted(set(range(1, 9)) - set(rows))
        extra = sorted(set(rows) - set(range(1, 9)))
        if missing:
            errors.append(f"{path.relative_to(ROOT)}: missing item(s) {missing}")
        if extra:
            errors.append(f"{path.relative_to(ROOT)}: unexpected item(s) {extra}")
    if errors:
        for error in errors:
            print(f"FAIL platform-evidence: {error}", file=sys.stderr)
        return 1
    print("ok: 6 platform ledgers have items 1..8, documented statuses and non-empty evidence")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
