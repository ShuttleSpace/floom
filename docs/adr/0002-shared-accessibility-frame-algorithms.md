# ADR 0002: Share accessibility frame algorithms at the backend seam

- Status: accepted
- Date: 2026-12-19
- Context: remediation Phase 2 architecture audit

## Context

Android, iOS, desktop, and the capability-limited adapter each reimplemented
the same `SemanticsDiff` apply loop. Android and iOS also each owned copies of
reading-order sorting and hidden/anonymous filtering, and those copies drifted:

- Android and desktop treated every node without `DISABLED` as enabled.
- iOS required `ENABLED`, so an ordinary button with an empty state was reported
  as disabled.
- Android sorted with `total_cmp`; iOS used `partial_cmp().unwrap_or(Equal)`, so
  non-finite bounds could order nodes differently.
- The capability-limited adapter had a third copy of the apply loop.

## Decision

Put the platform-neutral frame operations in `floom_accessibility`:

- `AccessibilityFrame::apply_diff` applies added, updated, removed, and root in
  one place.
- `AccessibilityFrame::reading_order` filters anonymous and hidden nodes and
  orders them top-to-bottom, then left-to-right using `f64::total_cmp`.
- `SemanticsNode::is_enabled` is true unless `SemanticsState::DISABLED` is set.

Android, iOS, desktop, and `CapabilityLimitedAccessibilityAdapter` use these
methods. Backend-specific code still owns encoding, C ABI records, and handler
dispatch.

The core/add-on semantics vocabularies remain separate: `floom-core` must stay
below `floom-accessibility`, and moving the bitflags state would change the
public API and require a dependency decision. They continue to be mapped at the
app boundary; this ADR does not declare those boundary models duplicates to
delete.

## Consequences

- One definition now controls filtering, ordering, diff retention, and the
  default enabled state across backends.
- Adding a public method to `floom-accessibility` adds helper surface, but no
  crate rename, dependency, or layer move.
- Tests live at the shared layer plus Android/iOS integration tests, including
  a regression for disabled forwarding on iOS.
