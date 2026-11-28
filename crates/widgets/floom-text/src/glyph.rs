// SPDX-License-Identifier: MIT
//! Swash glyph rasterisation, shared by every renderer.
//!
//! Both the CPU rasteriser and the GPU (vello) presenter draw text the way
//! mature GPU text stacks do — rasterise each glyph to an alpha mask with
//! swash at the *device* size, then blend that mask as a textured quad — rather
//! than asking the GPU to fill a vector outline. Two reasons:
//!
//! * Resolution: rasterising at `font_size * scale` is correct at any density.
//! * Portability: driver-specific vector-glyph paths can draw heavier, thinner
//!   or malformed glyphs on some Android GPUs. A mask sampled as a texture is
//!   the same everywhere.

use peniko::FontData;

/// One rasterised glyph: its 8-bit alpha coverage and swash's placement of the
/// mask relative to the pen (left is pen→image-left; top is image-top→baseline,
/// y-down).
pub struct GlyphMask {
    pub placement: swash::zeno::Placement,
    pub data: Vec<u8>,
}

/// One rasterised colour glyph: RGBA8, premultiplied, the form every backend
/// blits.
///
/// Emoji arrive this way. A colour strike (CBDT / sbix / COLR) has no alpha
/// mask — flattening it to one would paint the pictogram in the *text* colour,
/// i.e. one solid blob — so it has to travel as an image and keep its own
/// colours.
pub struct GlyphColor {
    pub placement: swash::zeno::Placement,
    pub data: Vec<u8>,
}

/// What a glyph rasterised to: coverage, or colour.
///
/// One type rather than two entry points so a caller that caches glyphs — every
/// renderer does — has one entry shape to store and one match to draw. A glyph
/// is one or the other; there is no glyph that is both.
pub enum GlyphImage {
    Mask(GlyphMask),
    Color(GlyphColor),
}

impl GlyphImage {
    /// Bytes the image holds, for a renderer's cache accounting.
    pub fn len(&self) -> usize {
        match self {
            Self::Mask(mask) => mask.data.len(),
            Self::Color(color) => color.data.len(),
        }
    }

    /// Whether the image holds no bytes at all — the case a cache should treat
    /// as "nothing to store".
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn placement(&self) -> swash::zeno::Placement {
        match self {
            Self::Mask(mask) => mask.placement,
            Self::Color(color) => color.placement,
        }
    }
}

/// Rasterises one glyph at `font_size` device pixels, as a mask or as colour.
///
/// The sources are tried in swash's own preference order — COLR/COLRv1 outline
/// layers, then a colour bitmap strike, then the plain outline — so a font that
/// ships both forms gets the one it considers best.
pub fn rasterize_glyph_image(
    font: swash::FontRef<'_>,
    font_size: f32,
    glyph_id: u32,
) -> Option<GlyphImage> {
    use swash::scale::image::Content;
    use swash::scale::{Render, ScaleContext, Source, StrikeWith};
    use swash::zeno::Format;

    thread_local! {
        static SCALE_CONTEXT: std::cell::RefCell<ScaleContext> =
            std::cell::RefCell::new(ScaleContext::new());
    }

    SCALE_CONTEXT.with_borrow_mut(|context| {
        let mut scaler = context.builder(font).size(font_size).build();
        let mut render = Render::new(&[
            Source::ColorOutline(0),
            Source::ColorBitmap(StrikeWith::BestFit),
            Source::Outline,
        ]);
        render.format(Format::Alpha);
        let image = render.render(&mut scaler, glyph_id as u16)?;
        match image.content {
            Content::Mask => Some(GlyphImage::Mask(GlyphMask {
                placement: image.placement,
                data: image.data,
            })),
            Content::Color => Some(GlyphImage::Color(GlyphColor {
                placement: image.placement,
                data: image.data,
            })),
            // Subpixel masks are only produced when `Format::Subpixel` is
            // asked for, which this rasteriser never does.
            _ => None,
        }
    })
}

/// Rasterises one glyph as an 8-bit alpha mask at `font_size` device pixels.
///
/// The alpha-only form, for callers that cannot blit colour (and for tests that
/// want to state "this glyph has no mask"). A colour glyph answers `None`.
pub fn rasterize_glyph(
    font: swash::FontRef<'_>,
    font_size: f32,
    glyph_id: u32,
) -> Option<GlyphMask> {
    match rasterize_glyph_image(font, font_size, glyph_id)? {
        GlyphImage::Mask(mask) => Some(mask),
        GlyphImage::Color(_) => None,
    }
}

/// [`rasterize_glyph`] from a run's font blob, the form both renderers hold.
pub fn rasterize_glyph_from_font(
    font: &FontData,
    font_size: f32,
    glyph_id: u32,
) -> Option<GlyphMask> {
    let bytes = font.data.as_ref();
    if bytes.is_empty() {
        return None;
    }
    let font_ref = swash::FontRef::from_index(bytes, font.index as usize)?;
    rasterize_glyph(font_ref, font_size, glyph_id)
}
