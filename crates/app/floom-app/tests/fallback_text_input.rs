// SPDX-License-Identifier: MIT
//! The framework-painted text field, host side.
//!
//! Platforms with a native provider hand editing to an OS control; everywhere
//! else [`floom_widgets::TextInput`] paints itself. That fallback used to paint
//! a long value straight past its own box, because the widget could not ask for
//! a clip. It now declares `ClipShape::Box`, and the host is what turns that
//! declaration into the `ClipPush`/`ClipPop` bracket around the field's own
//! scene nodes — which is exactly the seam this test pins down. The widget test
//! in `floom-widgets` checks the declaration; this one checks that the host
//! brackets the *paint*, not just the subtree.

use floom_layout::{AbsoluteInset, LayoutStyle, Length, Position};
use floom_types::Size;
use floom_widgets::TextInput;
use floom_widgets::primitives::Container;

use floom_testkit::TestApp;

/// A 260x40 box at (20, 20), taken out of the parent's flow so the field is
/// smaller than the window — which is what makes "the clip is the field, not the
/// window" a meaningful assertion.
fn at_field() -> LayoutStyle {
    LayoutStyle {
        position: Position::Absolute,
        inset: AbsoluteInset {
            left: Some(20.0),
            top: Some(20.0),
            right: None,
            bottom: None,
        },
        width: Some(Length::Px(260.0)),
        height: Some(Length::Px(40.0)),
        ..LayoutStyle::default()
    }
}

/// The scene's node kinds, in draw order.
fn kinds(app: &TestApp) -> Vec<&'static str> {
    app.host()
        .scene()
        .iter()
        .map(|(_, node)| match node {
            floom_scene::SceneNode::Rect { .. } => "Rect",
            floom_scene::SceneNode::Path { .. } => "Path",
            floom_scene::SceneNode::Image { .. } => "Image",
            floom_scene::SceneNode::Text { .. } => "Text",
            floom_scene::SceneNode::ClipPush { .. } => "ClipPush",
            floom_scene::SceneNode::ClipPop => "ClipPop",
            floom_scene::SceneNode::GroupPush { .. } => "GroupPush",
            floom_scene::SceneNode::GroupPop => "GroupPop",
            floom_scene::SceneNode::FilterPush { .. } => "FilterPush",
            floom_scene::SceneNode::FilterPop => "FilterPop",
            floom_scene::SceneNode::BackdropFilter { .. } => "BackdropFilter",
            floom_scene::SceneNode::Shader { .. } => "Shader",
        })
        .collect()
}

/// A window holding one field over a long value, settled.
fn app_with_field(text: &str) -> TestApp {
    let mut app = TestApp::new(Size::new(400.0, 300.0), Container::new());
    let root = app.root();
    app.host_mut()
        .mount(root, at_field(), TextInput::with_text(text));
    app.settle();
    app
}

/// The bracket has to be around the field's own ink: the field paints its text
/// and its caret itself, so a clip that only wrapped children would leave the
/// overflow exactly where it was.
#[test]
fn the_fallback_field_brackets_its_own_paint_with_a_clip() {
    let app = app_with_field(&"x".repeat(200));
    let kinds = kinds(&app);
    let push = kinds
        .iter()
        .position(|kind| *kind == "ClipPush")
        .unwrap_or_else(|| panic!("the field declared no clip: {kinds:?}"));
    let text = kinds
        .iter()
        .position(|kind| *kind == "Text")
        .unwrap_or_else(|| panic!("the field painted no text: {kinds:?}"));
    let pop = kinds
        .iter()
        .position(|kind| *kind == "ClipPop")
        .unwrap_or_else(|| panic!("the clip was never closed: {kinds:?}"));
    assert!(
        push < text && text < pop,
        "the text is outside its own clip: {kinds:?}"
    );
}

/// The clip is the field's box, not the window's: a clip that admitted the whole
/// window would pass the ordering assertion above and still let the text out.
#[test]
fn the_clip_is_the_fields_own_box() {
    let app = app_with_field(&"x".repeat(200));
    let region = app
        .host()
        .scene()
        .iter()
        .find_map(|(_, node)| match node {
            floom_scene::SceneNode::ClipPush { region } => Some(region.clone()),
            _ => None,
        })
        .expect("the field declared no clip");
    let bounds = region.bounds();
    assert!(
        (bounds.width() - 260.0).abs() < 1.0 && (bounds.height() - 40.0).abs() < 1.0,
        "the clip is not the field's own box: {bounds:?}"
    );
}

/// A label longer than its box keeps its ink inside the box.
///
/// Seen on macOS: a demo label holding a long URL list painted straight past
/// the window's right edge and onto the desktop, because a `Text` measures its
/// natural width and a box narrower than that ran the glyphs out through the
/// gap. The bracket is the fix — without it the run is drawn at its measured
/// width wherever it lands.
#[test]
fn a_label_longer_than_its_box_is_bracketed_by_a_clip() {
    let mut app = TestApp::new(Size::new(400.0, 300.0), Container::new());
    let root = app.root();
    let long = "https://github.com/sld272/Ximalaya-Downloader,".repeat(6);
    app.host_mut().mount(
        root,
        at_field(),
        floom_widgets::primitives::Text::new(long.clone()),
    );
    app.settle();

    let kinds = kinds(&app);
    let push = kinds.iter().position(|kind| *kind == "ClipPush");
    let text = kinds.iter().position(|kind| *kind == "Text");
    let pop = kinds.iter().position(|kind| *kind == "ClipPop");
    assert!(
        matches!((push, text, pop), (Some(push), Some(text), Some(pop)) if push < text && text < pop),
        "a label has to bracket its own run, got {kinds:?}"
    );
}
