---
name: verification-budget
description: Time, value and shape rules for Floom tests and checks. Use before writing a unit test or an integration test, before running a gate, a CI job or a device loop, and when deciding what belongs in the manual test document instead — states what makes a test worth its runtime, what a passing test must assert, when to stop iterating, and which checks a human has to run.
---

# Verification budget

A test earns its minutes only by answering a question nothing cheaper can answer.
Verification is not the deliverable; the working product is.

Before starting, read `AGENTS.md`, `docs/progress.md` and
`docs/agent-governance.md` (pre-read order, production-path tests, Rustdoc
examples and the design-system boundary).

## 1. Every check names its question

Before running anything, be able to finish this sentence: *this tells me ___ that
`X` could not tell me.* If you cannot fill the blank, do not run it — delete it or
write it down as a manual check (§4).

Coverage that only restates another test is not coverage. Prefer one assertion that
fails for the reason you fear over ten that pass for reasons you already know.

## 2. A test is worth writing only for a question

Write the answer first: *this test fails if ___,* and it must be a behaviour a
user or another module can observe. If you cannot name the failure, you are about
to add runtime that can never go red — delete it.

Rules that follow from that:

| Do | Do not |
|---|---|
| One behaviour per test; the name states the behaviour | A test that walks a setup and asserts the last line |
| Assert the value that would be wrong if the code were wrong | `assert!(result.is_ok())` when the bug you fear produces `Ok` with the wrong field |
| Make the test fail first, for the reason you fear | Write the test after the code and watch it pass — it proves the code runs, not that it is right |
| Keep the fixture minimal (the two fields the assertion reads) | A 30-line scene when one node would show the defect |
| Delete a test whose question another test now answers | Keep both, "for safety" |
| `// compile-only: <the question>` for a type-system proof | An empty test that exists so a file is not empty |

A compile-only file is legitimate when compiling **is** the assertion: an alias
exists, a type is `Send`, a scaffold parses. `scripts/check-test-assertions.sh`
(gate `tests-assert`) requires either an assertion or that one-line marker in
every file under `*/tests/`, so the choice is explicit rather than accidental.

Tiers, and what each is allowed to cost:

| Tier | Where | Budget | Answers |
|---|---|---|---|
| Unit | `#[cfg(test)]` beside the code | < 1 s per test | does this function do what its name says |
| Integration | `crates/*/tests/` | < 10 s per file | do these modules work together, with a real style/scene/host |
| Device | a phone, an emulator, a simulator | ≤ 10 min per loop | does the OS half work — IME, a11y, safe area, install |
| Manual | `docs/testing/manual-checks.md` | a human's time | what needs eyes, an account, or a signature |

Nothing from the bottom two rows belongs in a per-push job. A device test that
cannot afford the loop is not a flaky test to retry; it is a manual row.

## 3. Time budgets (hard)

| Check | Budget | What to do when exceeded |
|---|---|---|
| One local command (`cargo test`, `gate <name>`, a probe) | 5 min | stop it; find the smaller question |
| Full `bash scripts/gate.sh` | 15 min | run the affected gates only, say so in the report |
| One CI job | 10 min | it must not run on every push — schedule it (§5) |
| One device/emulator loop | 10 min | cut steps, or move the rest to the manual doc |
| One debugging hypothesis | 2 tries | write what the 3rd try would teach you, then stop and report |

Two iterations of the same failing check is the ceiling. The third is a sign the
observation is wrong, not that the fix needs another run.

## 4. Batch the checks — do not test after every step

One implementation section is written first and verified once, at the end. Running
`cargo test`, the gate, or CI after each edit buys a fine-grained signal the
compiler already gives for free and charges full price for it.

- Edit → edit → edit → **one** verification pass. A `cargo check` mid-section is
  allowed only when the type error is the thing you need to read; a test run is not.
- The pass is planned up front: list the commands this section needs (fmt, lint,
  the affected tests, the probe, the gate) and run them in one batch at the end.
- CI is not a per-step tool either: push when the section is ready, one round trip,
  and read the log instead of re-pushing to see if it was flaky.
- When the user says "no tests / no CI for now", that means *nothing* runs until
  they say so; do the work, write down what the single pass should run, and say it
  is owed — do not quietly run one "just to be sure".
- A section whose verification was skipped is reported as skipped, with the exact
  command that would have run.

## 4a. Local dev toolchain: Ohm

Ohm (`https://github.com/astral-sh/ohm`, compiler fork `ohm-rust`) is installed on
this machine as the rustup toolchain `ohm` (currently `ohm-1.100.0-18`): faster
`check`/`test`/`clippy`, ~40–55% less disk in `target/`, and a garbage collector.

- Run it with the toolchain's own bin first on PATH — `cargo +ohm` does **not**
  work here (`~/.cargo/bin/cargo` is a symlink straight to the stable toolchain,
  not rustup's proxy), and `rustup run ohm cargo` alone finds the stable `rustc`
  and dies with ``the option `Z` is only accepted on the nightly compiler``:

  ```sh
  OHM_BIN=$(dirname "$(rustup which --toolchain ohm rustc)")
  PATH="$OHM_BIN:$PATH" cargo <cmd>
  ```
- Clean idle artifacts with `PATH="$OHM_BIN:$PATH" cargo gc` (dry-run with `-n`).
- Ohm is experimental: use it for local iteration only. Release builds, the gate's
  pinned checks and CI still run the official `1.99.1` toolchain from
  `rust-toolchain.toml`; never quote an Ohm run as release evidence.

## 5. Do not pay twice for the same evidence

- A result you already have is evidence; re-running to "confirm" is not.
  Re-run only when something changed that could flip it — and say what changed.
- Never spend a CI round trip on a guess about caching, timing, or "maybe it was
  flaky". Read the log, or state the hypothesis and run one targeted check.
- Cache keys, timings and runner behaviour: check them the cheap way first
  (`gh run view --json jobs`, `gh cache list`), not by pushing.

## 6. When the answer needs a human, write it down

Some things genuinely need eyes, ears, a phone, an account, or a signing identity.
Do not automate those. Add a row to `docs/testing/manual-checks.md`:

| 目的 | 操作 | 验收标准 | 结果 |
|---|---|---|---|
| the behaviour being checked | the exact steps, in order | the observation that counts as pass, and the one that counts as fail | empty until a human runs it |

Rules for that file:

- One row per user-visible behaviour, phrased so a person who did not write the
  code can run it.
- The 结果 column stays empty until a human fills it. Never pre-fill it with ✔.
- A row that nobody will ever run is deleted, not kept "for completeness".
- Link the row from the gate ledger row it closes, if any.

## 7. CI: cheap on push, expensive on a schedule, never slow

Every-push jobs answer "did this commit break the build". Platform smoke tests that
scaffold an app, boot a simulator or install on a device answer "does the product
still work on that phone" — a question whose answer moves slowly. Those run on a
schedule, on a label, or on demand:

```yaml
on:
  schedule: [{ cron: '0 3 * * *' }]
  workflow_dispatch:
jobs:
  ios-simulator-smoke:
    if: github.event_name == 'schedule' || github.event_name == 'workflow_dispatch'
      || contains(github.event.pull_request.labels.*.name, 'ci-ios')
    timeout-minutes: 15     # a hung job fails instead of burning 40 minutes
```

Always set `timeout-minutes` on jobs that boot anything. An unset timeout is 360
minutes of waiting that teaches nobody anything.

Waiting is the enemy, not just the long job:

- No `sleep` in a workflow step or a probe script that polls a fixed interval. Poll
  for the condition and give up: `scripts/manual/probe-frame-budget.sh` waits up to 20 s
  for one log line and exits 2 if it never comes.
- Warm what is expensive instead of rebuilding it: `CARGO_TARGET_DIR` shared with
  the run that fills it, `Swatinem/rust-cache` keyed per target (a key is never
  rewritten, so a changed path needs a new key — v2 exists because v1 kept
  restoring archives from before the target dir moved).
- Order jobs by how likely they are to fail, so a broken commit dies in the first
  minute rather than after the slowest job.
- Never spend a CI round trip to find out whether something is flaky. Read the log.

## 8. Report shape

When you stop, say: what you ran, how long it took, what it proved, and what you
deliberately did **not** run — and put the skipped part in the manual doc instead.
"We did not run X because it costs 20 minutes and covers what Y already covers"
is a complete answer. Silence about the gap is not.
