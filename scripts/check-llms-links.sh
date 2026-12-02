#!/usr/bin/env bash
# `llms.txt` is the fifteen-minute tier of the documentation, and it is the file
# an agent reads first. A path in it that does not exist is a wrong map, and a
# wrong map is worse than a short one: it costs a reader a build before they
# learn it was never true.
#
# Checks both shapes the file uses: markdown links `[text](path)` and backticked
# repo paths, ignoring URLs and anything that is obviously a command.
set -euo pipefail
cd "$(dirname "$0")/.."

file=llms.txt
[ -f "$file" ] || { echo "fail: $file is gone" >&2; exit 2; }
fail=0

missing_links=0
while IFS= read -r link; do
    case "$link" in
        http*|mailto:*|\#*) continue ;;
    esac
    if [ ! -e "$link" ]; then
        echo "fail: $file links to a path that does not exist: $link" >&2
        missing_links=$((missing_links + 1))
    fi
done < <(grep -oE '\]\(([^)]+)\)' "$file" | sed -E 's/^\]\(//; s/\)$//' | sort -u)
[ "$missing_links" -eq 0 ] || fail=1

# Backticked paths: only ones that look like a repo path (a slash and a file
# extension, or a directory that exists). `just gate size` and `cargo test` are
# commands, not paths, and are left alone.
missing_paths=0
while IFS= read -r path; do
    case "$path" in
        */*.*|*/) ;;
        *) continue ;;
    esac
    case "$path" in
        http*|*'<'*|*'>'*|*'{'*|*'*'*|*' '*|\.*) continue ;;
    esac
    [ -e "$path" ] || { echo "fail: $file names a path that does not exist: $path" >&2; missing_paths=$((missing_paths + 1)); }
done < <(grep -oE '`[^`]+`' "$file" | tr -d '`' | sort -u)
[ "$missing_paths" -eq 0 ] || fail=1

if [ "$fail" -ne 0 ]; then
    exit 1
fi
echo "ok: every path $file names exists"
