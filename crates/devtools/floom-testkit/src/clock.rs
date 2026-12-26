// SPDX-License-Identifier: MIT
//! Logical time, advanced by the test and never by the wall clock.
//!
//! The host keeps its own animation clock ([`WidgetHost::anim_clock`]) that
//! starts at zero and moves by [`NOMINAL_FRAME_SECS`] per frame, so a headless
//! test never sleeps and "halfway through the entry animation" is an exact
//! assertion instead of a lucky frame count. What the testkit adds is the
//! vocabulary for saying how much time passed:
//!
//!   * [`TestApp::advance`] for a time span (a debounce, an animation's
//!     midpoint),
//!   * [`TestApp::advance_frames`] for a count of 60 Hz frames.
//!
//! Both run a frame — a clock reading alone would leave the tree thinking
//! about the old time — and that frame adds its own nominal step, the same
//! arithmetic as [`Driver::clock`], which drives the same host through the
//! platform queue.
//!
//! [`WidgetHost::anim_clock`]: floom_app::WidgetHost::anim_clock
//! [`Driver::clock`]: floom_app::drive::Driver::clock

use crate::TestApp;

pub use floom_app::NOMINAL_FRAME_SECS;

impl TestApp {
    /// The host's logical animation clock, in seconds since the host was
    /// built.
    ///
    /// Boot runs frames, so this is not zero when [`TestApp::new`] returns;
    /// assert on deltas ([`advance`](Self::advance),
    /// [`advance_frames`](Self::advance_frames)) rather than on the reading.
    pub fn now(&self) -> f64 {
        self.host().anim_clock()
    }

    /// Advances the logical clock by `seconds` and runs the frame that shows
    /// the result; returns the clock afterwards.
    ///
    /// The frame adds its own nominal step, so the clock ends at
    /// `now + seconds + NOMINAL_FRAME_SECS`; a negative span clamps to zero
    /// (the clock never runs backwards).
    pub fn advance(&mut self, seconds: f64) -> f64 {
        self.host_mut().tick_animations(seconds);
        self.frame();
        self.now()
    }

    /// Advances `frames` whole 60 Hz frames, one frame at a time, returning
    /// the clock afterwards.
    ///
    /// The readable replacement for `for _ in 0..N { app.frame() }`: a test
    /// that means "two frames later" says so, and one that means "0.2 seconds
    /// later" says [`advance`](Self::advance).
    pub fn advance_frames(&mut self, frames: usize) -> f64 {
        let start = self.now();
        for _ in 0..frames {
            self.frame();
        }
        debug_assert!(
            self.now() >= start,
            "the logical clock ran backwards across {frames} frames"
        );
        self.now()
    }
}
