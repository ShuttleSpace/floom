// SPDX-License-Identifier: MIT
//! The fallback text field's clip, at the **rendering** level.
//!
//! `floom-widgets` proves the field declares `ClipShape::Box`, `floom-app`
//! proves the host brackets the field's own paint with `ClipPush`/`ClipPop`, and
//! this proves the renderer makes that bracket mean something: a run shaped
//! wider than the box must leave the surface outside the box untouched.
//!
//! Three tests, because each can pass while the whole thing is broken: the scene
//! declaration, the marker, and the pixels.

use floom_renderer::{FrameInfo, Renderer};
use floom_renderer_software::SoftwareRenderer;
use floom_scene::{Resource, ResourceKind, ResourceRegistry, Scene, SceneNode};
use floom_text::{TextLayoutOptions, TextShaper};
use floom_types::{Color, Point, Rect, Size};

/// Wide enough for the clipped run plus a stretch of surface to the right of it.
const SIZE: (u32, u32) = (160, 32);

/// Where the field's box is: the clip, and the right edge of what may be inked.
const FIELD: Rect = Rect {
    x0: 0.0,
    y0: 0.0,
    x1: 60.0,
    y1: 24.0,
};

/// The scene a fallback field paints: one long run inside its own clip.
fn clipped_run(text: &str) -> (Scene, ResourceRegistry) {
    let mut shaper = TextShaper::new();
    let laid = shaper.shape(text, &TextLayoutOptions::default());
    let runs = laid.runs.clone();
    let width = laid.lines.first().map(|line| line.width).unwrap_or(0.0f32);

    let mut registry = ResourceRegistry::new();
    let glyphs = registry.insert(Resource {
        kind: ResourceKind::glyph_runs_with_text(runs, text),
    });

    let mut scene = Scene::new();
    scene.begin_update();
    scene.insert(SceneNode::ClipPush {
        region: floom_types::ClipRegion::rect(FIELD),
    });
    scene.insert(SceneNode::Text {
        origin: Point::new(4.0, 4.0),
        size: Size::new(f64::from(width), 16.0),
        glyphs,
        color: Color::rgb(0, 0, 0),
    });
    scene.insert(SceneNode::ClipPop);
    scene.finish_update();
    (scene, registry)
}

fn render(text: &str) -> SoftwareRenderer {
    let (scene, registry) = clipped_run(text);
    let mut sw = SoftwareRenderer::new(SIZE.0, SIZE.1);
    sw.begin_frame(&FrameInfo::software(SIZE.0, SIZE.1, 1));
    sw.render_scene_with_resources(&scene, scene.damage(), &registry);
    sw.end_frame();
    sw
}

/// Pixels with any ink in `x0..x1` across the full height.
fn inked_between(sw: &SoftwareRenderer, x0: u32, x1: u32) -> usize {
    let mut count = 0;
    for y in 0..SIZE.1 {
        for x in x0..x1 {
            if sw.pixel_rgba(x, y).is_some_and(|pixel| pixel[3] != 0) {
                count += 1;
            }
        }
    }
    count
}

/// The control: a run this long really does reach past the box when nothing
/// clips it, so "no ink on the right" below is the clip's doing.
#[test]
fn a_long_run_without_a_clip_paints_past_the_box() {
    let text = "a value much wider than the field";
    let (mut scene, registry) = clipped_run(text);
    // Same scene, markers removed: this is what the field used to paint.
    let mut unclipped = Scene::new();
    unclipped.begin_update();
    for (_, node) in scene.iter() {
        if !matches!(node, SceneNode::ClipPush { .. } | SceneNode::ClipPop) {
            unclipped.insert(node.clone());
        }
    }
    unclipped.finish_update();
    scene = unclipped;

    let mut sw = SoftwareRenderer::new(SIZE.0, SIZE.1);
    sw.begin_frame(&FrameInfo::software(SIZE.0, SIZE.1, 1));
    sw.render_scene_with_resources(&scene, scene.damage(), &registry);
    sw.end_frame();

    assert!(
        inked_between(&sw, FIELD.x1 as u32 + 4, SIZE.0) > 0,
        "the fixture is wrong: this run does not overflow, so the clip test \
         below would pass for the wrong reason"
    );
}

/// The point of the whole change: ink stops at the box.
#[test]
fn a_clipped_run_leaves_no_ink_outside_the_box() {
    let sw = render("a value much wider than the field");
    assert!(
        inked_between(&sw, 0, FIELD.x1 as u32) > 0,
        "the field paints nothing at all, so 'nothing outside' means nothing"
    );
    assert_eq!(
        inked_between(&sw, FIELD.x1 as u32 + 1, SIZE.0),
        0,
        "the run painted past the field's clip"
    );
}
