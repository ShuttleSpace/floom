# Working in floom

floom is a cross-platform GUI library for Rust: one widget tree, one plugin
surface, self-drawn on wgpu with no web view in the loop. The goal and the four
criteria that decide whether a change helps are in
[`docs/vision.md`](docs/vision.md); the current state of every ledger item is in
[`docs/progress.md`](docs/progress.md). Read the ledger before starting work and
update it when you finish. The executable rules for agents — pre-read order,
production-path tests, Rustdoc examples and the design-system boundary — are in
[`docs/agent-governance.md`](docs/agent-governance.md); read it before touching
tests, public docs or `crates/ecosystem/`.

## Work protocol

- **Start**: read `docs/progress.md` (current state), the relevant `docs/`/`docs/adr/` contract, and the code it governs. A fresh session after an interruption also reads gitignored `.work/STATUS.md` and `.work/todo.md`, then `git status` / `git log -5`, and resumes at the first unchecked step.
- **Change**: land code, its test/gate, and any contract doc in the same diff. Never commit process state (`.work/`, `.superpowers/`, `.workbuddy/`, logs, diffs, briefs, plans); archive it to `../floom-wip/<batch>/` with a `MANIFEST.md` instead. `just gate no-scratch` enforces this boundary.
- **Finish**: run the relevant `scripts/check-*.sh` / `scripts/gate.sh`, then update the current-state table (and next steps / blockers) in `docs/progress.md` — state only, never append a log. Commit body states why and how it was verified.
- **Hand off / interrupt**: overwrite `.work/STATUS.md` (goal, base commit, done, next 1–3 steps, blockers, verification run or owed, key references) and tick `.work/todo.md`. Long-lived or cross-person items go to issues/PRs.

## Language

Code, comments, rustdoc, commit messages and this file are written in English.
User-facing documents under `docs/` are Chinese, because that is the language
their reader uses — do not translate them to match this file.

## Layout

Ten layers, L0–L9, dependencies downward only: the layer table and
`scripts/check-architecture-deps.sh` are the source of truth. Sources live under
`crates/{core,system,frontend,widgets,platform,render,native,devtools,app}`.
`crates/ecosystem` holds three **separate workspaces** (`floom-ui`,
`floom-editor`, `plugins`) that the root workspace does not build.

`crates/vendor` holds upstream forks; keep their layout and formatting so a
re-sync stays a copy rather than a merge.

A module is `src/name.rs`, never `src/name/mod.rs`. `just gate module-paths`
enforces it, because both spellings compile and nothing else would notice the
tree drifting back to two conventions.

## Style

- Take the shortest diff that fully works, then make it read like the file it
  lands in. No wrapper layers, no one-off directories, no `*_impl` shadow APIs.
- Comments state the reason, or the reason a thing is not done yet. Three lines
  is the budget. Delete any comment that restates the code.
- A colour in a design-system widget comes from that crate's `tokens.rs`;
  `just gate style` fails on literals.
- Absolute values that only hold on one machine belong in a `shortcut:` comment
  with what would replace them.
- `crates/app/floom` is `#![forbid(unsafe_code)]`. Raw pointers, FFI structs and
  `unsafe impl Send` live in the platform crate that owns the pointer, behind a
  safe wrapper; `#[unsafe(no_mangle)]` in the façade is fine.

## Tests and gates

New behaviour gets a test that fails without it; a new branch, loop, parser or
FFI entry point is never "obviously fine". Prove a gate can go red before
trusting it green — mutate the code it guards and watch it fail.

`scripts/gate.sh` (or `just gate`) is the real gate; `dependencies`,
`rustdoc-examples` and `platform-evidence` are its agent-governance checks. CI runs four workflows:
`ci-core` (three-OS `cargo test`, clippy, MSRV, fmt, typos, deny, architecture,
module paths), `ci-platform` (android/iOS/OHOS cross checks and the device
probe), `ci-plugins`, and `docs`.

CI green is a claim about the commands it ran, not about the product: read
"What CI actually proves" in [`docs/developer-experience.md`](docs/developer-experience.md)
before claiming a feature works. `cargo check` is not a test run, a
cross-target `check` never executes a line, and a test that needs a feature the
job does not enable has not run.

**Verification has a budget, and a test has to be worth its runtime.** Read
[`.pi/skills/verification-budget/SKILL.md`](.pi/skills/verification-budget/SKILL.md)
before writing a test or starting a check that takes minutes:

- A test exists for one named question — *this fails if ___.* No nameable failure,
  no test; a test that can never go red is worse than none, because it looks like
  coverage.
- Make it fail for that reason first. `is_ok()` is not an assertion when the bug
  you fear returns `Ok` with the wrong value.
- A file whose assertion is "it compiles" says so in one line —
  `// compile-only: <the question>`. Gate `tests-assert`
  (`scripts/check-test-assertions.sh`) enforces the choice across every
  `*/tests/*.rs`.
- Unit tests stay under a second each, integration files under ten, and one
  command under 5 minutes; two tries per hypothesis.
- Batch, do not drip: write the whole section, then run one verification pass at
  the end. No `cargo test` / gate / CI after every edit, and when the user says
  "no tests or CI for now", nothing runs until they say so — write down the
  command the single pass owes and report it as owed.
- Local iteration can use Ohm (installed as the `ohm` rustup toolchain): faster
  and ~40–55% smaller `target/`. Invoke it as
  `OHM_BIN=$(dirname "$(rustup which --toolchain ohm rustc)"); PATH="$OHM_BIN:$PATH" cargo <cmd>`
  — `cargo +ohm` fails here (`~/.cargo/bin/cargo` is a direct symlink) and
  `rustup run ohm cargo` alone picks up the stable `rustc`. `PATH="$OHM_BIN:$PATH" cargo gc`
  cleans idle artifacts. Ohm is an experimental fork — the gate, CI and release
  evidence stay on 1.99.1.
- Anything that needs a phone, an account, a signature or an eye goes to
  [`docs/testing/manual-checks.md`](docs/testing/manual-checks.md) — 目的 / 操作 /
  验收标准 / 结果, with the result column filled by the human who ran it.
- CI waits are defects: no fixed `sleep` polling, `timeout-minutes` on every job
  that boots something, expensive platform smoke tests on a schedule or the
  `ci-ios` label instead of every push.

## Standing rules

1. Every CI claim must be true and checkable: name the command, the target and
   the evidence, or say it is unverified. "Passed" for something that never ran
   is the one failure mode this project cannot afford.
2. When touching code, align it with the surrounding conventions (Google
   Flutter is the reference for layout of files, tests and comments): one file
   one responsibility, clean directory, comments that explain rather than
   narrate. A diff should leave the repository tidier than it found it.
