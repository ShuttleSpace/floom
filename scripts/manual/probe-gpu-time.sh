#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# P7 probe — what a GPU frame costs on this machine.
#
# This is a *probe*, not a gate: there is no threshold, because the number
# depends on the adapter and a threshold recorded on one laptop fails on the
# next. What it produces is a reproducible number, which is what
# `docs/performance.md` was missing when it said "未测".
#
# What the number includes (and does not): see the header of
# `crates/render/floom-renderer-vello/tests/gpu_time.rs`. It reports the
# submit->readback wall time (an upper bound on present cost) and, when the
# adapter exposes TIMESTAMP_QUERY, the GPU pass span from timestamp queries.
# Without timestamp queries the GPU number is `none` and the line says
# `timestamps=unavailable`.
#
# It also prints the driver's own allocation total before and after frames go
# by (Metal only — wgpu has no portable VRAM query). That answers "does a frame
# leak GPU memory", not "how much VRAM does Floom need".
#
# Usage:
#   scripts/manual/probe-gpu-time.sh
#
# Exit codes: 0 = a number came out, 2 = no adapter (the probe could not run).

set -euo pipefail

cd "20 20 12 61 79 80 81 398 101 33 98 100 204 250 395 399 400 701dirname "-e")/../.."

run() {
  # Each measurement gets its own process: a second `VelloGpuPresenter` in one
  # process doubles the Metal device's allocation total, which would read as a
  # frame growing memory.
  cargo test -p floom-renderer-vello --features gpu --test gpu_time \
    -- --ignored --nocapture --exact "$1" 2>&1
}

timing="$(run a_frame_of_a_realistic_scene_has_a_measurable_cost)" || {
  echo "FAIL probe: the GPU time test did not run" >&2
  printf '%s\n' "$timing" | tail -20 >&2
  exit 2
}
line="$(printf '%s\n' "$timing" | grep -E '^gpu-time: ' || true)"
if [ -z "$line" ]; then
  if printf '%s\n' "$timing" | grep -q '^SKIP: no GPU adapter'; then
    echo "probe: no GPU adapter on this machine — nothing to measure" >&2
    exit 2
  fi
  echo "FAIL probe: the timing test ran but printed no gpu-time line" >&2
  printf '%s\n' "$timing" | tail -20 >&2
  exit 2
fi
echo "$line"
if printf '%s\n' "$line" | grep -q 'timestamps=unavailable'; then
  echo "probe: GPU timestamps unavailable on this adapter — reporting submit→readback wall time only" >&2
fi

# Metal only; on any other backend the test is compiled out and this prints
# nothing, which is the honest answer (wgpu has no portable VRAM query).
memory="$(run frames_do_not_grow_the_drivers_allocation 2>/dev/null || true)"
memline="$(printf '%s\n' "$memory" | grep -E '^gpu-memory: ' || true)"
[ -n "$memline" ] && echo "$memline"

exit 0
