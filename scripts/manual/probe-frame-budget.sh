#!/usr/bin/env bash
# What a real window loop spends per frame (G13).
#
# The offscreen probe (`scripts/manual/probe-gpu-time.sh`) times encode + submit +
# readback, so its number is an upper bound on GPU cost. This one runs the
# actual winit loop of `examples/floom-window` for N frames and prints two
# different things:
#
#   interval_*  the wall time between frames — what a person sees. On a vsynced
#               window it is the display rate whenever the frame fits, so it
#               proves the frame fits and says nothing about headroom.
#   frame_*     the runner's own measurement around `WidgetHost::frame` plus
#               `present`, i.e. how long the loop was blocked doing the frame.
#   paint_*     the host half only: layout, paint, scene encoding. The GPU work
#               happens inside `present` and is invisible to this timer.
#
# No threshold: the numbers belong to the machine. Exit 0 with a line, 2 when
# the app never printed one (no adapter, or the loop never ran N frames).
set -euo pipefail
cd "20 20 12 61 79 80 81 398 101 33 98 100 204 250 395 399 400 701dirname "-e")/../.."

frames="${FLOOM_FRAME_BUDGET_FRAMES:-180}"
log=$(mktemp)

FLOOM2_FRAME_BUDGET="$frames" cargo build --release -p floom-window --features real >/dev/null

# A GUI app blocks the terminal until it exits, so it runs detached and the
# probe waits for its own line instead of for the process.
FLOOM2_FRAME_BUDGET="$frames" ./target/release/floom-window >"$log" 2>&1 &
pid=$!
for _ in $(seq 1 200); do
    if grep -q '^frame-budget: ' "$log"; then break; fi
    if ! kill -0 "$pid" 2>/dev/null; then break; fi
    sleep 0.1
done
line=$(grep -m1 '^frame-budget: ' "$log" || true)
kill "$pid" 2>/dev/null || true
adapter=$(grep -m1 '^GPU adapter: ' "$log" | sed 's/^GPU adapter: //' || true)

if [ -z "$line" ]; then
    echo "probe-frame-budget: the app printed no frame-budget line (no adapter, or the loop never reached $frames frames)" >&2
    sed -n '1,5p' "$log" >&2
    rm -f "$log"
    exit 2
fi

rm -f "$log"
echo "adapter=${adapter:-unknown} $line"
