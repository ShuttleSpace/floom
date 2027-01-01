# Canonical Identity Registry Proposal

**Status: PROPOSED — PENDING OWNER APPROVAL.** This is a governance registry, not a runtime provider registry and not a discovery mechanism. No real Provider ID or certification record is declared by this proposal.

## 1. Common rules (D2)

- IDs are ASCII lowercase and match `^[a-z][a-z0-9_]*$`.
- Matching is exact: no trim, no case folding, no normalization.
- Unknown IDs, unknown capability bits, or an unregistered Provider are rejected/fail closed; no default mapping exists.
- A deprecated Platform/Capability/Provider/record ID retains its history and is never reactivated or reused. Its identity triple remains reserved.
- Provider registration is explicit and owner-authored in the registry; no runtime discovery, probing, or implicit registration is allowed.
- `platform_version` is stored on a record as a review scope/runtime version; it is never used as a substitute for a platform identity.

## 2. Capability IDs

Freeze the eight PlatformCapabilities IDs and bit mappings for schema v1 (D2):

| Canonical capability ID | Legacy bit (u16) | Scope |
|---|---:|---|
| `windowing` | `0x0001` | Top-level window creation and lifecycle |
| `clipboard` | `0x0002` | Clipboard read/write |
| `ime` | `0x0004` | Text input method/composition integration |
| `accessibility` | `0x0008` | Accessibility tree/actions |
| `webgpu` | `0x0010` | GPU rendering path |
| `software_render` | `0x0020` | Software rendering path |
| `touch` | `0x0040` | Touch input |
| `native_view` | `0x0080` | Native view hosting/integration |

Rules:

- These IDs cover the current known bits; they are not generated from capability bitflags and do not authorize a certification record.
- An unknown bit (any bit outside the known set, or a future bit without an explicit schema/registry decision) has no default ID or mapping and fails closed.
- Adding or redefining a capability requires an explicit registry/schema change and a new review; an existing ID's meaning is never silently changed.
- The POC used the same eight-capability vocabulary for synthetic testing; that was a fixture binding, not a certification of any platform.

## 3. Platform IDs

### Approved candidates for formal inclusion (D2)

| Platform ID | Meaning |
|---|---|
| `web` | Browser/Web target |
| `tui` | Terminal user-interface target |
| `embedded` | Embedded target class; an internal target sub-scope must be stated in `platform_version`/evidence when relevant |
| `ios` | iOS |
| `android` | Android |
| `ohos` | OpenHarmony |

### Desktop scope — explicit subdecision

The bare ID `desktop` does **not** identify one OS, and the PoC used only synthetic platform values. The recommended resolution:

| Platform ID | Meaning |
|---|---|
| `desktop_macos` | macOS desktop target |
| `desktop_linux` | Linux desktop target |
| `desktop_windows` | Windows desktop target |

Recommendation: use these three OS-specific IDs for `Supported` claims and leave bare `desktop` for nothing or as a non-certifying grouping alias only if the Owner explicitly approves that alias. If the Owner instead approves a bare `desktop` aggregate certification identity, the approval MUST define:

1. the complete set of target OSes the aggregate represents;
2. that a `Supported` aggregate record requires reviewed evidence covering every declared target;
3. that evidence for one OS or a subset never confers aggregate `Supported`.

Until that subdecision is recorded, bare `desktop` cannot assert `Supported` in Schema v1.

### Platform ID requirements for later additions

A new platform ID requires owner-approved registry addition, a stable definition, and a recorded scope. A platform version string (e.g. an OS version) cannot create a new platform identity.

## 4. Provider IDs

There are currently no canonical real Provider IDs approved by this proposal. Provider identity is owned by the implementation owner, not inferred from code location, package name, or runtime probes.

Registration requirements for each real Provider ID:

- Explicitly declared by its actual implementation owner in the identity registry.
- Stable lowercase ID matching `^[a-z][a-z0-9_]*$`; no platform/version suffix that would make identity conditional on a release string.
- Owner-supplied definition (what implementation it names, scope/platforms, owner/contact or role) and an owner-approved status.
- No runtime Provider discovery or probing; no automatic registration from a plugin, feature flag, or binary symbol.
- Provider IDs are terminal on deprecation and cannot be reused for a different implementation.
- A provider ID does not imply certification; certification requires a separate, reviewed matrix record with evidence. Conversely, a matrix record without a registered provider ID is rejected.

## 5. Record IDs and identity triples

- `record_id` follows the same lowercase ID syntax and may not be reused after deprecation.
- A record's identity is the triple Platform × Capability × Provider.
- One `record_id` may have contiguous revisions with the same triple; columns in the triple are immutable for its entire history.
- Two different `record_id` values with the same triple are invalid and rejected.
- A deprecated record retains its triple and record ID; no new record may claim either.
- Record IDs are assigned by the authoritative matrix process; this proposal assigns none.

## 6. Failure and conflict behavior

| Situation | Behavior |
|---|---|
| Unknown platform/capability/provider ID | Fail closed; schema/registry validation error |
| Unknown capability bit | No mapping; fail closed |
| Duplicate triple from different `record_id` | Reject/Conflict; never declare Supported |
| Missing record | `Missing` (C-02 semantics unchanged); never converted to `Absent` |
| Explicit `Absent` implementation | `Found` with implementation `Absent`; distinct from `Missing` |
| Deprecated record | Adapter-level tombstone distinct from `Missing` and active `Found`; externally `Unsupported` |
| Provider has no registry entry | Reject certification record creation; no implicit provider |

## 7. What this proposal does not do

It does not add entries to source code, modify `PlatformCapabilities`/`PlatformBackend`, implement a registry or loader, create a matrix file, or certify any platform/provider. Registry population and authoritative maintenance roles are C-03 entry prerequisites (see `c03-readiness-criteria.md`).
