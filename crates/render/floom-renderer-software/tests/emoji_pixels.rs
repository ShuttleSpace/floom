// SPDX-License-Identifier: MIT
//! Colour glyphs, at the **rendering** level.
//!
//! Emoji are not outlines with an alpha mask: a colour strike (sbix on Apple,
//! CBDT on Android, COLR on Windows) carries RGBA per pixel. A rasteriser that
//! only asks swash for masks silently drops them — the field looks empty where
//! the pictogram should be — which is what happened in Floom's own painter while
//! every native OS control drew the same string fine.
//!
//! The machine-gated part: whether the emoji *face* exists is a property of the
//! machine, so this test runs where that face is known to be, like the CJK test
//! in `text_pixels.rs`. What it checks is not "a font exists" but "the colour
//! bytes reached the surface as colour".

use floom_renderer::{FrameInfo, Renderer};
use floom_renderer_software::SoftwareRenderer;
use floom_scene::{Resource, ResourceKind, ResourceRegistry, Scene, SceneNode};
use floom_text::{TextLayoutOptions, TextShaper};
use floom_types::{Color, Point, Size};

const SIZE: (u32, u32) = (64, 32);

fn render(text: &str) -> SoftwareRenderer {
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
    scene.insert(SceneNode::Text {
        origin: Point::new(2.0, 2.0),
        size: Size::new(f64::from(width), 16.0),
        glyphs,
        color: Color::rgb(0, 0, 0),
    });
    scene.finish_update();

    let mut sw = SoftwareRenderer::new(SIZE.0, SIZE.1);
    sw.begin_frame(&FrameInfo::software(SIZE.0, SIZE.1, 1));
    sw.render_scene_with_resources(&scene, scene.damage(), &registry);
    sw.end_frame();
    sw
}

/// `(inked, coloured)` pixels: any coverage, and coverage whose channels differ.
fn pixels(sw: &SoftwareRenderer) -> (usize, usize) {
    let mut inked = 0;
    let mut coloured = 0;
    for y in 0..SIZE.1 {
        for x in 0..SIZE.0 {
            let Some(pixel) = sw.pixel_rgba(x, y) else {
                continue;
            };
            if pixel[3] == 0 {
                continue;
            }
            inked += 1;
            if pixel[0] != pixel[1] || pixel[1] != pixel[2] {
                coloured += 1;
            }
        }
    }
    (inked, coloured)
}

/// The control: Latin text paints, and paints in one colour. If this failed, the
/// coloured-emoji assertion below would be measuring nothing.
#[test]
fn latin_text_paints_in_a_single_colour() {
    let (inked, coloured) = pixels(&render("Hello"));
    assert!(inked > 0, "the fixture draws no ink at all");
    assert_eq!(
        coloured, 0,
        "a plain outline glyph must not produce colour pixels"
    );
}

/// The point: an emoji reaches the surface as a coloured pictogram, not as a
/// black silhouette and not as nothing.
#[test]
#[cfg(target_os = "macos")]
fn an_emoji_reaches_the_surface_in_colour() {
    let (inked, coloured) = pixels(&render("😀"));
    assert!(
        inked > 0,
        "the emoji produced no ink — is the face missing?"
    );
    assert!(
        coloured > 0,
        "the emoji painted as a flat silhouette: its colour was dropped"
    );
}
