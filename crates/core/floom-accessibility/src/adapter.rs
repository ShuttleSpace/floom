// SPDX-License-Identifier: MIT
//! Accessibility adapter ABI: what a platform backend must implement to expose
//! the semantics tree to an OS assistive-technology API.

use std::collections::HashMap;

use bitflags::bitflags;
use floom_types::ElementId;

use crate::semantics::{
    SemanticsAction, SemanticsDiff, SemanticsNode, SemanticsRole, SemanticsState,
};

bitflags! {
    /// Accessibility features a backend or its OS integration can provide.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
    pub struct AccessibilityCapabilities: u32 {
        /// A screen reader can consume the published semantics tree.
        const SCREEN_READER = 1 << 0;
        /// Actions such as [`SemanticsAction::Activate`] can be delivered.
        const ACTION_INVOKE = 1 << 1;
        /// [`SemanticsAction::SetValue`] is supported.
        const VALUE_SET     = 1 << 2;
        /// [`SemanticsAction::ScrollIntoView`] is supported.
        const SCROLL        = 1 << 3;
        /// Live-region announcements are supported.
        const LIVE_REGION   = 1 << 4;
        /// A native OS a11y bridge is actually wired for this backend.
        ///
        /// Backends that only retain the tree (headless/CI stubs) leave this
        /// unset: they accept updates but cannot reach the OS.
        const NATIVE_BRIDGE = 1 << 5;
    }
}

/// Snapshot of the semantics tree as currently known to an adapter.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AccessibilityFrame {
    pub nodes: HashMap<ElementId, SemanticsNode>,
    pub root: Option<ElementId>,
}

impl AccessibilityFrame {
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn get(&self, id: ElementId) -> Option<&SemanticsNode> {
        self.nodes.get(&id)
    }

    /// Apply a tree diff to the retained frame.
    pub fn apply_diff(&mut self, diff: &SemanticsDiff) {
        for (id, node) in &diff.added {
            self.nodes.insert(*id, node.clone());
        }
        for (id, node) in &diff.updated {
            self.nodes.insert(*id, node.clone());
        }
        for id in &diff.removed {
            self.nodes.remove(id);
        }
        self.root = diff.root;
    }

    /// Nodes an assistive technology should announce, in reading order.
    ///
    /// Anonymous and hidden nodes are omitted. Ties are broken left to right,
    /// and totals make the order deterministic even for non-finite bounds.
    pub fn reading_order(&self) -> Vec<(&ElementId, &SemanticsNode)> {
        let mut listed: Vec<_> = self
            .nodes
            .iter()
            .filter(|(_, node)| node.role != SemanticsRole::None)
            .filter(|(_, node)| !node.state.contains(SemanticsState::HIDDEN))
            .collect();
        listed.sort_by(|a, b| {
            a.1.bounds
                .y0
                .total_cmp(&b.1.bounds.y0)
                .then(a.1.bounds.x0.total_cmp(&b.1.bounds.x0))
        });
        listed
    }
}

/// Translates semantics diffs into a concrete assistive-technology API.
pub trait AccessibilityAdapter {
    /// Apply the diff produced by [`SemanticsTree::collect_updates`](crate::SemanticsTree::collect_updates).
    fn update(&mut self, diff: &SemanticsDiff);
    fn capabilities(&self) -> AccessibilityCapabilities;
    /// Request an action on a node.
    ///
    /// Returns `true` only when the action reached a handler: a backend without
    /// a native bridge, or a node without a handler, reports `false` so callers
    /// can fall back to synthesized input.
    fn perform_action(&mut self, node: ElementId, action: SemanticsAction) -> bool;
    /// Drop all retained state (used when a window/tree is torn down).
    fn reset(&mut self);
}

/// Adapter for backends that have no native a11y bridge yet.
///
/// It still retains the published tree so tooling and tests can inspect it, but
/// [`AccessibilityAdapter::perform_action`] always reports `false` because no
/// OS delivery path exists. `NATIVE_BRIDGE` is intentionally left to the caller.
#[derive(Debug, Clone)]
pub struct CapabilityLimitedAccessibilityAdapter {
    caps: AccessibilityCapabilities,
    frame: AccessibilityFrame,
}

impl CapabilityLimitedAccessibilityAdapter {
    pub fn new(caps: AccessibilityCapabilities) -> Self {
        Self {
            caps,
            frame: AccessibilityFrame::default(),
        }
    }

    pub fn frame(&self) -> &AccessibilityFrame {
        &self.frame
    }

    pub fn node_count(&self) -> usize {
        self.frame.node_count()
    }
}

impl AccessibilityAdapter for CapabilityLimitedAccessibilityAdapter {
    fn update(&mut self, diff: &SemanticsDiff) {
        self.frame.apply_diff(diff);
    }

    fn capabilities(&self) -> AccessibilityCapabilities {
        self.caps
    }

    fn perform_action(&mut self, _node: ElementId, _action: SemanticsAction) -> bool {
        // No native bridge is wired for this backend; the action cannot be
        // delivered to the OS.
        false
    }

    fn reset(&mut self) {
        self.frame = AccessibilityFrame::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use floom_types::Rect;

    #[test]
    fn apply_diff_updates_retained_nodes_and_root() {
        let one = ElementId::new(1, 1);
        let two = ElementId::new(2, 1);
        let mut frame = AccessibilityFrame::default();
        frame.apply_diff(&SemanticsDiff {
            added: vec![(one, SemanticsNode::new(SemanticsRole::Button))],
            updated: vec![],
            removed: vec![],
            root: Some(one),
        });
        assert_eq!(frame.node_count(), 1);
        assert_eq!(frame.root, Some(one));

        frame.apply_diff(&SemanticsDiff {
            added: vec![(two, SemanticsNode::new(SemanticsRole::Link))],
            updated: vec![(
                one,
                SemanticsNode::new(SemanticsRole::Button).with_label("changed"),
            )],
            removed: vec![one],
            root: Some(two),
        });
        assert_eq!(frame.node_count(), 1);
        assert!(frame.get(one).is_none());
        assert_eq!(frame.get(two).map(|n| n.role), Some(SemanticsRole::Link));
        assert_eq!(frame.root, Some(two));
    }

    #[test]
    fn reading_order_filters_anonymous_and_hidden_nodes() {
        let mut frame = AccessibilityFrame::default();
        let (a, b, c, hidden, anonymous) = (
            ElementId::new(1, 1),
            ElementId::new(2, 1),
            ElementId::new(3, 1),
            ElementId::new(4, 1),
            ElementId::new(5, 1),
        );
        let at = |x, y| Rect {
            x0: x,
            y0: y,
            x1: x + 10.0,
            y1: y + 10.0,
        };
        frame.nodes.insert(
            b,
            SemanticsNode::new(SemanticsRole::Button).with_bounds(at(20.0, 0.0)),
        );
        frame.nodes.insert(
            a,
            SemanticsNode::new(SemanticsRole::Button).with_bounds(at(0.0, 0.0)),
        );
        frame.nodes.insert(
            c,
            SemanticsNode::new(SemanticsRole::Button).with_bounds(at(0.0, 20.0)),
        );
        frame.nodes.insert(
            hidden,
            SemanticsNode::new(SemanticsRole::Button)
                .with_bounds(at(0.0, -10.0))
                .with_state(SemanticsState::HIDDEN),
        );
        frame.nodes.insert(
            anonymous,
            SemanticsNode::new(SemanticsRole::None).with_bounds(at(-10.0, -10.0)),
        );
        let order: Vec<ElementId> = frame
            .reading_order()
            .into_iter()
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(order, vec![a, b, c]);
    }

    #[test]
    fn enabled_is_true_unless_explicitly_disabled() {
        assert!(SemanticsNode::new(SemanticsRole::Button).is_enabled());
        assert!(
            SemanticsNode::new(SemanticsRole::Button)
                .with_state(SemanticsState::ENABLED)
                .is_enabled()
        );
        assert!(
            SemanticsNode::new(SemanticsRole::Button)
                .with_state(SemanticsState::FOCUSED)
                .is_enabled()
        );
        assert!(
            !SemanticsNode::new(SemanticsRole::Button)
                .with_state(SemanticsState::DISABLED)
                .is_enabled()
        );
    }
}
