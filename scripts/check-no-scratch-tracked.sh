#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# SPDX-FileCopyrightText: The Floem Authors
# Process state lives outside the repo (floom-wip/) or in gitignored .work/.
# If any of it is tracked, the boundary has been crossed -- fail.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 2
BAD="$(git ls-files | grep -E '(^|/)(_?\.DS_Store|__pycache__/|\.work/|\.superpowers/|\.workbuddy/|\.jj/)|^docs/superpowers/' || true)"
if [ -n "$BAD" ]; then
  echo "scratch files are tracked (archive to ../floom-wip/ instead):" >&2
  echo "$BAD" >&2
  exit 1
fi
echo "ok: no scratch or process files tracked"
