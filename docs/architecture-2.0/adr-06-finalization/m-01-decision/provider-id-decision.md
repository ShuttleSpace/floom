<!-- SPDX-License-Identifier: MIT -->
# Provider ID Decision — Candidate `nspasteboard`

**Status: PROPOSED IDENTITY ONLY — NOT APPROVED, NOT REGISTERED.** No Provider registration is
created, no matrix row is written, no certification is implied.

## 1. Candidate

| Field | Proposed value |
|---|---|
| `provider` ID | `nspasteboard` |
| Platform | `desktop_macos` (D2 approved OS-specific Platform ID) |
| Capability | `clipboard` (`Capability::CLIPBOARD` = `0x0002`, `crates/platform/floom-platform/src/capabilities.rs:67`) |
| Implementation | macOS `NSPasteboard` general pasteboard adapter of `WinitPlatform` |
| Implementation owner (role) | `floom-platform-desktop` implementation owner — no person named |
| Status | PROPOSED — pending Owner approval |

## 2. Evidence that this implementation exists

- `crates/platform/floom-platform-desktop/src/clipboard.rs` (macOS arm, `#[cfg(target_os = "macos")]`):
  `system_read_text()` at :43, `system_write_text()` at :49, `read_text()`/`write_text()` on
  `NSPasteboard` at :56/:62, `string_type()` at :70; clears contents before writing (:18-26); reads
  `stringForType:` and treats nil as `None` (:27-34).
- `crates/platform/floom-platform-desktop/src/winit_backend.rs:831-833`:
  `fn clipboard(&mut self) -> Option<&mut dyn floom_platform::Clipboard> { Some(self) }`.
- `crates/platform/floom-platform/src/lib.rs:118-122`: `Platform::clipboard()` trait method.
- Test evidence: `clipboard.rs:302-347` (`text_round_trips_through_the_pasteboard` on a private
  pasteboard), `clipboard.rs:335-347` (empty pasteboard → `None`); windowed evidence in
  `docs/gates/macos.md:10`.

## 3. Naming rules checked

Source: `docs/architecture-2.0/adr-06-finalization/identity-registry-proposal.md:49-81`.

- Exact lowercase ID matching `^[a-z][a-z0-9_]*$` → `nspasteboard` matches.
- No platform/version suffix making identity conditional on a release → matches.
- Must be explicitly declared by the implementation owner and Owner-approved → **not yet done**.
- Provider IDs are terminal on deprecation and must not be reused → recorded.
- Never inferred from package names, diagnostic strings, bitflags or probes → this is a proposal for
  explicit approval, not an inference.
- A Provider ID does not imply certification; a matrix record without a registered Provider ID is
  rejected (`identity-registry-proposal.md:68-70`) → both still needed.

## 4. Not done / limits

- `or-06/owner-decision-record.md` states: "No real Provider ID is approved or registered."
- `docs/architecture-2.0/adr-06-finalization/or-05/raw/source-mapping.json` has
  `provider_ids.real_ids_approved = []`.
- This package does **not** add `nspasteboard` to any registry or create a record; no schema/registry
  file for Provider IDs currently exists.

## 5. Requested Owner decision

Approve or reject the exact Provider ID string `nspasteboard` for `desktop_macos` × `clipboard`, and
name the implementation owner; if the name is changed, a new candidate must be submitted. Approval of
the ID does not approve M-01, a record, or certification (`Present`/`Pending` is still not `Supported`).
