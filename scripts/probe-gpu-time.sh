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
# `crates/render/floom-renderer-vello/tests/gpu_time.rs` — wall time around a
# render that ends by reading the pixels back, so it is an upper bound on a
# window's present cost rather than the GPU's own execution time.
#
# Usage:
#   scripts/probe-gpu-time.sh
#
# Exit codes: 0 = a number came out, 2 = no adapter (the probe could not run).

set -euo pipefail

cd "$(dirname "$0")/.."

out="$(cargo test -p floom-renderer-vello --features gpu --test gpu_time -- --ignored --nocapture 2>&1)" || {
  echo "FAIL probe: the GPU time test did not run" >&2
  printf '%s\n' "$out" | tail -20 >&2
  exit 2
}

line="$(printf '%s\n' "$out" | grep -E '^gpu-time: ' || true)"
if [ -n "$line" ]; then
  echo "$line"
  exit 0
fi

if printf '%s\n' "$out" | grep -q '^SKIP: no GPU adapter'; then
  echo "probe: no GPU adapter on this machine — nothing to measure" >&2
  exit 2
fi

echo "FAIL probe: the test ran but printed no gpu-time line" >&2
printf '%s\n' "$out" | tail -20 >&2
exit 2
