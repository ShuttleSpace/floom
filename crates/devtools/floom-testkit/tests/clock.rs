// SPDX-License-Identifier: MIT
//! The manual clock: time moves only when the test moves it.
//!
//! Every number here is exact because the host's clock is a pure accumulator
//! (`anim_clock += NOMINAL_FRAME_SECS` per frame), not wall time. A test that
//! asserted "about" here would hide the very thing under test: that time in a
//! `TestApp` depends on the frames the test runs and nothing else.

use floom_core::OverlayKind;
use floom_testkit::TestApp;
use floom_testkit::clock::NOMINAL_FRAME_SECS;
use floom_types::{Point, Rect, Size};
use floom_widgets::{Button, Text};

fn app() -> TestApp {
    TestApp::new(Size::new(240.0, 320.0), Button::new("anchor"))
}

/// The clock is an `f64` accumulator, so a sum of steps is exact only to a few
/// ulps of the total; every assertion here still rules out a different step
/// size, which is orders of magnitude away from that.
#[track_caller]
fn assert_clock(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-12,
        "clock is {actual}, expected {expected}"
    );
}

#[test]
fn a_frame_advances_the_clock_by_exactly_one_nominal_step() {
    let mut app = app();
    let start = app.now();
    app.frame();
    assert_clock(app.now(), start + NOMINAL_FRAME_SECS);
}

#[test]
fn advance_frames_is_n_times_the_nominal_step() {
    let mut app = app();
    let start = app.now();
    let now = app.advance_frames(5);
    assert_clock(now, start + 5.0 * NOMINAL_FRAME_SECS);
    assert_clock(now, app.now());
}

#[test]
fn advance_adds_the_span_and_the_frame_that_shows_it() {
    let mut app = app();
    let start = app.now();
    let now = app.advance(0.25);
    assert_clock(now, start + 0.25 + NOMINAL_FRAME_SECS);
}

#[test]
fn advancing_backwards_is_clamped_to_zero() {
    let mut app = app();
    let start = app.now();
    assert_clock(app.advance(-1.0), start + NOMINAL_FRAME_SECS);
    assert!(
        app.now() > start,
        "a negative span still renders its frame, but the clock never rewinds"
    );
}

#[test]
fn an_overlay_entry_is_running_at_its_midpoint_and_over_by_its_end() {
    let mut app = app();
    app.host_mut().open_overlay(
        OverlayKind::Popup,
        false,
        Rect::from_origin_size(Point::new(8.0, 8.0), Size::new(120.0, 40.0)),
        Text::new("item"),
    );
    assert!(app.host().needs_frame(), "opening the overlay owes a frame");
    app.frame();
    assert!(
        app.host().overlay_animating(),
        "the frame after opening is a step into the entry, so it is running"
    );

    // The entry is 0.15 s (floom_widgets::overlay::ENTRY_SECS); this frame plus
    // 0.075 + its own step is still inside it.
    app.advance(0.075);
    assert!(
        app.host().overlay_animating(),
        "the entry is still running halfway through"
    );

    app.advance(0.5);
    assert!(
        !app.host().overlay_animating(),
        "the entry ended and does not keep asking for frames"
    );
    assert_eq!(app.overlay_count(), 1, "the overlay itself stays open");
}
