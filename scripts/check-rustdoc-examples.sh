#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# SPDX-FileCopyrightText: The Floem Authors
# Compile the facade's Rustdoc examples with every feature turned on. The
# default doc gate never builds the devtools/mobile feature arms, so an example
# under those arms could rot without anything asking for it.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

output="$(mktemp)"
trap 'rm -f "$output"' EXIT

if ! cargo test --doc -p floom --all-features --offline --no-fail-fast >"$output" 2>&1; then
  tail -80 "$output"
  echo "FAIL rustdoc-examples: facade doc tests failed"
  exit 1
fi

passed="$(grep -E '^test result: ok\. [0-9]+ passed; [0-9]+ failed; [0-9]+ ignored' "$output" \
  | awk '{ sum += $4 } END { print sum + 0 }')"
failed="$(grep -c '^test result: FAILED' "$output" || true)"
if [ "$failed" -ne 0 ] || [ "$passed" -lt 1 ]; then
  tail -80 "$output"
  echo "FAIL rustdoc-examples: ${passed} passed, ${failed} failing doc suites"
  exit 1
fi
echo "ok: ${passed} facade Rustdoc examples passed with --all-features"
