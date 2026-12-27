---
name: nextest JUnit omits ignored tests until report-skipped is set
description: nextest's JUnit writer drops ignored tests by default and the <skipped message> is nextest's policy text, not the #[ignore = "…"] reason; also nextest is not installed locally, so verify via the /tmp binary.
type: lesson
---

**Why**: Stage 6 of the examples/tests proposal asked for JUnit output with skip
reasons. `cargo nextest` was not installed on the machine, so the config
could not be checked without fetching it: `curl -LsSf --proxy "" https://get.nexte.st/latest/mac | tar zxf - -C /tmp/`
works (the default proxy path gave `Connection reset`; `--proxy ""` succeeded)
and puts `cargo-nextest` in `/tmp`.

With only `[profile.default.junit] path = "junit.xml"` a run of 17 passed
plus 1 `#[ignore]` wrote 17 testcases and `skipped="0"`. Adding
`report-skipped = "ignored"` (nextest 0.9.143+) emitted
`<testcase name="skipped_probe" …><skipped message="Skipped: test does not
match the run-ignored option"/></testcase>` — nextest's skip-policy text, not
the `#[ignore = "needs a device"]` reason. The author's reason stays in the
source and (via rustc) nowhere in the XML.

**How to apply**: `.config/nextest.toml` in the repo root configures the
default profile (so CI's plain `cargo nextest run --workspace --no-fail-fast`
gets it with no workflow change):
`[profile.default.junit] path = "junit.xml"; report-skipped = "ignored"` →
`target/nextest/default/junit.xml`. Don't claim the ignore reason is in the
XML; claim the skipped row exists with nextest's reason category. A filter
that leaves only ignored tests aborts with "no tests to run" and writes no
report unless `--no-tests pass` is given.

**Related**: [[resource-gate-needs-baseline]]
