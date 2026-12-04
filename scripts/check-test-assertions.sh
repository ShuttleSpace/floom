#!/usr/bin/env bash
# Every integration test file asserts something, or says why it does not.
#
# 530 files live under `*/tests/`, and five of them (before this check) contained no
# assertion at all. Three are vendored winit proofs that a type is `Send`/`Sync`/serde
# by compiling -- a real question that nothing at runtime can answer. Two are ours,
# and the same argument holds for them. So the rule is not "assert or die": it is
# "either an assertion, or one line of prose saying which compile-time question this
# file is the only place to ask".
#
# What this cannot check is whether an assertion is worth its runtime -- a test that
# asserts `1 + 1 == 2` passes forever and teaches nothing. That judgement is the
# reviewer's; `.pi/skills/verification-budget/SKILL.md` states the rules.
#
# Exit codes: 0 every test file asserts or declares itself compile-only, 1 one does not.
set -euo pipefail

cd "$(dirname "$0")/.."

status=0
files=0
for file in $(git ls-files '*/tests/*.rs'); do
  case "$file" in
    crates/vendor/*) continue ;;
  esac
  files=$((files + 1))
  if grep -qE '\b(assert|assert_eq|assert_ne|assert_matches|debug_assert)!' "$file"; then
    continue
  fi
  if head -20 "$file" | grep -qE '^// compile-only: .+'; then
    continue
  fi
  echo "$file: no assertion and no \`// compile-only: <what only compiling can prove>\` line"
  status=1
done

if [ "$status" -eq 0 ]; then
  echo "ok: $files integration test files, every one asserts or says why it cannot"
fi
exit "$status"
