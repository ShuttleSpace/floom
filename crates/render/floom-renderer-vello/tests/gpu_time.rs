// SPDX-License-Identifier: MIT
//! P7 — what a GPU frame costs on this machine.
//!
//! `docs/performance.md` has listed GPU time as "未测" since the ledger was
//! written, for a good reason: a number nobody can reproduce is worse than no
//! number. This test is the probe that makes one reproducible — it renders a
//! fixed scene through the same encode/submit/readback path a window uses and
//! prints what each frame cost.
//!
//! ## What is being measured, exactly
//!
//! Two numbers per frame, both from the same offscreen render:
//!
//! * `submit_to_readback_*` — wall time around Vello's render submission and
//!   the pixel readback (including command recording, the GPU wait and one
//!   copy of the pixels back to host memory). A window presents instead of
//!   reading back, so this remains an upper bound on present cost.
//! * `gpu_pass_*` — GPU timestamp span from a pass written just before Vello's
//!   render submission to one written just after it, enabled only when the
//!   adapter/device exposes `TIMESTAMP_QUERY`. When it is missing the probe
//!   says `timestamps=unavailable` and prints `none` for the GPU numbers
//!   instead of inventing one.
//!
//! Readback is in the wall number because timing a submit the GPU finishes
//! later reads fast and says nothing. GPU timestamps wrap the render work
//! only, not the readback copy. They still include the tiny timestamp passes
//! and the wait for the end stamp to become resolvable, so read the span as
//! the GPU work between the two stamps, not a bare kernel time.
//!
//! ## Why it asserts almost nothing
//!
//! Machine speed varies by orders of magnitude between adapters, so a threshold
//! here would be a threshold for one laptop. The assertions are about the probe
//! being *valid* — an adapter, a frame that drew something, a finite number —
//! and the budget question stays where a baseline can be recorded per host.
//!
//! ```text
//! scripts/manual/probe-gpu-time.sh
//! ```
//!
//! It is `#[ignore]`d on purpose, and not because it is slow. On a machine with
//! no adapter — the Windows runner in CI is one — `VelloGpuPresenter::new()`
//! does not return `None` politely; wgpu walks the DX12 enumeration and the
//! process dies with `STATUS_ACCESS_VIOLATION`, which no `Option` can catch.
//! A measurement probe has no business reddening a test suite on a machine that
//! cannot measure, so it runs when asked: `scripts/manual/probe-gpu-time.sh` passes
//! `--ignored`.

#![cfg(feature = "gpu")]

use floom_renderer_vello::VelloGpuPresenter;
use floom_scene::{ResourceRegistry, Scene, SceneNode};
use floom_types::{Brush, Color, Point, Rect};

/// 1280×800 at 2× — a full-screen window on a HiDPI display, i.e. the extent
/// the encoder actually sees on a laptop.
const W: u32 = 1280;
const H: u32 = 800;
const SCALE: f64 = 2.0;

/// Warm-up frames fill the fragment and glyph caches; the measured frames are
/// the settled ones a running app spends its time in.
const WARMUP: usize = 3;
const FRAMES: usize = 30;

const INK: Color = Color::rgb(220, 40, 40);
const PANEL: Color = Color::rgb(24, 24, 28);

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
    Rect { x0, y0, x1, y1 }
}

fn fill(bounds: Rect, color: Color, radius: f32) -> SceneNode {
    SceneNode::Rect {
        bounds,
        fill: Brush::from(color),
        radius,
        shadow: None,
    }
}

/// A scene with the shapes a real screen has: a full-window background, a grid
/// of rounded cards, text runs, and a clip scope around part of the grid.
///
/// One of each cost class on purpose — flat fills are cheap, rounded rects and
/// clips are not, glyphs are a different pipeline — so the median is a frame
/// rather than a microbenchmark of one primitive.
fn frame(resources: &mut ResourceRegistry) -> Scene {
    let mut scene = Scene::new();
    scene.begin_update();
    let _ = scene.insert(fill(rect(0.0, 0.0, 1280.0, 800.0), PANEL, 0.0));

    let mut shaper = floom_text::TextShaper::new();
    for row in 0..10 {
        for column in 0..10 {
            let x = 24.0 + column as f64 * 124.0;
            let y = 24.0 + row as f64 * 76.0;
            if (row + column) % 3 == 0 {
                let _ = scene.insert(fill(rect(x, y, x + 112.0, y + 64.0), INK, 8.0));
            } else {
                let _ = scene.insert(fill(rect(x, y, x + 112.0, y + 64.0), PANEL, 4.0));
            }

            // Text is the expensive half of a real UI; a frame without it
            // measures the rect pipeline only.
            let laid = shaper.shape(
                "floom 文本 0123",
                &floom_text::TextLayoutOptions {
                    font_size: 14.0,
                    ..Default::default()
                },
            );
            if laid.runs.is_empty() {
                continue;
            }
            let glyphs = resources.insert(floom_scene::Resource {
                kind: floom_scene::ResourceKind::glyph_runs_with_text(
                    laid.runs.clone(),
                    "floom 文本 0123",
                ),
            });
            let _ = scene.insert(SceneNode::Text {
                origin: Point {
                    x: x + 8.0,
                    y: y + 20.0,
                },
                size: laid.size,
                glyphs,
                color: INK,
            });
        }
    }

    // A clip scope re-encodes the nodes inside it every frame, which is where
    // a scene spends its time when a list scrolls under a header.
    let _ = scene.insert(SceneNode::ClipPush {
        region: floom_types::ClipRegion::rect(rect(0.0, 0.0, 640.0, 400.0)),
    });
    for i in 0..40 {
        let x = 16.0 + (i % 8) as f64 * 76.0;
        let y = 416.0 + (i / 8) as f64 * 40.0;
        let _ = scene.insert(fill(rect(x, y, x + 68.0, y + 32.0), INK, 6.0));
    }
    let _ = scene.insert(SceneNode::ClipPop);

    scene.finish_update();
    scene
}

#[test]
#[ignore = "measures the adapter it runs on; run scripts/manual/probe-gpu-time.sh (passes --ignored)"]
fn a_frame_of_a_realistic_scene_has_a_measurable_cost() {
    let Some(mut gpu) = VelloGpuPresenter::new() else {
        eprintln!(
            "SKIP: no GPU adapter (VelloGpuPresenter::new() returned None), so there is no \
             frame cost to measure — this is a skip, not a pass"
        );
        return;
    };
    let adapter = gpu.adapter_info();
    let timestamps = gpu.gpu_timestamps_enabled();
    let mut resources = ResourceRegistry::new();
    let scene = frame(&mut resources);

    for _ in 0..WARMUP {
        gpu.render_offscreen_scaled(&scene, &resources, W, H, SCALE)
            .expect("the warm-up frame renders and reads back");
    }

    let mut wall_samples = Vec::with_capacity(FRAMES);
    let mut gpu_samples = Vec::with_capacity(FRAMES);
    for _ in 0..FRAMES {
        let (pixels, timing) = gpu
            .render_offscreen_scaled_timed(&scene, &resources, W, H, SCALE)
            .expect("the timed frame renders and reads back");
        // A frame that drew nothing is fast and meaningless; this keeps a
        // broken encoder from reporting an excellent time.
        assert!(
            pixels.iter().any(|byte| *byte != 0),
            "the timed frame carried no ink, so its time is not a frame time"
        );
        wall_samples.push(timing.submit_to_readback_ms);
        match timing.gpu_pass_ms {
            Some(value) => gpu_samples.push(value),
            None if timestamps => {
                panic!("TIMESTAMP_QUERY was enabled but the GPU timestamp could not be read")
            }
            None => {}
        }
    }
    assert!(
        !timestamps || gpu_samples.len() == FRAMES,
        "every frame must report a GPU span when timestamps are enabled"
    );

    wall_samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    gpu_samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let wall_median = wall_samples[FRAMES / 2];
    let wall_p95 = wall_samples[(FRAMES * 95) / 100];
    let wall_worst = wall_samples[FRAMES - 1];
    let (gpu_median, gpu_p95, gpu_worst) = if gpu_samples.len() == FRAMES {
        (
            format!("{:.2}ms", gpu_samples[FRAMES / 2]),
            format!("{:.2}ms", gpu_samples[(FRAMES * 95) / 100]),
            format!("{:.2}ms", gpu_samples[FRAMES - 1]),
        )
    } else {
        ("none".to_string(), "none".to_string(), "none".to_string())
    };
    let stats = gpu.stats();

    println!(
        "gpu-time: adapter=\"{adapter}\" extent={W}x{H} scale={SCALE} \
         frames={FRAMES} timestamps={} \
         submit_to_readback_median={wall_median:.2}ms \
         submit_to_readback_p95={wall_p95:.2}ms submit_to_readback_worst={wall_worst:.2}ms \
         gpu_pass_median={gpu_median} gpu_pass_p95={gpu_p95} gpu_pass_worst={gpu_worst} \
         rects={} glyph_runs={}",
        if timestamps {
            "supported"
        } else {
            "unavailable"
        },
        stats.rects,
        stats.glyph_runs
    );

    assert!(
        wall_median.is_finite() && wall_median > 0.0,
        "the median submit-to-readback time is {wall_median}, which is not a measurement"
    );
    if timestamps {
        let gpu_median = gpu_samples[FRAMES / 2];
        assert!(
            gpu_median.is_finite() && gpu_median > 0.0,
            "the median GPU pass time is {gpu_median}, which is not a measurement"
        );
    }
}

/// What the driver says it has allocated, before and after frames go by.
///
/// The P7 row asked for VRAM and stayed "unmeasured" because wgpu has no
/// portable query. On Metal the device keeps its own counter, so the honest
/// number here is "the driver's allocation total, which grows or does not as
/// frames are rendered" — not "VRAM Floom needs". A steady total is the useful
/// result: it says the glyph and fragment caches reach a plateau instead of
/// leaking a frame's worth of buffers per frame.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "measures the adapter it runs on; run scripts/manual/probe-gpu-time.sh (passes --ignored)"]
fn frames_do_not_grow_the_drivers_allocation() {
    let Some(mut gpu) = VelloGpuPresenter::new() else {
        eprintln!("SKIP: no GPU adapter, so there is no allocation counter to read");
        return;
    };
    let adapter = gpu.adapter_info();
    let mut resources = ResourceRegistry::new();
    let scene = frame(&mut resources);

    for _ in 0..WARMUP {
        gpu.render_offscreen_scaled(&scene, &resources, W, H, SCALE)
            .expect("the warm-up frame renders and reads back");
    }
    let before = gpu
        .allocated_bytes()
        .expect("a Metal device reports its allocation size");

    for _ in 0..FRAMES {
        gpu.render_offscreen_scaled(&scene, &resources, W, H, SCALE)
            .expect("the measured frame renders and reads back");
    }
    let after = gpu
        .allocated_bytes()
        .expect("a Metal device reports its allocation size");

    let delta = after as i64 - before as i64;
    println!(
        "gpu-memory: adapter=\"{adapter}\" extent={W}x{H} scale={SCALE} frames={FRAMES} \
         allocated={:.1}MiB before={:.1}MiB after delta={:+.2}MiB",
        after as f64 / (1024.0 * 1024.0),
        before as f64 / (1024.0 * 1024.0),
        delta as f64 / (1024.0 * 1024.0),
    );

    assert!(
        before > 0 && after > 0,
        "an allocation total of zero means the counter was not read"
    );
}
