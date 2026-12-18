//! Driving an app through the one vocabulary every host answers.
//!
//! These are not input tests — other suites cover that a button can be pressed.
//! They test that a script can *name* a control, act on it, and read the result
//! back without sleeping, because that is what makes a driven run reproducible
//! and therefore worth citing as evidence in a gate row.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use floom_animation::{AnimKind, CompositorProp, Easing, Tween};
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

#[test]
fn typing_reaches_a_field_the_os_owns() {
    use floom_native::{FakeNativeProvider, NativeViewKind};

    let share: Arc<std::sync::Mutex<Option<Arc<std::sync::Mutex<String>>>>> =
        Arc::new(std::sync::Mutex::new(None));
    let mut host = WidgetHost::new();
    host.register_native_provider(
        Box::new(FakeNativeProvider::new()),
        &[NativeViewKind::TextInput],
    )
    .expect("a fake provider registers");
    host.mount_root(
        LayoutStyle {
            width: Some(Length::Px(300.0)),
            height: Some(Length::Px(100.0)),
            ..LayoutStyle::default()
        },
        TextInput::new({
            let buffer = Arc::new(std::sync::Mutex::new(String::from("😀汉 emoji")));
            share.lock().unwrap().replace(Arc::clone(&buffer));
            buffer
        })
        .placeholder("type here"),
    );
    let mut runner = AppRunner::new(host, SoftwarePresenter::new());
    let mut platform = HostPlatform::new();
    let window = platform.create_window(WindowConfig {
        title: "drive".into(),
        size: Size::new(300.0, 100.0),
        resizable: false,
    });
    for _ in 0..3 {
        runner.pump(&mut platform);
    }

    let mut driver = Driver::new(&mut runner, &mut platform, window);
    let field = driver
        .tree()
        .into_iter()
        .find(|node| node.role == "text_field")
        .expect("the field is in the tree");
    assert!(
        driver.tap(field.rect.center()),
        "the field opens on a press"
    );
    assert!(
        driver.state().native_text,
        "a press leaves the OS control owning the text"
    );
    assert!(driver.type_text("hi"));
    assert!(
        driver.needs_frame(),
        "a driven write has no window event behind it: the host has to be told \
         a frame is due, or the app keeps showing the text before the write"
    );
    let field = driver
        .tree()
        .into_iter()
        .find(|node| node.role == "text_field")
        .expect("the field is in the tree");
    let buffer = share.lock().unwrap().clone().expect("the field's buffer");
    assert_eq!(
        *buffer.lock().unwrap(),
        "hi😀汉 emoji",
        "the text lands at the caret the field reported; a fresh field starts at the front"
    );
    // Known lag, recorded rather than hidden: the buffer is written at once,
    // while the semantics label the tree quotes only follows when the widget
    // next rebuilds its own node. A ledger that quotes a typed value must
    // therefore read the app's state, not this row's label.
    assert_eq!(
        field.label, "😀汉 emoji",
        "the label a press was answered from does not repaint by itself"
    );
}

#[test]
fn a_press_from_a_client_runs_the_click_it_queues() {
    // A screen reader does not click: it asks for `Activate` on a semantic
    // element, the backend queues it, and the runner turns it into whatever
    // activation means for that widget. Driving `press` exercises that door
    // instead of proving the pointer path a second time.
    let presses = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&presses);
    let (mut runner, mut platform) = app(
        Size::new(300.0, 100.0),
        Stack::new(Axis::Vertical).child(Child::new(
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
        )),
    );

    let mut driver = Driver::new(&mut runner, &mut platform, WindowId::default());
    assert!(
        !driver.press("nothing is called this"),
        "an unknown name queues nothing"
    );
    assert!(driver.press("Increment"), "the client's press is accepted");
    assert_eq!(
        presses.load(Ordering::Relaxed),
        1,
        "the queued action ran the same activation a click runs"
    );
}

#[test]
fn a_backend_without_a_clipboard_says_so_instead_of_inventing_one() {
    // `HostPlatform` deliberately does not claim CLIPBOARD: a clipboard only
    // this process can read is not a clipboard. The driver must report that as
    // "no clipboard", not as "an empty clipboard", because a ledger quoting a
    // paste needs to tell the two apart.
    let (mut runner, mut platform) = app(
        Size::new(300.0, 100.0),
        Stack::new(Axis::Vertical).child(Child::new(
            ChildKey::index(0),
            LayoutRequest::new(),
            || Box::new(Text::new("a label")),
        )),
    );
    let mut driver = Driver::new(&mut runner, &mut platform, WindowId::default());
    assert_eq!(driver.clipboard_get(), None);
    assert!(!driver.clipboard_set("ignored"));
}

#[test]
fn a_screenshot_is_the_pixels_the_presenter_kept() {
    let (mut runner, mut platform) = app(
        Size::new(300.0, 100.0),
        Stack::new(Axis::Vertical).child(Child::new(
            ChildKey::index(0),
            LayoutRequest::new(),
            || Box::new(Button::new("Increment")),
        )),
    );
    let mut driver = Driver::new(&mut runner, &mut platform, WindowId::default());
    let path = std::env::temp_dir().join("floom-drive-screenshot.bmp");
    let path = path.to_str().expect("a temp path is UTF-8");

    let Some((width, height)) = driver.screenshot(path) else {
        panic!("the software presenter keeps its frame");
    };
    assert_eq!((width, height), (300, 100));
    let bytes = std::fs::read(path).expect("the screenshot is on disk");
    assert_eq!(&bytes[..2], b"BM", "a BMP, so the bytes open in a viewer");
    assert_eq!(
        u32::from_le_bytes(bytes[18..22].try_into().unwrap()),
        300,
        "the header carries the same width the driver reported"
    );
    assert!(
        bytes[54..].chunks(3).any(|pixel| pixel != [255, 255, 255]),
        "a frame with a button on it is not a blank page"
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn clock_advances_animations_without_waiting_for_frames() {
    let mut host = WidgetHost::new();
    host.set_size(Size::new(200.0, 80.0));
    let label = host.mount_root(LayoutStyle::default(), Text::new("hello"));
    let mut runner = AppRunner::new(host, SoftwarePresenter::new());
    let mut platform = HostPlatform::new();
    let window = platform.create_window(WindowConfig {
        title: "clock".into(),
        size: Size::new(200.0, 80.0),
        resizable: false,
    });
    for _ in 0..3 {
        runner.pump(&mut platform);
    }
    runner.host_mut().animate(
        label,
        AnimKind::Tween(
            Tween::new(1.0, 0.0, 1.0)
                .with_easing(Easing::Linear)
                .with_compositor(CompositorProp::Opacity(0.0)),
        ),
    );
    let start = runner.host().anim_clock();
    let mid = {
        let mut driver = Driver::new(&mut runner, &mut platform, window);
        driver.clock(0.25)
    };
    assert!(
        mid >= start + 0.25,
        "the clock advanced by at least the requested 0.25 s: start={start}, mid={mid}"
    );
    let mid_value = runner
        .host()
        .animation_value(label)
        .expect("the animation has a parked sample");
    assert!(
        (0.0..1.0).contains(&mid_value),
        "a quarter second into a one-second fade is neither start nor finish: {mid_value}"
    );
    assert_eq!(
        runner.host().animations_running(),
        1,
        "the animation is still running after 0.25 s"
    );

    let end = {
        let mut driver = Driver::new(&mut runner, &mut platform, window);
        driver.clock(2.0)
    };
    assert!(
        end >= mid + 2.0,
        "a second jump advances the same logical clock: mid={mid}, end={end}"
    );
    assert_eq!(
        runner.host().animations_running(),
        0,
        "a 1 s fade is over after another 2 s"
    );
    let final_value = runner
        .host()
        .animation_value(label)
        .expect("the finished sample stays parked");
    assert!(
        (final_value - 0.0).abs() < 1e-6,
        "the fade parked at its target: {final_value}"
    );
}

#[test]
fn perf_reports_the_frames_the_runner_presented() {
    let (mut runner, mut platform) = app(Size::new(200.0, 80.0), Text::new("hello"));
    let mut driver = Driver::new(&mut runner, &mut platform, WindowId::default());
    let before = driver.perf();
    assert!(before.frames > 0, "the booted app presented a frame");
    driver.clock(0.1);
    let after = driver.perf();
    assert!(
        after.frames > before.frames,
        "advancing the clock requests and presents a frame: before={before:?}, after={after:?}"
    );
    assert!(
        after.frame_ms.is_some(),
        "a presented frame has a frame time"
    );
    assert!(
        after.paint_ms.is_some(),
        "a presented frame has a host time"
    );
}
