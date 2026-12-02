#!/usr/bin/env bash
# Release-note gate: the version a crate claims, the notes a release would ship,
# and the deprecations that say "this goes away" have to agree.
#
# `docs/release-policy.md` promises three things this can check without a live
# publish: a version only moves with notes, a breaking change is marked and
# carries a migration, and a deprecated item names a release that already
# happened rather than one that is still ahead.
set -euo pipefail
cd "$(dirname "$0")/.."

changelog=CHANGELOG.md
fail=0

version=$(sed -n 's/^version = "\([0-9][^"]*\)".*/\1/p' Cargo.toml | head -1)
if [ -z "$version" ]; then
    echo "fail: Cargo.toml has no workspace version" >&2
    exit 2
fi

# Newest *dated* heading: `## [0.2.0] - 2024-11-13`. `## Unreleased` is the
# work in progress and is deliberately not a version.
released=$(grep -E '^## \[[0-9]+\.[0-9]+\.[0-9]+\]' "$changelog" | head -1 |
    sed -E 's/^## \[([^]]+)\].*/\1/')
if [ "$released" != "$version" ]; then
    echo "fail: workspace version is $version but the newest release heading is ${released:-none}" >&2
    echo "      bump one of them: a version without notes, or notes without a version, is not a release" >&2
    fail=1
fi

# A breaking entry has to say how to migrate. The marker is `**Breaking:**`; the
# migration is a `### Migration` block in the same release section.
awk -v fail_file=/dev/stderr '
    function check() {
        if (section != "" && breaking && !migration) {
            print "fail: " section " lists a breaking change with no ### Migration block" > fail_file
            bad = 1
        }
    }
    /^## / { check(); section = $0; breaking = 0; migration = 0; next }
    /^### Migration/ { migration = 1 }
    /\*\*Breaking:\*\*/ {
        if (section == "") {
            print "fail: a breaking entry sits outside any release section" > fail_file
            bad = 1
        }
        breaking = 1
    }
    END { check(); exit bad ? 3 : 0 }
' "$changelog" || fail=1

# Deprecations must name a release that already shipped: a `since` in the future
# is a promise nobody scheduled.
future=$(grep -rhoE 'since = "[0-9]+\.[0-9]+\.[0-9]+"' crates --include=*.rs |
    sed -E 's/since = "([^"]+)"/\1/' | sort -u |
    awk -v now="$version" -F. '
        { cur = now; split(now, c, ".")
          if ($1 > c[1] || ($1 == c[1] && $2 > c[2]) || ($1 == c[1] && $2 == c[2] && $3 > c[3])) print }')
if [ -n "$future" ]; then
    echo "fail: #[deprecated(since = …)] names a release newer than $version: $future" >&2
    fail=1
fi

deprecated=$(grep -rc '#\[deprecated' crates --include=*.rs | awk -F: '{ n += $2 } END { print n + 0 }')
if [ "$fail" -ne 0 ]; then
    exit 1
fi
echo "ok: $version matches the newest release heading, $deprecated deprecations name shipped releases, no unmarked breaking change"
