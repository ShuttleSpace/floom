#!/usr/bin/env bash
# Ecosystem pinning (G10): a plugin or a design-system crate that reaches into
# the SDK has to say *which* SDK it was written for, even while it is a path
# dependency. `publish = false` makes a version-less path dep legal today, which
# is exactly why it gets forgotten: the day one of these is published, the
# dependency that carries no version is the one cargo refuses.
#
# Two rules, both mechanical:
#   1. every ecosystem workspace declares the same version as the SDK, so a
#      plugin never reports a version the SDK never had;
#   2. every path dependency inside an ecosystem crate carries that version.
set -euo pipefail
cd "$(dirname "$0")/.."

sdk=$(sed -n 's/^version = "\([0-9][^"]*\)".*/\1/p' Cargo.toml | head -1)
fail=0

workspaces=(crates/ecosystem/plugins/Cargo.toml crates/ecosystem/floom-ui/Cargo.toml)
for ws in "${workspaces[@]}"; do
    [ -f "$ws" ] || { echo "fail: $ws is gone" >&2; exit 2; }
    own=$(sed -n 's/^version = "\([0-9][^"]*\)".*/\1/p' "$ws" | head -1)
    if [ "$own" != "$sdk" ]; then
        echo "fail: $ws declares $own but the SDK is $sdk" >&2
        fail=1
    fi
done

# Every manifest under crates/ecosystem, except throwaway examples, must pin the
# SDK version on each path dependency into it.
while IFS= read -r manifest; do
    case "$manifest" in
        */example*/*) continue ;;
    esac
    while IFS=: read -r line_no body; do
        case "$body" in
            *'version ='*|'#'*) continue ;;
        esac
        # Vendored forks carry their own upstream versions; pinning the SDK's
        # version on them would be a lie about who owns that number.
        case "$body" in
            *'vendor/'*) continue ;;
        esac
        echo "fail: $manifest:$line_no pins no version: $(echo "$body" | sed 's/^ *//')" >&2
        fail=1
    done < <(grep -n 'path = "\.\./' "$manifest")
done < <(find crates/ecosystem -name Cargo.toml -not -path '*/target/*')

if [ "$fail" -ne 0 ]; then
    exit 1
fi
echo "ok: every ecosystem workspace is $sdk and every path dependency into the SDK pins it"
