#!/usr/bin/env bash
# Every gate in gate.sh must say where it runs, and every mapping must name a
# gate that still exists. Drift in either direction is how "we have a gate" turns
# into "we had a gate".
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
mapped="$(grep -vE '^[[:space:]]*(#|$)' "$root/scripts/gate-ci-map.txt" | awk '{print $1}' | sort -u)"
real="$(bash "$root/scripts/gate.sh" --list | awk 'NF {print $1}' | sort -u)"

status=0
for gate in $real; do
  if ! echo "$mapped" | grep -qx "$gate"; then
    echo "FAIL parity: gate '$gate' runs in gate.sh but scripts/gate-ci-map.txt does not say where"
    status=1
  fi
done
for gate in $mapped; do
  if ! echo "$real" | grep -qx "$gate"; then
    echo "FAIL parity: scripts/gate-ci-map.txt maps '$gate', which gate.sh no longer has"
    status=1
  fi
done
if [ "$status" -ne 0 ]; then exit 1; fi
# The two package lists must agree as well. They describe the same intent —
# "the 2.0 track" — and when they drifted, the gate linted 16 packages fewer
# than CI and stayed green while CI failed.
ci_list="$(sed -n '/FLOOM2_PACKAGES: >-/,/^    steps:/p' "$root/.github/workflows/ci-core.yml" \
  | grep -oE '\-\-package=[A-Za-z0-9_-]+' | sort -u)"
gate_list="$(sed -n '/^FLOOM2_PACKAGES=(/,/^)/p' "$root/scripts/gate.sh" \
  | grep -oE '\-\-package=[A-Za-z0-9_-]+' | sort -u)"
missing_from_gate="$(comm -23 <(echo "$ci_list") <(echo "$gate_list"))"
missing_from_ci="$(comm -13 <(echo "$ci_list") <(echo "$gate_list"))"
if [ -n "$missing_from_gate" ]; then
  echo "FAIL parity: CI lints these packages and the gate does not:"
  echo "$missing_from_gate"
  status=1
fi
if [ -n "$missing_from_ci" ]; then
  echo "FAIL parity: the gate lints these packages and CI does not:"
  echo "$missing_from_ci"
  status=1
fi
if [ "$status" -ne 0 ]; then exit 1; fi
echo "ok: $(echo "$real" | wc -l | tr -d ' ') gates, every one of them says where it runs; $(echo "$gate_list" | wc -l | tr -d ' ') packages, the same set CI lints"
