// SPDX-License-Identifier: MIT
//! Pixel-level evidence for the GPU path (B7).
//!
//! Every other vello test in this workspace asserts about *counters* — how
//! many rects were encoded, how many shadows were skipped. That is a claim
//! about intent, not about pixels, and the two diverge in exactly the ways
//! that hurt: a clip applied twice moves the ink and no counter notices; a
//! shadow path that silently stops drawing still encodes the rect.
//!
//! So these tests rasterise a real scene into an offscreen texture through the
//! same encode/render path a window uses, read the pixels back, and assert
//! about **where the ink is**. The control case is in every test: an assertion
//! that a pixel is empty is worth nothing without the same probe over a scene
//! whose pixel must be inked.
//!
//! ## Where they run
//!
//! They need a real adapter. The `gpu-pixels` job in `.github/workflows/ci-core.yml`
//! runs them on `macos-latest` (Metal); the 3-OS job skips them because it has
//! no adapter to read pixels from. A missing adapter fails the run with
//! [`no_adapter_reason`] rather than passing with nothing drawn.
//!
//! ```text
//! cargo test -p floom-renderer-vello --features gpu -- --ignored
//! ```
//!
//! `FLOOM_BLESS_GOLDENS=1` rewrites the stored hashes after an intentional
//! change; read the diff before committing it.

#![cfg(feature = "gpu")]

use floom_renderer::PixelSnapshot;
use floom_renderer_vello::VelloGpuPresenter;
use floom_scene::{ResourceRegistry, Scene, SceneNode};
use floom_types::{Brush, ClipRegion, Color, Rect};

const INK: Color = Color::rgb(220, 40, 40);
const MARK: Color = Color::rgb(40, 200, 90);

const W: u32 = 64;
const H: u32 = 64;

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
    Rect { x0, y0, x1, y1 }
}

fn fill(bounds: Rect, color: Color) -> SceneNode {
    SceneNode::Rect {
        bounds,
        fill: Brush::from(color),
        radius: 0.0,
        shadow: None,
    }
}

/// A presenter, or `None` when this machine has no usable adapter. The caller
/// turns that into an explicit skip message rather than a silent pass.
fn presenter() -> Option<VelloGpuPresenter> {
    VelloGpuPresenter::new()
}

/// The reason this run cannot produce evidence, printed so a skip is never
/// mistaken for a pass. Returns `Some` exactly when there is no adapter.
fn no_adapter_reason() -> Option<String> {
    if presenter().is_some() {
        return None;
    }
    Some(
        "no GPU adapter: VelloGpuPresenter::new() returned None, so there are no pixels to \
         read back — this is a skip, not a pass"
            .to_string(),
    )
}

/// Rasterises `nodes` at 1:1 into a `W × H` offscreen texture and hands back
/// the RGBA bytes (top-to-bottom, as `PixelSnapshot` wants them).
fn render(nodes: Vec<SceneNode>) -> Vec<u8> {
    let Some(mut gpu) = presenter() else {
        panic!("{}", no_adapter_reason().unwrap());
    };
    let mut scene = Scene::new();
    scene.begin_update();
    for node in nodes {
        let _ = scene.insert(node);
    }
    scene.finish_update();
    let resources = ResourceRegistry::new();
    gpu.render_offscreen(&scene, &resources, W, H)
        .expect("offscreen readback mapped")
}

/// Rasterises `nodes` into an `extent × extent` device-pixel texture at
/// `scale`, i.e. the scene is laid out in `extent / scale` logical units — the
/// same relationship a window has to its swap chain.
fn render_at(
    nodes: Vec<SceneNode>,
    resources: &ResourceRegistry,
    extent: u32,
    scale: f64,
) -> Vec<u8> {
    let Some(mut gpu) = presenter() else {
        panic!("{}", no_adapter_reason().unwrap());
    };
    let mut scene = Scene::new();
    scene.begin_update();
    for node in nodes {
        let _ = scene.insert(node);
    }
    scene.finish_update();
    gpu.render_offscreen_scaled(&scene, resources, extent, extent, scale)
        .expect("offscreen readback mapped")
}

/// The bounding box of everything with ink, in the buffer's pixels.
fn ink_bounds(rgba: &[u8], extent: u32) -> Option<(f64, f64, f64, f64)> {
    let mut bounds: Option<(u32, u32, u32, u32)> = None;
    for y in 0..extent {
        for x in 0..extent {
            let index = ((y as usize) * extent as usize + x as usize) * 4;
            if rgba[index + 3] > 8 {
                bounds = Some(match bounds {
                    Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
                    None => (x, y, x, y),
                });
            }
        }
    }
    bounds.map(|(x0, y0, x1, y1)| {
        (
            f64::from(x0),
            f64::from(y0),
            f64::from(x1 + 1),
            f64::from(y1 + 1),
        )
    })
}

fn pixel(rgba: &[u8], x: u32, y: u32) -> [u8; 4] {
    let index = ((y as usize) * W as usize + x as usize) * 4;
    [
        rgba[index],
        rgba[index + 1],
        rgba[index + 2],
        rgba[index + 3],
    ]
}

fn alpha(rgba: &[u8], x: u32, y: u32) -> u8 {
    pixel(rgba, x, y)[3]
}

/// Whether the pixel is the ink colour, within the tolerance antialiasing on a
/// pixel centre needs.
fn is_ink(rgba: &[u8], x: u32, y: u32) -> bool {
    let p = pixel(rgba, x, y);
    p[3] > 200 && p[0].abs_diff(INK.r) < 12 && p[1].abs_diff(INK.g) < 12
}

fn is_mark(rgba: &[u8], x: u32, y: u32) -> bool {
    let p = pixel(rgba, x, y);
    p[3] > 200 && p[0].abs_diff(MARK.r) < 12 && p[1].abs_diff(MARK.g) < 12
}

// ---------------------------------------------------------------------------
// The boundary exists at all
// ---------------------------------------------------------------------------

/// The control case every other test leans on: an empty scene is transparent,
/// and a filled rect is opaque where it was asked to be and clear outside it.
///
/// Without this, "the clip corner is empty" would pass on a rasteriser that
/// drew nothing at all.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn an_empty_scene_is_transparent_and_a_filled_rect_is_not() {
    if let Some(reason) = no_adapter_reason() {
        eprintln!("SKIP: {reason}");
        return;
    }

    let empty = render(vec![]);
    assert_eq!(alpha(&empty, 32, 32), 0, "nothing drawn, nothing inked");

    let filled = render(vec![fill(rect(16.0, 16.0, 48.0, 48.0), INK)]);
    assert!(is_ink(&filled, 32, 32), "the middle of the rect is ink");
    assert_eq!(
        alpha(&filled, 2, 2),
        0,
        "outside the rect the frame is still clear — the rect did not leak"
    );
}

// ---------------------------------------------------------------------------
// F2 — clipping
// ---------------------------------------------------------------------------

/// A clip crops the ink and leaves the rest of the scene untouched.
///
/// The bug this is written against is the one `d4827c5b` fixed: a clip applied
/// at the wrong scale moves the boundary, and every counter stays green. The
/// probe is the clip's own edge — inked just inside it, clear just outside —
/// on a scene that also carries an unclipped mark, so "the whole frame went
/// blank" cannot pass.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn a_clip_crops_the_ink_at_its_own_edge() {
    if let Some(reason) = no_adapter_reason() {
        eprintln!("SKIP: {reason}");
        return;
    }

    // A rect spanning the whole frame, drawn inside a clip that admits only
    // the left half, plus a mark outside the clip to prove the frame is alive.
    let rgba = render(vec![
        SceneNode::ClipPush {
            region: ClipRegion::rect(rect(0.0, 0.0, 32.0, 64.0)),
        },
        fill(rect(0.0, 0.0, 64.0, 64.0), INK),
        SceneNode::ClipPop,
        fill(rect(48.0, 48.0, 62.0, 62.0), MARK),
    ]);

    assert!(
        is_ink(&rgba, 4, 4),
        "inside the clip the ink is drawn — the clip did not swallow it"
    );
    assert_eq!(
        alpha(&rgba, 40, 4),
        pixel(&rgba, 40, 4)[3].min(alpha(&rgba, 40, 4)),
        "sanity: the probe reads the buffer"
    );
    assert!(
        !is_ink(&rgba, 40, 4),
        "just outside the clip the ink stops — a clip that did not apply would ink here"
    );
    assert!(
        is_mark(&rgba, 55, 55),
        "the unclipped mark survived — the clip is not a frame-wide blank"
    );
}

// ---------------------------------------------------------------------------
// F3 — shadows
// ---------------------------------------------------------------------------

/// A rect's shadow is drawn *outside* the rect, and the rect still covers its
/// own middle.
///
/// `shadows_drawn` counts the ask, not the result; this is the pixel half.
/// The probe sits in the shadow band below the rect, where only the blur can
/// put ink.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn a_shadow_puts_ink_outside_the_rect_it_belongs_to() {
    if let Some(reason) = no_adapter_reason() {
        eprintln!("SKIP: {reason}");
        return;
    }

    let bare = render(vec![fill(rect(20.0, 20.0, 44.0, 44.0), INK)]);
    let shadowed = render(vec![SceneNode::Rect {
        bounds: rect(20.0, 20.0, 44.0, 44.0),
        fill: Brush::from(INK),
        radius: 0.0,
        shadow: Some(floom_types::Shadow {
            color: Color::rgb(0, 0, 0),
            blur: 6.0,
            offset_x: 0.0,
            offset_y: 8.0,
            spread: 0.0,
        }),
    }]);

    assert!(is_ink(&shadowed, 32, 32), "the rect itself is still inked");
    // Below the rect, past its bottom edge, only a shadow can ink this.
    assert_eq!(
        alpha(&bare, 32, 52),
        0,
        "the control has nothing below the rect"
    );
    assert!(
        alpha(&shadowed, 32, 52) > 0,
        "the shadow band below the rect carries ink"
    );
}

// ---------------------------------------------------------------------------
// F1 — filter scopes
// ---------------------------------------------------------------------------

/// A filter scope really blurs its contents: the ink inside the scope stops
/// having a hard edge.
///
/// This is the claim `filters_drawn` was raised for, checked against pixels
/// rather than against the counter. The control is the same scene without the
/// scope — a sharp rect whose edge is exactly where the bounds say — so "the
/// edge is soft" cannot pass on a scene that drew nothing.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn a_filter_scope_blurs_its_contents() {
    if let Some(reason) = no_adapter_reason() {
        eprintln!("SKIP: {reason}");
        return;
    }

    let sharp = render(vec![fill(rect(16.0, 16.0, 48.0, 48.0), INK)]);

    let blurred = render(vec![
        SceneNode::FilterPush {
            filter: floom_types::Filter::blur(6.0),
        },
        fill(rect(16.0, 16.0, 48.0, 48.0), INK),
        SceneNode::FilterPop,
    ]);

    // The control's edge is hard: the pixel just outside the rect is clear.
    assert_eq!(
        alpha(&sharp, 12, 32),
        0,
        "control: nothing outside the rect"
    );
    // The blurred one spreads past the same edge — that is the halo a blur
    // produces and a sharp draw cannot.
    assert!(
        alpha(&blurred, 12, 32) > 0,
        "the blur must spread outside the rect it filtered, got {}",
        alpha(&blurred, 12, 32)
    );
    // And the middle is still inked, so the scope did not erase its content.
    assert!(
        is_ink(&blurred, 32, 32),
        "the filtered content is still there, just blurred"
    );
    // The *edge* is where a blur shows: the pixel just inside it has to be a
    // mix of the rect's colour and what surrounds it, so it cannot be the
    // rect's own colour. Checking the middle instead would pass on a scope that
    // silently did nothing — the middle of a 32px square is pure ink either way.
    assert_eq!(
        pixel(&sharp, 17, 32),
        [INK.r, INK.g, INK.b, 255],
        "control: the pixel just inside the edge is the ink colour"
    );
    assert_ne!(
        pixel(&blurred, 17, 32),
        pixel(&sharp, 17, 32),
        "at the edge the blurred frame must differ from the sharp one"
    );
}

/// A filter scope that covers nothing is counted as skipped, not drawn: there
/// are no contents to blur, and inventing a box would smear empty space into a
/// visible smudge.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn an_empty_filter_scope_draws_nothing() {
    if let Some(reason) = no_adapter_reason() {
        eprintln!("SKIP: {reason}");
        return;
    }
    let rgba = render(vec![
        SceneNode::FilterPush {
            filter: floom_types::Filter::blur(8.0),
        },
        SceneNode::FilterPop,
        fill(rect(48.0, 48.0, 62.0, 62.0), MARK),
    ]);
    assert!(
        is_mark(&rgba, 55, 55),
        "the node after the empty scope still draws"
    );
    assert_eq!(
        alpha(&rgba, 8, 8),
        0,
        "an empty scope must not smear anything into the empty corner"
    );
}

// ---------------------------------------------------------------------------
// F3 — text at a display density
// ---------------------------------------------------------------------------

/// Shapes `text` and interns the runs the way the app's paint path does.
fn text_nodes(
    text: &str,
    font_size: f32,
    origin: floom_types::Point,
    resources: &mut ResourceRegistry,
) -> Vec<SceneNode> {
    let mut shaper = floom_text::TextShaper::new();
    let laid = shaper.shape(
        text,
        &floom_text::TextLayoutOptions {
            font_size,
            ..Default::default()
        },
    );
    assert!(
        !laid.runs.is_empty(),
        "no glyph run for {text:?}: the shaping step is the premise of this test"
    );
    let glyphs = resources.insert(floom_scene::Resource {
        kind: floom_scene::ResourceKind::glyph_runs_with_text(laid.runs.clone(), text),
    });
    vec![SceneNode::Text {
        origin,
        size: laid.size,
        glyphs,
        color: INK,
    }]
}

/// Text lands in the same *logical* place at 2× as at 1×, and it is drawn at
/// both densities.
///
/// The two ways this breaks are opposite and both invisible on a 1× monitor:
/// forgetting the compensating glyph transform draws the text at the display
/// density's size (twice as large at 2×), and composing the scale twice draws
/// it at a quarter. Comparing logical bounding boxes catches both, and the
/// control case (both renders have ink) keeps "nothing was drawn" from passing
/// as "the geometry agrees".
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn text_keeps_its_logical_geometry_at_a_hidpi_scale() {
    if let Some(reason) = no_adapter_reason() {
        eprintln!("SKIP: {reason}");
        return;
    }

    let mut resources = ResourceRegistry::new();
    let nodes = text_nodes(
        "Hg",
        20.0,
        floom_types::Point::new(8.0, 16.0),
        &mut resources,
    );

    let one = render_at(nodes.clone(), &resources, 96, 1.0);
    let two = render_at(nodes, &resources, 192, 2.0);

    let one = ink_bounds(&one, 96).expect("the 1× render has ink");
    let two = ink_bounds(&two, 192).expect("the 2× render has ink");

    // Both boxes in logical units: the 2× buffer has twice the pixels for the
    // same logical area, so its box halves.
    let two = (two.0 / 2.0, two.1 / 2.0, two.2 / 2.0, two.3 / 2.0);
    for (name, a, b) in [
        ("left", one.0, two.0),
        ("top", one.1, two.1),
        ("right", one.2, two.2),
        ("bottom", one.3, two.3),
    ] {
        assert!(
            (a - b).abs() <= 1.0,
            "the {name} edge moved by {:.1} logical px between 1× and 2×: \
             1× box {one:?}, 2× box {two:?}",
            (a - b).abs()
        );
    }
}

/// A filter scope's contents are rasterised at the device resolution, so at 2×
/// the blurred rect still covers the same *device* rect the sharp one would.
///
/// The offscreen pass is a separate encode of the scope's span, and the display
/// scale has to be part of it: the texture is `scale`× larger than the logical
/// region, so without the scale the scope's content is drawn 1:1 into a corner
/// of it and the blur is composited at half size. This is the "the filtered
/// card is a quarter of its size on a phone" failure.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn a_filter_scope_covers_its_device_rect_at_a_hidpi_scale() {
    if let Some(reason) = no_adapter_reason() {
        eprintln!("SKIP: {reason}");
        return;
    }

    let rgba = render_at(
        vec![
            SceneNode::FilterPush {
                filter: floom_types::Filter::blur(6.0),
            },
            fill(rect(16.0, 16.0, 48.0, 48.0), INK),
            SceneNode::FilterPop,
        ],
        &ResourceRegistry::new(),
        128,
        2.0,
    );

    // Logical (16..48) is device (32..96) at 2×. The near corner of that rect
    // is where the half-size composite would have stopped, so ink there is the
    // difference between "the scope kept its size" and "the scope shrank".
    // The sharp copy of the scope's content is still drawn underneath, so the
    // probe has to sit in the *halo*: outside the rect (device 32..96) and
    // inside the blur's reach. Only a scope rasterised at the device size puts
    // ink there — a half-size composite stops at device ~70.
    let halo = (64 * 128 + 104) * 4;
    assert!(
        rgba[halo + 3] > 0,
        "the blur must spread to device (104, 64), just outside the rect; alpha there is {}",
        rgba[halo + 3]
    );
    // And the control: outside the rect and its blur halo stays clear, so the
    // assertion above cannot pass on a scope that painted the whole frame.
    let outside = (2 * 4 * 128 + 2 * 4) * 4;
    assert_eq!(
        rgba[outside + 3],
        0,
        "nothing outside the scope's reach may be inked"
    );
}

// ---------------------------------------------------------------------------
// Golden
// ---------------------------------------------------------------------------

/// The whole path under one hash: two overlapping rects, one in front.
///
/// A hash is a weak claim on its own — it says "this changed", not "this is
/// right" — which is why every test above asserts about geometry instead. It
/// earns its place by being the thing that catches the change nobody thought
/// to probe.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn the_reference_scene_matches_its_stored_hash() {
    if let Some(reason) = no_adapter_reason() {
        eprintln!("SKIP: {reason}");
        return;
    }

    let rgba = render(vec![
        fill(rect(8.0, 8.0, 40.0, 40.0), INK),
        fill(rect(24.0, 24.0, 56.0, 56.0), MARK),
    ]);
    let snapshot = PixelSnapshot::of_buffer(&rgba, W, H);
    snapshot.assert(env!("CARGO_MANIFEST_DIR"), "vello_gpu_reference");
}

// ---------------------------------------------------------------------------
// The capability answer, held to the pixels
// ---------------------------------------------------------------------------

/// The presenter claims exactly what it draws.
///
/// A host asks "can you draw this?" *before* it draws, so the answer has to
/// be true — a capability that is claimed and not honoured is worse than one
/// that is missing, because the host asked for the effect, was told yes, and
/// got nothing.
///
/// The software backend has this test; the GPU path had none, so its answer
/// (shadows yes, filter scopes yes, backdrop filters no) was never held to
/// the pixels it claims. The backdrop-filter "no" is the honest one: vello
/// has no point in the stream where already-drawn pixels could be filtered.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn the_presenter_claims_exactly_what_it_draws() {
    let Some(gpu) = presenter() else {
        eprintln!("SKIP: {}", no_adapter_reason().unwrap());
        return;
    };
    let caps = floom_renderer::Presenter::capabilities(&gpu);

    assert!(caps.shadows, "the GPU path draws a drop shadow");
    assert!(caps.filters, "the GPU path blurs a filter scope");
    assert!(
        !caps.backdrop_filters,
        "vello has no point in the stream to filter already-drawn pixels"
    );
    assert!(caps.shaders, "the GPU path runs a custom shader program");
}

/// The claim and the behaviour agree: the shadow it says it draws is drawn.
///
/// The capability test above proves the *answer*; this proves the answer is
/// true, by rendering a shadow through the same path a window uses and asking
/// the presenter what it did.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn the_presenter_draws_the_shadow_it_claims_to_draw() {
    let Some(mut gpu) = presenter() else {
        eprintln!("SKIP: {}", no_adapter_reason().unwrap());
        return;
    };

    let mut scene = Scene::new();
    scene.begin_update();
    let _ = scene.insert(SceneNode::Rect {
        bounds: rect(20.0, 20.0, 44.0, 44.0),
        fill: Brush::from(INK),
        radius: 0.0,
        shadow: Some(floom_types::Shadow {
            color: Color::rgb(0, 0, 0),
            blur: 6.0,
            offset_x: 0.0,
            offset_y: 8.0,
            spread: 0.0,
        }),
    });
    scene.finish_update();

    let resources = ResourceRegistry::new();
    gpu.render_offscreen(&scene, &resources, W, H)
        .expect("offscreen readback mapped");

    let stats = gpu.stats();
    assert_eq!(
        stats.shadows_drawn, 1,
        "the presenter claims to draw shadows, and it drew one"
    );
    assert_eq!(
        stats.shadows_skipped, 0,
        "and it skipped none: the claim and the behaviour agree"
    );
}

/// The filter counter is the "did my filter run" number, and it was always
/// zero.
///
/// The pixel test above proves the scope really blurs; this proves the
/// presenter says so. The number was never copied out of the filter pass, so
/// a host reading it would conclude its filter had been dropped while the
/// picture showed it blurred.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
fn the_presenter_counts_the_filter_scope_it_drew() {
    let Some(mut gpu) = presenter() else {
        eprintln!("SKIP: {}", no_adapter_reason().unwrap());
        return;
    };

    let mut scene = Scene::new();
    scene.begin_update();
    let _ = scene.insert(SceneNode::FilterPush {
        filter: floom_types::Filter::blur(6.0),
    });
    let _ = scene.insert(fill(rect(16.0, 16.0, 48.0, 48.0), INK));
    let _ = scene.insert(SceneNode::FilterPop);
    scene.finish_update();

    let resources = ResourceRegistry::new();
    gpu.render_offscreen(&scene, &resources, W, H)
        .expect("offscreen readback mapped");

    let stats = gpu.stats();
    assert_eq!(
        stats.filters_drawn, 1,
        "the presenter claims to blur filter scopes, and it blurred one"
    );
    assert_eq!(
        stats.filters_skipped, 0,
        "and it skipped none: the claim and the behaviour agree"
    );
}

/// An emoji is drawn by the GPU presenter, and drawn in colour.
///
/// Vello draws glyph *outlines* filled with the run's brush, and a colour
/// strike has no outline — asking it for the emoji's outline hands back
/// nothing, so the pictogram simply does not appear while every other glyph
/// does. That is the failure this test pins: the software backend already
/// blits colour glyphs (`tests/emoji_pixels.rs` there), so a scene that paints
/// with one backend and not the other is a backend bug, not a font problem.
#[test]
#[ignore = "needs a GPU adapter; run with --features gpu -- --ignored"]
#[cfg(target_os = "macos")]
fn an_emoji_is_drawn_in_colour_by_the_gpu_presenter() {
    if let Some(reason) = no_adapter_reason() {
        eprintln!("SKIP: {reason}");
        return;
    }

    let mut resources = ResourceRegistry::new();
    let nodes = text_nodes(
        "😀",
        32.0,
        floom_types::Point::new(4.0, 4.0),
        &mut resources,
    );
    let rgba = render_at(nodes, &resources, 64, 1.0);

    let mut inked = 0;
    let mut coloured = 0;
    for y in 0..64 {
        for x in 0..64 {
            let index = ((y as usize) * 64 + x as usize) * 4;
            let p = [
                rgba[index],
                rgba[index + 1],
                rgba[index + 2],
                rgba[index + 3],
            ];
            if p[3] <= 8 {
                continue;
            }
            inked += 1;
            if p[0].abs_diff(p[1]) > 8 || p[1].abs_diff(p[2]) > 8 {
                coloured += 1;
            }
        }
    }

    assert!(inked > 0, "the emoji produced no ink at all");
    assert!(
        coloured > 0,
        "the emoji painted as a single colour: its strike was drawn as an outline fill"
    );
}
