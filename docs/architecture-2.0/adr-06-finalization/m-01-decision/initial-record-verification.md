<!-- SPDX-License-Identifier: MIT -->
# Initial Record Verification — `desktop_macos` × `clipboard` × `nspasteboard`

**Status: CANDIDATE ONLY — NOT CREATED, NOT REVIEWED, NOT `Supported`.** Recommendation if all
approvals and review are provided: `ImplementationEvidence::Present` + `CertificationStatus::Pending`
(never `Supported` in this round).

## 1. Historical macOS clipboard gate (original definition)

`docs/gates/macos.md:10` (gate row 4, "Clipboard read/write", status **pass**):

- macOS `Clipboard` is `NSPasteboard`, not a `String` field (`crates/platform/floom-platform-desktop/src/clipboard.rs`).
- The example writes `floom-macos clipboard probe 3e7b` and reads it back
  (`clipboard write=true read_back=Some("…") matched=true`).
- The same string was read **out of the process entirely** by the driver:
  `pasteboard=floom-macos clipboard probe 3e7b`.
- Two unit tests cover the round trip, including a CJK string, on a private pasteboard so the
  person's own clipboard is not disturbed (`clipboard.rs:302-347`).
- Additional gate evidence: `docs/gates/macos.md:128` — `floom drive --at 127.0.0.1:7914 clipboard set
  "driven text 汉字"` → `set=true`; `clipboard get` → `clipboard="driven text 汉字"`; `pbpaste` reads
  the same system clipboard.
- Windowed app probe contract: `scripts/manual/macos-smoke.sh:39` requires `matched=true`
  ("the system clipboard round-tripped through NSPasteboard").

## 2. Targeted re-verification performed this round

Commands (offline, locked, pinned toolchain 1.99.1):

- `cargo test -p floom-platform-desktop --features winit --offline --locked clipboard`
  → exit 0; lib tests: `clipboard::tests::an_empty_pasteboard_reads_as_no_text` ok,
  `clipboard::tests::text_round_trips_through_the_pasteboard` ok; `tests/lifecycle.rs`
  `desktop_clipboard_and_ime` ok (filter match); all four lockfiles unchanged.
- Re-run with `-- --nocapture` to inspect the skip diagnostic.

**Critical result:** the round-trip test **did not exercise the round trip**. It printed:

```
floom-platform-desktop: this process has no pasteboard daemon (write=true, changeCount=0),
skipping the round trip; the general pasteboard is covered by scripts/manual/macos-smoke.sh
```

The test returns early when no pasteboard daemon is reachable (`clipboard.rs:315-322`). So the
headless "ok" is a pass without the round-trip assertions; it does **not** re-establish
`Present` on its own. The only assertion exercised in the unit run was the empty-pasteboard test.

The GUI/windowed path (`scripts/manual/macos-smoke.sh`, `scripts/manual/macos-gate/drv.swift`) was
**not re-run**: it needs a real window server, Screen Recording and the **Accessibility** TCC grant
for the launching process (`docs/gates/macos.md` "Blocked on TCC", lines 75-97; build driver requires
Xcode CLI tools `xcrun --find swiftc`: `scripts/manual/macos-gate/build-drv.sh`). Those conditions
were not available to this decision-prep round and TCC is an interactive user grant; no product
implementation was modified to bypass it.

## 3. Evidence assessment for the record candidate

| Field | Proposed value | Basis / limit |
|---|---|---|
| `platform` | `desktop_macos` | D2 approved per-OS Platform ID (`or-06/owner-decision-record.md` §2) |
| `capability` | `clipboard` | `Capability::CLIPBOARD` = `0x0002`, `capabilities.rs:67`; OR-06 mapping |
| `provider` | `nspasteboard` | **Pending Owner approval** — see `provider-id-decision.md` |
| `implementation` | `Present` (recommended) | Implementation exists (`clipboard.rs` macOS arm; `winit_backend.rs:831-833`); windowed gate row 4 pass; headless re-run round-trip skipped; GUI not re-run |
| `certification` | `Pending` (recommended) | No independent review, no approved reviewer, no recorded `reviewed_on`, no matrix row |
| `lifecycle` | `active` | No deprecation |
| `reviewed_on` / `reviewer` | **must not be set yet** | No approved reviewer/authority; a record with no `reviewed_on` is invalid, so no record is created |
| `evidence_reference` | candidate: `repo:crates/platform/floom-platform-desktop/src/clipboard.rs` and/or `repo:docs/gates/macos.md` | Reference must be approved and hash-pinned at creation time under Schema v1 |

## 4. Conditions before any record may be created

1. Owner approves Provider ID `nspasteboard` (`provider-id-decision.md`).
2. Owner approves matrix path and roles (`matrix-authority-decision.md`, `role-assignment.md`).
3. Reviewer independent of the proposer verifies evidence and sets `reviewed_on`; only
   `Present` + `Pending` is recommended, not `Supported`.
4. If a stronger claim is wanted, the windowed clipboard path must be re-run successfully under the
   gate procedure (requires TCC grant); this round did not do so.
5. Separate M-01 authorization is required to create the matrix/record.

## 5. Explicit non-claims

No record exists; no `Supported` claim; no risk acceptance; no code, API, Cargo or CI change.
