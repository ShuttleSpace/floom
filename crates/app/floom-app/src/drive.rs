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

pub mod server;

/// A 24-bit BMP of `rgba` (premultiplied RGBA8, the buffer a presenter keeps).
///
/// Rows go bottom-up and are padded to four bytes — the two things that make a
/// hand-written BMP look wrong on the first try.
fn bmp(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let row = (width as usize * 3).div_ceil(4) * 4;
    let pixels = row * height as usize;
    let mut out = Vec::with_capacity(54 + pixels);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + pixels) as u32).to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(pixels as u32).to_le_bytes());
    out.extend_from_slice(&[0; 16]);
    for y in (0..height).rev() {
        let mut line = Vec::with_capacity(row);
        for x in 0..width {
            let i = ((y * width + x) * 4) as usize;
            // Premultiplied RGBA over white: a screenshot of a transparent
            // window is not a screenshot of black.
            let alpha = f32::from(rgba[i + 3]) / 255.0;
            let over = |channel: u8| {
                (f32::from(channel) + 255.0 * (1.0 - alpha))
                    .min(255.0)
                    .round() as u8
            };
            line.extend_from_slice(&[over(rgba[i + 2]), over(rgba[i + 1]), over(rgba[i])]);
        }
        line.resize(row, 0);
        out.extend_from_slice(&line);
    }
    out
}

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
    /// Which OS control holds the keyboard, when one does.
    pub native_slot: Option<u32>,
}

/// Last-frame timing the runner has measured, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Perf {
    /// Frames presented since the runner started.
    pub frames: u64,
    /// Wall time of the last frame, `None` before the first frame.
    pub frame_ms: Option<f64>,
    /// The host's own share of that frame, `None` before the first frame.
    pub paint_ms: Option<f64>,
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
            native_slot: self
                .runner
                .host()
                .native_focused()
                .map(|slot| slot.id.index()),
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
        // A control the OS owns never sees the framework's pointer events —
        // that is the point of owning it — so a press on one has to arrive the
        // way an assistive client sends it: as the node's activation.
        let activated = match self.node_at(at) {
            Some(node)
                if matches!(node.role, "text_field" | "text_view")
                    && node.actions.contains(&"activate")
                    && !self.runner.host().native_text_focused() =>
            {
                self.runner.host_mut().activate(node.id)
            }
            _ => false,
        };
        self.refresh();
        moved || pressed || released || activated
    }

    /// The smallest node whose rect holds `at`, i.e. what a press would hit.
    fn node_at(&self, at: Point) -> Option<Node> {
        self.tree()
            .into_iter()
            .filter(|node| {
                node.rect.x0 <= at.x
                    && at.x <= node.rect.x1
                    && node.rect.y0 <= at.y
                    && at.y <= node.rect.y1
            })
            .min_by(|left, right| {
                let left = left.rect.width() * left.rect.height();
                let right = right.rect.width() * right.rect.height();
                left.total_cmp(&right)
            })
    }

    /// A press and release in the middle of a named control.
    pub fn tap_label(&mut self, label: &str) -> bool {
        match self.find(label) {
            Some(node) => self.tap(node.rect.center()),
            None => false,
        }
    }

    /// Types `text` into whatever is holding the keyboard.
    ///
    /// Two paths, because the app really has two: a framework-owned field takes
    /// an `ImeCommit`, while a field the OS owns takes a range edit into the
    /// shared buffer — the same shape its own IME reports. Synthesising keys at
    /// an OS-owned field would be dropped on purpose (the framework must not
    /// edit text the platform is editing), so a driver that ignored this would
    /// type into nothing and call it a pass.
    pub fn type_text(&mut self, text: &str) -> bool {
        if self.runner.host().native_text_focused() {
            return self.type_into_native(text);
        }
        let window = self.window;
        let typed = self.send(PlatformEvent::ImeCommit {
            window,
            text: text.into(),
        });
        self.refresh();
        typed
    }

    fn type_into_native(&mut self, text: &str) -> bool {
        let host = self.runner.host();
        let Some(slot) = host.native_focused() else {
            return false;
        };
        let Some(buffer) = host.native_text_buffer(slot) else {
            return false;
        };
        let current = buffer.lock().map(|value| value.clone()).unwrap_or_default();
        let caret = host
            .native_text_selection()
            .map(|selection| selection.focus)
            .unwrap_or(current.len())
            .min(current.len());
        if !current.is_char_boundary(caret) {
            debug_assert!(false, "a native field reported a caret inside a character");
            return false;
        }
        let mut value = current;
        value.insert_str(caret, text);
        let end = caret + text.len();
        // Both halves, exactly as the platform edit path does it: the shared
        // buffer is what the app reads, the participant state is what the OS
        // control is told to show.
        if let Ok(mut buffer) = buffer.lock() {
            buffer.clone_from(&value);
        }
        self.runner.host_mut().set_native_text_state(
            slot,
            value.clone(),
            floom_types::TextSelection {
                anchor: end,
                focus: end,
            },
        );
        // Two frames: the first carries the write into the tree, the second
        // rebuilds the semantics a driver reads back.
        self.runner.pump(self.platform);
        self.runner.pump(self.platform);
        self.settle(4);
        // The write is only a write if it is still there afterwards: a platform
        // that echoes its own text back can undo it, and a driver that reported
        // success there would record a passing run that typed nothing.
        //
        // This checks the buffer the host knows about, NOT what the field shows.
        // On macOS the two have been seen to disagree, which is why
        // `docs/api/drive.md` says a driven `type` is not yet ledger evidence.
        self.runner
            .host()
            .native_text_buffer(slot)
            .and_then(|buffer| buffer.lock().ok().map(|current| *current == value))
            .unwrap_or(false)
    }

    /// A key press with no modifiers.
    pub fn key(&mut self, code: KeyCode) -> bool {
        self.key_with(code, Modifiers::NONE)
    }

    pub fn key_with(&mut self, code: KeyCode, modifiers: Modifiers) -> bool {
        let window = self.window;
        let dispatched = self.send(PlatformEvent::Key {
            window,
            code,
            pressed: true,
            repeat: false,
            modifiers,
        });
        self.refresh();
        dispatched
    }

    /// What the desktop clipboard holds, when this backend has one.
    ///
    /// `None` is "this backend cannot reach a clipboard", which the ledger
    /// needs to tell apart from "the clipboard is empty".
    pub fn clipboard_get(&mut self) -> Option<String> {
        self.platform.clipboard()?.get_text()
    }

    /// Replaces the desktop clipboard and reports whether the OS took it.
    pub fn clipboard_set(&mut self, text: &str) -> bool {
        match self.platform.clipboard() {
            Some(clipboard) => clipboard.set_text(text),
            None => false,
        }
    }

    /// Writes the last presented frame as a BMP and returns its size.
    ///
    /// The picture is the presenter's own pixels, not a re-render: a screenshot
    /// that redraws the scene can disagree with what the user saw, which is the
    /// one thing a screenshot is for. A software presenter hands over its CPU
    /// buffer; a GPU presenter pays a readback of the target texture it last
    /// presented into. Backends with no frame in hand still answer `none`.
    ///
    /// BMP rather than PNG because a PNG encoder is a dependency and five
    /// header fields are not; `sips -s format png shot.bmp` converts it.
    pub fn screenshot(&mut self, path: &str) -> Option<(u32, u32)> {
        let (width, height, rgba) = self.runner.presenter_mut().capture()?;
        let bytes = bmp(width, height, rgba);
        std::fs::write(path, bytes).ok()?;
        Some((width, height))
    }

    /// Queues `Activate` for the node called `label`, the way a client does.
    ///
    /// This is not `tap-label`: a screen reader addresses the semantic element
    /// and the runner turns that into whatever activation means for the widget,
    /// including taking focus for a text field. Driving the same door is how a
    /// ledger row can claim the client path rather than the pointer path twice.
    pub fn press(&mut self, label: &str) -> bool {
        let Some(node) = self.find(label) else {
            return false;
        };
        if !node.actions.contains(&"activate") {
            return false;
        }
        let queued = self
            .platform
            .push_accessibility_action(node.id, SemanticsAction::Activate);
        self.refresh();
        queued
    }

    /// Pumps until the app stops asking for frames.
    ///
    /// A driven run does not sleep: every wait is "the work I asked for has run
    /// out", which is what makes it reproducible on a loaded machine. The limit
    /// is a guard against a widget that repaints forever, not a timeout to tune.
    /// Runs one frame, so a reply reflects the tree the operation just changed.
    ///
    /// A driver's answer is read as evidence, and an answer that describes the
    /// frame *before* the tap is how a passing run gets recorded as a failing
    /// one — or worse, the reverse.
    fn refresh(&mut self) {
        self.runner.pump(self.platform);
    }

    /// Whether the host still wants a frame.
    ///
    /// A driven write raises no window event, so the host is the only thing that
    /// can ask for the repaint; a driver that is asked "did that reach the
    /// screen" answers here rather than by counting frames.
    /// The insets the platform reported as covered by system chrome.
    ///
    /// This is the host's record of what the *platform* said, not what layout
    /// did with it: a backend that never calls `set_content_insets` answers
    /// zeros, which is a fact about that backend rather than about the device.
    pub fn insets(&self) -> floom_types::Insets {
        self.runner.host().content_insets()
    }

    pub fn needs_frame(&self) -> bool {
        self.runner.host().needs_frame()
    }

    /// The runner's last presented frame and how long it took.
    pub fn perf(&self) -> Perf {
        let stats = self.runner.stats();
        Perf {
            frames: stats.frames,
            frame_ms: stats.frame_time.map(|d| d.as_secs_f64() * 1000.0),
            paint_ms: stats.paint_time.map(|d| d.as_secs_f64() * 1000.0),
        }
    }

    /// The host's logical animation clock, in seconds.
    pub fn clock_now(&self) -> f64 {
        self.runner.host().anim_clock()
    }

    /// Advances the logical animation clock by `seconds` and requests a frame.
    ///
    /// This is how a driven run reaches a point in an animation without waiting
    /// wall-clock time, or sleeping for a frame per 16 ms: the host's clock is
    /// deterministic. A poll-driven platform drains the requested frame here;
    /// a real window loop presents it on its next turn. Returns the clock right
    /// after the advance (the frame itself will add its nominal step).
    pub fn clock(&mut self, seconds: f64) -> f64 {
        self.runner.host_mut().tick_animations(seconds);
        self.runner.request_frame(self.platform);
        self.runner.pump(self.platform);
        self.runner.host().anim_clock()
    }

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
