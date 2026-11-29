#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Resource budget gate — the memory and allocation half of G12 in
# `docs/roadmap.md`.
#
# The two measurements already existed as tests (`crates/app/floom-app/tests/
# memory.rs` asserts the peak does not *grow* over 300 frames,
# `tests/allocation.rs` asserts a settled frame does not allocate per node).
# Both are bounds relative to the work, not numbers anyone can watch for drift:
# a regression that stays inside the bound — a frame that starts allocating a
# megabyte where it allocated nothing — passes them.
#
# So this script runs those tests, reads the numbers they print, and compares
# them against a checked-in baseline, the same arrangement the size gate uses.
# Like the size numbers these are single-host: a different machine has a
# different peak RSS for reasons that have nothing to do with this commit.
#
# Usage:
#   scripts/check-resource-budgets.sh            # measure, compare
#   scripts/check-resource-budgets.sh --update   # measure, rewrite the baseline
#
# Exit codes: 0 = within budget, 1 = a budget regressed or a test failed,
# 2 = setup error (baseline missing/unreadable, a number missing from the log).
# 2 means the gate could not run; it must never be read as a pass.

set -euo pipefail

cd "$(dirname "$0")/.."

BASELINE="${FLOOM_RESOURCE_BASELINE:-docs/superpowers/benchmarks/floom-2-resource-baseline.json}"
UPDATE=0
for arg in "$@"; do
  case "$arg" in
    --update) UPDATE=1 ;;
    *) echo "unknown argument: $arg" >&2; exit 2 ;;
  esac
done

if ! command -v python3 >/dev/null; then
  echo "python3 is required" >&2
  exit 2
fi

LOG="$(mktemp -t floom-resources)"
trap 'rm -f "$LOG"' EXIT

# Both tests print on stdout, which `cargo test` swallows unless `--nocapture`
# is passed *after* `--`.
measure() {
  if ! cargo test -p floom-app --test memory -- --nocapture >>"$LOG" 2>&1; then
    echo "FAIL resources: the peak-RSS test failed on its own bound" >&2
    tail -20 "$LOG" >&2
    exit 1
  fi
  if ! cargo test -p floom-app --test allocation \
         a_settled_frame_does_not_allocate_per_node -- --nocapture >>"$LOG" 2>&1; then
    echo "FAIL resources: the allocation test failed on its own bound" >&2
    tail -20 "$LOG" >&2
    exit 1
  fi
}

echo "resources: measuring (this runs 300 frames of a 1,000-row tree)"
measure
if [ "$UPDATE" -eq 1 ]; then
  # Peak RSS moves a few per cent run to run for reasons outside this gate
  # (page cache, ASLR, how much the allocator had already reserved). A baseline
  # recorded from one sample is a baseline every second run can beat, so the
  # update path measures three times and keeps the worst: the threshold then
  # bounds the spread instead of a lucky low reading.
  echo "resources: two more samples for the baseline"
  measure
  measure
fi

python3 - "$LOG" "$BASELINE" "$UPDATE" <<'PY'
import json
import pathlib
import re
import sys

log = pathlib.Path(sys.argv[1]).read_text()
baseline_path = pathlib.Path(sys.argv[2])
update = sys.argv[3] == "1"

# "peak RSS: 14.8 MiB before (15532032 bytes), 15.0 MiB after 300 frames (15728640 bytes, +0.19 MiB)"
# Every sample in the log counts; the worst one is the budget.
readings = re.findall(
    r"peak RSS: .*?\((\d+) bytes\), .*?after 300 frames \((\d+) bytes, ([+-][\d.]+) MiB\)",
    log,
)
if not readings:
    print("FAIL resources: the memory test printed no peak-RSS reading", file=sys.stderr)
    sys.exit(2)
peak_before, peak_after, growth_mib = max(
    ((int(b), int(a), float(g)) for b, a, g in readings), key=lambda r: r[1]
)

# "settled frame allocations: 1111 nodes -> 3"
settled = [int(n) for n in re.findall(r"settled frame allocations: \d+ nodes -> (\d+)", log)]
if not settled:
    print("FAIL resources: the allocation test printed no settled count", file=sys.stderr)
    sys.exit(2)
worst_allocs = max(settled)

if update:
    baseline_path.parent.mkdir(parents=True, exist_ok=True)
    baseline_path.write_text(
        json.dumps(
            {
                "_comment": "Single-host numbers; regenerate with scripts/check-resource-budgets.sh --update",
                "peak_rss_before_bytes": peak_before,
                "peak_rss_after_300_frames_bytes": peak_after,
                "settled_frame_allocations": worst_allocs,
                "threshold_pct": 10,
            },
            indent=2,
        )
        + "\n"
    )
    print(
        f"resources: baseline written ({peak_after} bytes after 300 frames, "
        f"{worst_allocs} allocations on a settled frame)"
    )
    sys.exit(0)

if not baseline_path.is_file():
    print(
        f"FAIL resources: no baseline at {baseline_path}; "
        "run with --update to record one",
        file=sys.stderr,
    )
    sys.exit(2)
baseline = json.loads(baseline_path.read_text())
threshold = baseline.get("threshold_pct", 10)

status = 0
allowed = baseline["peak_rss_after_300_frames_bytes"] * (1 + threshold / 100)
if peak_after > allowed:
    print(
        f"FAIL resources: peak RSS after 300 frames is {peak_after} bytes, "
        f"{100 * (peak_after / baseline['peak_rss_after_300_frames_bytes'] - 1):+.1f} % "
        f"over the {baseline['peak_rss_after_300_frames_bytes']}-byte baseline "
        f"(threshold {threshold} %)",
        file=sys.stderr,
    )
    status = 1
if worst_allocs > baseline["settled_frame_allocations"]:
    print(
        f"FAIL resources: a settled frame allocated {worst_allocs} times, "
        f"over the {baseline['settled_frame_allocations']}-allocation baseline",
        file=sys.stderr,
    )
    status = 1

if status == 0:
    print(
        f"ok: peak RSS {peak_after} B ({growth_mib:+.2f} MiB over 300 frames), "
        f"{worst_allocs} allocations on a settled frame"
    )
sys.exit(status)
PY
