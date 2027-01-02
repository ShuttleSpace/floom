<!-- SPDX-License-Identifier: MIT -->
# M-01-PREP Stage 4 — First Consumer Proposal

**Status: PROPOSAL ONLY.** No consumer is modified, no public API is added, no opt-in path exists in
code. This document names where a certification view *could* be read and what would have to be true
for that to be safe.

## 1. The consumer contract that already exists

`crates/app/floom/src/platform.rs:60-120` — `trait PlatformBackend`:

```rust
fn capabilities(&self) -> PlatformCapabilities;
fn supports(&self, cap: Capability) -> bool { self.capabilities().supports(cap) }
fn require(&self, cap: Capability, policy: OnUnsupported) -> Result<(), PlatformError>;
```

`supports` is a pure bitflag test on a runtime preset. `require` turns a `false` into either a
`eprintln!` warning (`OnUnsupported::Warn`) or a `PlatformError { backend, capability }`
(`OnUnsupported::Fail`). Both are **runtime claims**, not certifications, and D3 says they must not
change behaviour.

## 2. Real consumers found by reading, not guessing

| Consumer | Location | What it asks | Suitable as first opt-in? |
|---|---|---|---|
| `TuiPlatform::set_text` | `crates/platform/floom-platform-tui/src/lib.rs:179` | `capabilities().supports(Capability::CLIPBOARD)` before writing OSC 52 | **Yes — see §3** |
| `FakePlatform::clipboard` | `crates/platform/floom-platform/src/fake.rs:433,441` | same bit before serving a fake clipboard | No — test double |
| `NoBackend` warn/fail tests | `crates/app/floom/src/platform.rs:1501,1510` | `require` on a backend with no caps | No — test only |
| `floom-probe` native view print | `examples/floom-probe/src/main.rs:141` | `capabilities().supports(Capability::NATIVE_VIEW)` after installing a provider | No — diagnostic print |
| `examples/floom-*` | `examples/` | **nothing** — grep for `platform::require` / `require(Capability` across `examples/` returned empty | No consumer exists |

There is no product code that calls `platform::require` or `platform::supports`. The only
non-test, non-diagnostic consumer in the tree is the TUI clipboard write.

## 3. Recommended first consumer: `TuiPlatform` clipboard

| Field | Value |
|---|---|
| Location | `crates/platform/floom-platform-tui/src/lib.rs:179-190` |
| Current call | `if !self.host.capabilities().supports(Capability::CLIPBOARD) { return false; }` |
| Platform ID source | `TuiPlatform`'s own `PlatformId` (`40:1`, `lib.rs:60`) — **not** usable as a certification identity |
| Capability ID source | `Capability::CLIPBOARD` → canonical `clipboard` (OR-05 `raw/source-mapping.json`) |
| Provider ID source | none exists. TUI's clipboard is OSC 52 written by `TuiPlatform` itself; a Provider ID would have to be approved (`tui-osc52` is a proposal only) |
| CertificationRecord input | would be a `&[CertificationRecord]` handed in by the caller — there is no such caller today |
| `Missing` behaviour | must stay `false` (unsupported), which is what the current bit test already yields when the bit is off |
| `Found` behaviour | would consult the record's `DeclaredSupport`; a `Pending`/`Unsupported` record must **not** flip the answer to true |
| `Conflict` behaviour | must be treated as unsupported, never as "pick the first" |
| Deprecated | record present with `deprecate` event → report `Unsupported`, never `Missing` |
| SourceDrift | **not** expressible here. It belongs in the adapter layer (D3), because a TUI cannot know the evidence hash changed |
| Keeping old behaviour | the bit test stays the *first* gate; the certification view can only narrow, never widen |

## 4. Why TUI and not desktop macOS

The macOS clipboard has the better evidence (`initial-record-candidate.md`), but the desktop app has
**no** clipboard consumer: `Platform::clipboard()` (`crates/platform/floom-platform/src/lib.rs:118-122`)
is never called from `crates/app/` or `crates/widgets/` — grep for `read_clipboard` / `write_clipboard`
returned nothing outside tests. Adding a certification lookup to a call path nobody walks would prove
nothing.

The TUI path is the opposite: a real consumer, a real `Clipboard` impl, and a capability whose
implementation is small enough to review in one screen. It is also the honest one — `get_text`
returns `None` because the terminal cannot reply, which is exactly the kind of limitation a
certification record should be able to state.

## 5. What this proposal does not do

- Does not add a `CertificationLookup` parameter to `PlatformBackend` or any public API.
- Does not read a matrix file (none exists).
- Does not change `supports` / `require`.
- Does not implement `SourceDrift`.
- Does not select a real Provider ID (`tui-osc52` is unapproved).

## 6. Prerequisites before this becomes C-03

1. A matrix file exists with an approved `tui` × `clipboard` × `<provider>` record.
2. The Provider ID is approved (OD-M01-1).
3. A decision on where the record slice comes from — compile-time embed, caller argument, or a
   `const` table. D1 says declarative file; it does not say how a consumer reads it without a loader.
4. Tests that the old `supports` answer is unchanged for every existing TUI test.

Item 3 is the real blocker: ADR-06 D1 forbids a runtime Registry, so the consumer has to be handed
the records by whoever owns the file. That wiring does not exist and is not authorized.

## 7. Related

- `docs/architecture-2.0/adr-06-finalization/compatibility-and-migration-policy.md`
- `docs/architecture-2.0/adr-06-finalization/or-05/final-owner-decision-proposal.md`
- `docs/architecture-2.0/adr-06-finalization/m-01-prep/readiness/matrix-governance-proposal.md`
- `crates/platform/floom-platform/src/certification.rs:83-139` (`CertificationLookup`, `query_certification`)
