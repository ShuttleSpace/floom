#!/usr/bin/env bash
# Every path the platform ledgers cite exists.
#
# The ledgers are the only place a release claim can be reconciled against, and a
# cited path that opens nothing makes the row unverifiable. That is not a
# hypothetical: the 3.0 rework moved `crates/floom/*` to `crates/app/floom/*` and
# friends, and every evidence cell kept pointing at the old layout until 2026-11-29.
#
# A reference is a backticked repo path starting with one of the roots below. A
# line that says `2.x` is exempt, because those sentences exist to say the old path
# is gone -- they name a path precisely so nobody follows it.
#
# Exit codes: 0 every path exists, 1 a cited path is missing.
set -euo pipefail

cd "$(dirname "$0")/.."

status=0
for ledger in docs/gates/*.md; do
  case "$ledger" in
    */README.md) continue ;;
  esac
  while IFS=$'\t' read -r line_no path; do
    if [ -e "$path" ]; then
      continue
    fi
    echo "$ledger:$line_no cites a path that does not exist: $path"
    status=1
  done < <(
    python3 - "$ledger" <<'PY'
import pathlib, re, sys

ledger = pathlib.Path(sys.argv[1])
pattern = re.compile(r"`((?:crates|examples|tests|scripts|docs|assets)/[A-Za-z0-9._/-]+)`")
for number, line in enumerate(ledger.read_text().splitlines(), 1):
    if "2.x" in line:
        continue
    for match in pattern.finditer(line):
        print(f"{number}\t{match.group(1).rstrip('/')}")
PY
  )
done

if [ "$status" -eq 0 ]; then
  echo "ok: every path the platform ledgers cite exists"
fi
exit "$status"
