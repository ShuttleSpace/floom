<!-- SPDX-License-Identifier: MIT -->
# M-01-PREP Stage 2 — Initial Certification Record Candidate

**Status: PROPOSAL ONLY.** No `CertificationRecord` is created, no Provider ID is approved, no
matrix file exists. This document names the one tuple with the least to apologize for, and says
exactly which half of it is unproven.

## 1. Recommended candidate

| Field | Proposed value |
|---|---|
| Platform | `desktop_macos` |
| Capability | `clipboard` |
| Provider | `nspasteboard` (proposed ID, **not approved**) |

This is a *capability* record, not a text-field record. `provider-inventory.md` §4 explains why every
text provider is currently a bad first record: each is missing a device row written against its own
implementation.

## 2. Implementation location and behaviour

- `crates/platform/floom-platform-desktop/src/clipboard.rs:43` `system_read_text() -> Option<String>`
- `crates/platform/floom-platform-desktop/src/clipboard.rs:49` `system_write_text(text: &str) -> bool`
- `crates/platform/floom-platform-desktop/src/clipboard.rs:56` `read_text(&NSPasteboard) -> Option<String>`
- `crates/platform/floom-platform-desktop/src/clipboard.rs:62` `write_text(&NSPasteboard, &str) -> bool`
- `crates/platform/floom-platform-desktop/src/clipboard.rs:70` `string_type() -> &'static NSPasteboardType`

The macOS arm is a real `NSPasteboard` read/write, not an in-process `String`. That distinction is the
whole capability: `capabilities.rs:60-67` states a clipboard another process cannot read is not a
clipboard. The bit is set from the same fact —
`crates/platform/floom-platform-desktop/src/native.rs:490-492`:

```rust
if cfg!(target_os = "macos") {
    caps.caps |= Capability::CLIPBOARD;
}
```

The Linux and Windows arms (`clipboard.rs:161,250,266`) are stubs returning `None`/`false`, so the
same `desktop` code path must **not** be certified as `desktop_linux` or `desktop_windows`. This is
the strongest argument for the per-OS desktop platform IDs D2 proposes.

## 3. Test evidence

`crates/platform/floom-platform-desktop/src/clipboard.rs` — 6 `#[test]`:

| Test | What it holds down |
|---|---|
| `text_round_trips_through_the_pasteboard` | write then read returns the same string |
| `an_empty_pasteboard_reads_as_no_text` | empty → `None`, not `Some("")` |
| `a_printing_tools_newline_is_not_part_of_the_text` | the shell-tool arms strip their trailing newline |
| `a_wayland_read_is_taken_verbatim` | the Wayland arm does not over-trim |
| `an_empty_read_is_no_text` | same rule for the tool arms |
| `text_round_trips_through_the_session_clipboard` | session-clipboard arm round trip |

The pasteboard tests use a **private** pasteboard (`private_pasteboard()` at `clipboard.rs:295`) so a
test run does not disturb the person's own clipboard — which also means the tests cannot prove the
*system* pasteboard is reachable from another process. That is what the device row is for.

## 4. Real platform verification

`docs/gates/macos.md` item 4, status **pass**. The evidence cell records two independent halves:

1. In-app: the example wrote `floom-macos clipboard probe 3e7b` and read it back
   (`clipboard write=true read_back=Some("…") matched=true`).
2. **Cross-process**: the driver read the same string out of the process entirely
   (`pasteboard=floom-macos clipboard probe 3e7b`).

Half 2 is the one that cannot be faked by an in-memory `String`, and it is why this candidate beats
the text providers.

## 5. Unverified scope

- **IME/`NATIVE_VIEW` interaction**: none claimed by this record.
- **Clipboard formats**: text only. Image/HTML/RTF pasteboard types are not implemented and not
  claimed.
- **Linux/Windows**: stubs. Not covered by this record and must not inherit it.
- **Clipboard change notification**: not implemented; the capability is read/write only.
- **Fresh-build re-run**: the gate row is from a 2026-11-29 build. The current baseline
  (`b5619b41`) has not re-driven the macOS clipboard row in this round, and this round is not
  authorized to run a GUI app. Recorded as a gap, not assumed green.

## 6. Recommended state

| Dimension | Recommendation | Reason |
|---|---|---|
| `ImplementationEvidence` | `Present` | Code exists, 6 unit tests, a device row with cross-process proof |
| `CertificationStatus` | `Pending` | No Owner-approved reviewer has signed a `ReviewRecord`; no Provider ID is approved |

`Present + Pending` is a legal pair in `crates/platform/floom-platform/src/certification.rs`
`validate_state` (only `Supported` is restricted). It is also the honest one: the implementation
claim is evidenced, the certification claim is not yet made by anyone with authority to make it.

**`Supported` is not recommended this round.** `docs/progress.md` and every prior package say a green
`cargo test` over `floom-platform` does not certify a Provider; declaring `Supported` would convert
the first matrix record into exactly the over-claim `capabilities.rs` was written to prevent.

## 7. Why this tuple is the right first record

1. **Both dimensions are separable.** The code (`Present`) and the review (`Pending`) are supported by
   different evidence, which exercises the ADR-06 two-dimension rule instead of hiding behind it.
2. **The platform ID is genuinely per-OS.** `desktop_macos` is correct *because* Linux/Windows differ;
   a bare `desktop` record would silently certify three platforms with one macOS fact.
3. **The capability has a cross-process proof.** No other candidate has evidence that crosses a
   process boundary.
4. **It fails closed.** If the record were removed, `query_certification` returns `Missing`, which
   projects to `DeclaredSupport::Unsupported` — the safe answer.
5. **It does not block a better record later.** A `desktop_macos` × `ime` record can follow once the
   native-field gate row is written against `MacTextProvider`.

## 8. What the Owner would have to authorize

Creating even this one record needs, separately: approval of the `nspasteboard` Provider ID, approval
of the matrix file path, an assigned reviewer role, and a `reviewed_on` date with an
`evidence_reference` that points at this document plus `docs/gates/macos.md` item 4. None of that
exists yet. See `owner-decisions-required.md` OD-M01-1 … OD-M01-4.
