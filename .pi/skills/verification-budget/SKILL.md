---
name: verification-budget
description: Time and value rules for verifying Floom changes. Use before running a gate, a CI job, a device loop, or any check that takes minutes — decides whether the check is worth its cost, when to stop iterating, and what belongs in the manual test document instead.
---

# Verification budget

A test earns its minutes only by answering a question nothing cheaper can answer.
Verification is not the deliverable; the working product is.

## 1. Every check names its question

Before running anything, be able to finish this sentence: *this tells me ___ that
`X` could not tell me.* If you cannot fill the blank, do not run it — delete it or
write it down as a manual check (§4).

Coverage that only restates another test is not coverage. Prefer one assertion that
fails for the reason you fear over ten that pass for reasons you already know.

## 2. Time budgets (hard)

| Check | Budget | What to do when exceeded |
|---|---|---|
| One local command (`cargo test`, `gate <name>`, a probe) | 5 min | stop it; find the smaller question |
| Full `bash scripts/gate.sh` | 15 min | run the affected gates only, say so in the report |
| One CI job | 10 min | it must not run on every push — schedule it (§5) |
| One device/emulator loop | 10 min | cut steps, or move the rest to the manual doc |
| One debugging hypothesis | 2 tries | write what the 3rd try would teach you, then stop and report |

Two iterations of the same failing check is the ceiling. The third is a sign the
observation is wrong, not that the fix needs another run.

## 3. Do not pay twice for the same evidence

- A result you already have is evidence; re-running to "confirm" is not.
  Re-run only when something changed that could flip it — and say what changed.
- Never spend a CI round trip on a guess about caching, timing, or "maybe it was
  flaky". Read the log, or state the hypothesis and run one targeted check.
- Cache keys, timings and runner behaviour: check them the cheap way first
  (`gh run view --json jobs`, `gh cache list`), not by pushing.

## 4. When the answer needs a human, write it down

Some things genuinely need eyes, ears, a phone, an account, or a signing identity.
Do not automate those. Add a row to `docs/testing/manual-checks.md`:

| 目的 | 操作 | 期望 | 结果 |
|---|---|---|---|
| why anyone would run it | the exact steps, in order | what "pass" looks like | 待人工填写 |

Rules for that file:

- One row per user-visible behaviour, phrased so a person who did not write the
  code can run it.
- The 结果 column stays empty until a human fills it. Never pre-fill it with ✔.
- A row that nobody will ever run is deleted, not kept "for completeness".
- Link the row from the gate ledger row it closes, if any.

## 5. CI: cheap on push, expensive on a schedule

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

## 6. Report shape

When you stop, say: what you ran, how long it took, what it proved, and what you
deliberately did **not** run — and put the skipped part in the manual doc instead.
"We did not run X because it costs 20 minutes and covers what Y already covers"
is a complete answer. Silence about the gap is not.
