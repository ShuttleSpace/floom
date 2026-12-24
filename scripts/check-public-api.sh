#!/usr/bin/env bash
# Public API gate: compare the documented public surface of the locked crates
# with the checked-in baseline. Rustdoc HTML is the source of truth; every
# public item declaration, module, inherent method and trait member is written
# as one stable line. Additions and removals both fail until the baseline is
# explicitly refreshed, so a breaking change cannot slip through silently.
#
# Usage:
#   scripts/check-public-api.sh             # check against the baseline
#   scripts/check-public-api.sh --update    # re-record after a reviewed change
set -euo pipefail
cd "$(dirname "$0")/.."

mode="${1:-check}"
case "$mode" in
  check|--update) ;;
  *) echo "usage: $0 [--update]" >&2; exit 2 ;;
esac

baseline="docs/baselines/public-api-baseline.txt"
packages=(floom floom-core floom-widgets floom-renderer floom-platform floom-native floom-app)
doc_dirs=(floom floom_core floom_widgets floom_renderer floom_platform floom_native floom_app)

# Remove only the crate pages so a deleted item cannot linger in target/doc and
# hide its own removal from the inventory. Shared rustdoc assets stay.
for dir in "${doc_dirs[@]}"; do
  rm -rf "target/doc/$dir"
done

if ! doc_output=$(cargo doc --no-deps --quiet \
  -p floom -p floom-core -p floom-widgets -p floom-renderer \
  -p floom-platform -p floom-native -p floom-app 2>&1); then
  printf '%s\n' "$doc_output" >&2
  echo "error: cargo doc failed; cannot check the public API" >&2
  exit 2
fi

python3 - "$mode" "$baseline" <<'PY'
import html
import os
import re
import sys
from pathlib import Path

mode, baseline_path = sys.argv[1], Path(sys.argv[2])
doc_root = Path("target/doc")

# Which documented paths belong to the semver-locked surface. The facade has
# its own re-exported pages under prelude/advanced/reactive/platform; the
# locked lower crates are inventoried whole because their public API is the
# plugin ABI or the widget vocabulary promised by the policy.
SCOPES = {
    "floom": lambda rel: (
        "/" not in rel
        or rel.startswith(("prelude/", "advanced/", "reactive/", "platform/"))
    ),
    "floom_core": lambda rel: True,
    "floom_widgets": lambda rel: True,
    "floom_renderer": lambda rel: True,
    "floom_platform": lambda rel: True,
    "floom_native": lambda rel: True,
    "floom_app": lambda rel: True,
}

ITEM_FILE = re.compile(
    r"(?:.*/)?(index|(struct|enum|trait|fn|type|constant|static|union|macro|derive|attr|primitive)\..+)\.html$"
)

def clean(fragment: str) -> str:
    text = html.unescape(re.sub(r"<[^>]+>", "", fragment))
    return " ".join(text.split())

def walk_crate(crate: str, include):
    base = doc_root / crate
    if not base.is_dir():
        raise SystemExit(f"missing rustdoc output for {crate}")
    entries = []
    for dirpath, dirnames, filenames in os.walk(base):
        dirnames[:] = sorted(
            d for d in dirnames if d not in ("src", "static.files", "trait.impl", "type.impl")
        )
        for filename in sorted(filenames):
            if filename in ("all.html", "help.html", "settings.html"):
                continue
            path = Path(dirpath) / filename
            rel = path.relative_to(base).as_posix()
            if not ITEM_FILE.match(rel) or not include(rel):
                continue
            if filename == "index.html":
                module = rel[: -len("index.html")].strip("/").replace("/", "::")
                item_path = crate + ("::" + module if module else "")
                kind = "mod"
                decl = ""
            else:
                match = re.match(
                    r"(.*/)?(struct|enum|trait|fn|type|constant|static|union|macro|derive|attr|primitive)\.(.+)\.html$",
                    rel,
                )
                prefix = (match.group(1) or "").strip("/").replace("/", "::")
                item_path = crate + ("::" + prefix if prefix else "") + "::" + match.group(3)
                kind = match.group(2)
                decl = ""
            text = path.read_text(encoding="utf-8", errors="replace")
            decl_match = re.search(r'<pre class="rust item-decl">(.*?)</pre>', text, re.S)
            if decl_match:
                decl = clean(decl_match.group(1))
            if decl:
                entries.append(f"{kind} {item_path} :: {decl}")
            elif kind == "mod":
                entries.append(f"mod {item_path}")
            # Inherent methods, trait definitions and associated items. Trait
            # impls (class contains trait-impl) and variants are covered by the
            # item declaration and would only duplicate or reorder it.
            for section_id, classes, signature in re.findall(
                r'<section id="([^"]+)" class="([^"]*)"[^>]*>(?:(?!<section\b).)*?<h[34] class="code-header">(.*?)</h[34]>',
                text,
                re.S,
            ):
                if "trait-impl" in classes or section_id.startswith(
                    ("impl-", "variant.", "synthetic-", "blanket-")
                ):
                    continue
                sig = clean(signature)
                if sig:
                    entries.append(f"  {item_path} [{section_id}] :: {sig}")
    return entries

current = []
for crate, include in SCOPES.items():
    current.extend(walk_crate(crate, include))
current = sorted(set(current))
rendered = "\n".join(current) + "\n"

if mode == "--update":
    baseline_path.write_text(rendered, encoding="utf-8")
    print(f"ok: recorded {len(current)} public API entries in {baseline_path}")
    raise SystemExit(0)

if not baseline_path.exists():
    print(f"error: missing {baseline_path}; run scripts/check-public-api.sh --update", file=sys.stderr)
    raise SystemExit(2)

old = sorted(set(baseline_path.read_text(encoding="utf-8").splitlines()))
if old == current:
    print(f"ok: {len(current)} public API entries match {baseline_path}")
    raise SystemExit(0)

removed = sorted(set(old) - set(current))
added = sorted(set(current) - set(old))
print(f"FAIL: public API differs from {baseline_path}: {len(removed)} removed/changed, {len(added)} added")
for line in removed[:20]:
    print(f"  - {line}")
for line in added[:20]:
    print(f"  + {line}")
if len(removed) + len(added) > 40:
    print(f"  … {len(removed) + len(added) - 40} more lines; run the script directly to list all")
print("If this is intentional, record the migration in CHANGELOG.md and run scripts/check-public-api.sh --update")
raise SystemExit(1)
PY
