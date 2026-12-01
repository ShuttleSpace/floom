//! Driving an app through the one vocabulary every host answers.
//!
//! These are not input tests — other suites cover that a button can be pressed.
//! They test that a script can *name* a control, act on it, and read the result
//! back without sleeping, because that is what makes a driven run reproducible
//! and therefore worth citing as evidence in a gate row.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use floom_app::{AppRunner, WidgetHost, drive::Driver};
use floom_core::Length;
use floom_core::{Axis, Child, ChildKey, LayoutRequest};
use floom_layout::LayoutStyle;
use floom_platform::{HostPlatform, KeyCode, Platform, WindowConfig};
use floom_renderer_software::SoftwarePresenter;
use floom_types::{Point, Size, WindowId};
use floom_widgets::{Button, Stack, Text, TextInput};

/// A window of `size` whose root is `root`, boots one frame.
fn app(
    size: Size,
    root: impl floom_core::WidgetAny + 'static,
) -> (AppRunner<SoftwarePresenter>, HostPlatform) {
    let mut host = WidgetHost::new();
    host.mount_root(
        LayoutStyle {
            width: Some(Length::Px(size.width as f32)),
            height: Some(Length::Px(size.height as f32)),
            ..LayoutStyle::default()
        },
        root,
    );
    let mut runner = AppRunner::new(host, SoftwarePresenter::new());
    let mut platform = HostPlatform::new();
    let _window = platform.create_window(WindowConfig {
        title: "drive".into(),
        size,
        resizable: false,
    });
    // The semantics tree is built by a frame, so a driven app starts booted:
    // a script that has to ask for the first frame before it can name anything
    // is one more way for two hosts to disagree.
    for _ in 0..3 {
        runner.pump(&mut platform);
    }
    (runner, platform)
}

#[test]
fn a_script_names_the_control_it_presses_and_sees_the_result() {
    let presses = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&presses);
    let (mut runner, mut platform) = app(
        Size::new(300.0, 100.0),
        Stack::new(Axis::Vertical)
            .child(Child::new(
                ChildKey::index(0),
                LayoutRequest::new(),
                move || {
                    Box::new(Button::new("Increment").on_click({
                        let counter = Arc::clone(&counter);
                        move || {
                            counter.fetch_add(1, Ordering::Relaxed);
                        }
                    }))
                },
            ))
            .child(Child::new(ChildKey::index(1), LayoutRequest::new(), || {
                Box::new(Text::new("a label"))
            })),
    );

    let mut driver = Driver::new(&mut runner, &mut platform, WindowId::default());
    let tree = driver.tree();
    let labels: Vec<&str> = tree.iter().map(|node| node.label.as_str()).collect();
    assert_eq!(
        labels,
        ["", "Increment", "a label"],
        "the stack is a group, then its children in reading order: {tree:?}"
    );
    let increment = driver
        .find("Increment")
        .expect("the script names a control instead of guessing coordinates");
    assert_eq!(increment.role, "button");
    assert!(increment.actions.contains(&"activate"));

    assert!(driver.tap_label("Increment"));
    assert_eq!(presses.load(Ordering::Relaxed), 1);
    assert_eq!(
        driver.find("a label").expect("still there").role,
        "static_text"
    );
}

#[test]
fn a_script_types_into_the_field_it_names() {
    let buffer = Arc::new(std::sync::Mutex::new(String::new()));
    let (mut runner, mut platform) = app(
        Size::new(300.0, 60.0),
        TextInput::new(Arc::clone(&buffer)).placeholder("type here"),
    );

    let mut driver = Driver::new(&mut runner, &mut platform, WindowId::default());
    let field = driver
        .find("type here")
        .expect("an empty field is named by its placeholder");
    assert_eq!(field.role, "text_field");
    assert!(
        field.actions.contains(&"activate"),
        "a field a client can name is one it must be able to open"
    );

    assert!(driver.tap(Point::new(field.rect.x0 + 4.0, field.rect.center().y)));
    assert!(driver.type_text("abc"));
    driver.settle(8);
    assert_eq!(*buffer.lock().expect("poisoned"), "abc");
}

#[test]
fn a_key_turns_the_ring_on_and_focus_lands_on_a_control() {
    let (mut runner, mut platform) = app(
        Size::new(300.0, 100.0),
        Stack::new(Axis::Vertical)
            .child(Child::new(ChildKey::index(0), LayoutRequest::new(), || {
                Box::new(Button::new("Alpha"))
            }))
            .child(Child::new(ChildKey::index(1), LayoutRequest::new(), || {
                Box::new(Button::new("Beta"))
            })),
    );

    let mut driver = Driver::new(&mut runner, &mut platform, WindowId::default());
    let before = driver.state();
    assert!(!before.keyboard_navigation, "nothing has been typed yet");

    assert!(driver.key(KeyCode::TAB));
    driver.settle(8);
    let after = driver.state();
    assert!(after.keyboard_navigation, "a key is what turns the ring on");
    assert!(after.focused.is_some(), "Tab lands on the first control");
    assert_eq!(after.nodes, 3, "two buttons and the stack's group");
}
