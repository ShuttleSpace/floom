//! The driven vocabulary: one set of operations every host can answer.
//!
//! A gate row is only as good as the run behind it, and today each platform is
//! driven by its own tool — `idb` on iOS, `adb` on Android, `hdc` plus `uitest`
//! on OpenHarmony, `osascript` on macOS — so the same question is asked four
//! different ways and the answers are not comparable. This module is the one
//! vocabulary instead: `tree`, `state`, `tap`, `type`, `key` and `settle`,
//! written once against [`AppRunner`], so a host carries the calls over its
//! boundary rather than inventing them.
//!
//! It is deliberately not a recorder. Every operation synthesises the same
//! `PlatformEvent` a real input would, which is what makes a driven run
//! evidence: the app cannot tell a driver from a finger.

use floom_accessibility::{SemanticsAction, SemanticsRole};
use floom_platform::{KeyCode, Platform, PlatformEvent, PointerButton};
use floom_types::{ElementId, Modifiers, Point, Rect, WindowId};

use crate::AppRunner;
use floom_renderer::Presenter;

/// One node as a driven client sees it.
///
/// The tree is the accessibility tree rather than the scene graph: a client can
/// see, name and press what is in here, and nothing else is worth driving.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Position in the flattened tree, stable for one run.
    pub index: usize,
    /// The element a `tap` by index reaches.
    pub id: ElementId,
    /// Role, lower-case: `button`, `text_field`, `static_text`, …
    pub role: &'static str,
    /// What a screen reader announces.
    pub label: String,
    /// The text the node holds, for a field or a label that carries one.
    pub value: String,
    /// Where the node was laid out, in logical points.
    pub rect: Rect,
    /// Actions a client may send, by the names it would use.
    pub actions: Vec<&'static str>,
}

/// What the app is doing, without describing its whole tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct State {
    /// Held focus, if any.
    pub focused: Option<ElementId>,
    /// How many nodes the tree holds.
    pub nodes: usize,
    /// Whether the keyboard ring is on, i.e. the last input was a key.
    pub keyboard_navigation: bool,
    /// Whether an OS control owns the text, so the framework's own text widget
    /// is not painting.
    pub native_text: bool,
}

/// Drives a running app through the operations a test or an agent uses.
pub struct Driver<'a, R: Presenter, P: Platform> {
    runner: &'a mut AppRunner<R>,
    platform: &'a mut P,
    window: WindowId,
}

impl<'a, R: Presenter, P: Platform> Driver<'a, R, P> {
    pub fn new(runner: &'a mut AppRunner<R>, platform: &'a mut P, window: WindowId) -> Self {
        Self {
            runner,
            platform,
            window,
        }
    }

    /// The tree in reading order: top to bottom, then left to right.
    ///
    /// The tree a host builds is keyed by element id, which is not an order a
    /// person or a script would read, and differs between runs. Sorting on the
    /// boxes makes the same app yield the same list, which is the only way two
    /// runs — on one host or across hosts — can be compared at all.
    pub fn tree(&self) -> Vec<Node> {
        let mut nodes: Vec<Node> = self
            .runner
            .host()
            .semantics()
            .iter()
            .map(|(id, node)| Node {
                index: 0,
                id,
                role: role_name(node.role),
                label: node.label.clone(),
                value: node.value.clone(),
                rect: node.bounds,
                actions: node.actions.iter().map(action_name).collect(),
            })
            .collect();
        nodes.sort_by(|a, b| {
            a.rect
                .y0
                .partial_cmp(&b.rect.y0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(
                    a.rect
                        .x0
                        .partial_cmp(&b.rect.x0)
                        .unwrap_or(std::cmp::Ordering::Equal),
                )
                .then_with(|| a.label.cmp(&b.label))
        });
        for (index, node) in nodes.iter_mut().enumerate() {
            node.index = index;
        }
        nodes
    }

    /// The first node whose label is `label`, which is how a script names a
    /// control without knowing its index.
    pub fn find(&self, label: &str) -> Option<Node> {
        self.tree().into_iter().find(|node| node.label == label)
    }

    /// What the app is doing right now.
    pub fn state(&self) -> State {
        State {
            focused: self.runner.host().focused(),
            nodes: self.runner.host().semantics().iter().count(),
            keyboard_navigation: self.runner.host().keyboard_navigation(),
            native_text: self.runner.host().native_text_focused(),
        }
    }

    /// A press and release at a logical point.
    pub fn tap(&mut self, at: Point) -> bool {
        let window = self.window;
        let moved = self.send(PlatformEvent::PointerMoved {
            window,
            position: at,
            modifiers: Modifiers::NONE,
        });
        let pressed = self.button(at, true);
        let released = self.button(at, false);
        moved || pressed || released
    }

    /// A press and release in the middle of a named control.
    pub fn tap_label(&mut self, label: &str) -> bool {
        match self.find(label) {
            Some(node) => self.tap(node.rect.center()),
            None => false,
        }
    }

    /// Committed text — the path a real keyboard's composed input takes.
    pub fn type_text(&mut self, text: &str) -> bool {
        let window = self.window;
        self.send(PlatformEvent::ImeCommit {
            window,
            text: text.into(),
        })
    }

    /// A key press with no modifiers.
    pub fn key(&mut self, code: KeyCode) -> bool {
        self.key_with(code, Modifiers::NONE)
    }

    pub fn key_with(&mut self, code: KeyCode, modifiers: Modifiers) -> bool {
        let window = self.window;
        self.send(PlatformEvent::Key {
            window,
            code,
            pressed: true,
            repeat: false,
            modifiers,
        })
    }

    /// Pumps until the app stops asking for frames.
    ///
    /// A driven run does not sleep: every wait is "the work I asked for has run
    /// out", which is what makes it reproducible on a loaded machine. The limit
    /// is a guard against a widget that repaints forever, not a timeout to tune.
    pub fn settle(&mut self, limit: usize) -> usize {
        let mut frames = 0;
        while frames < limit {
            let busy = self.runner.host().needs_frame();
            self.runner.pump(self.platform);
            frames += 1;
            if !busy && !self.runner.host().needs_frame() {
                break;
            }
        }
        frames
    }

    fn button(&mut self, at: Point, pressed: bool) -> bool {
        let window = self.window;
        self.send(PlatformEvent::PointerButton {
            window,
            position: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        })
    }

    fn send(&mut self, event: PlatformEvent) -> bool {
        self.runner.handle(self.platform, event);
        self.runner.pump(self.platform);
        true
    }
}

fn role_name(role: SemanticsRole) -> &'static str {
    match role {
        SemanticsRole::None => "none",
        SemanticsRole::Button => "button",
        SemanticsRole::CheckBox => "check_box",
        SemanticsRole::Radio => "radio",
        SemanticsRole::Switch => "switch",
        SemanticsRole::Slider => "slider",
        SemanticsRole::TextField => "text_field",
        SemanticsRole::TextView => "text_view",
        SemanticsRole::Image => "image",
        SemanticsRole::ImageButton => "image_button",
        SemanticsRole::Link => "link",
        SemanticsRole::Heading => "heading",
        SemanticsRole::StaticText => "static_text",
        SemanticsRole::List => "list",
        SemanticsRole::ListItem => "list_item",
        SemanticsRole::Group => "group",
        SemanticsRole::Scrollable => "scrollable",
        SemanticsRole::ProgressBar => "progress_bar",
        SemanticsRole::Tab => "tab",
        SemanticsRole::TabBar => "tab_bar",
        SemanticsRole::Dialog => "dialog",
        SemanticsRole::MenuItem => "menu_item",
        SemanticsRole::Custom(_) => "custom",
    }
}

fn action_name(action: &SemanticsAction) -> &'static str {
    match action {
        SemanticsAction::Activate => "activate",
        SemanticsAction::SetValue(_) => "set_value",
        SemanticsAction::Increase => "increase",
        SemanticsAction::Decrease => "decrease",
        SemanticsAction::ScrollIntoView => "scroll_into_view",
        SemanticsAction::Show => "show",
        SemanticsAction::Hide => "hide",
        SemanticsAction::Custom(_) => "custom",
    }
}
