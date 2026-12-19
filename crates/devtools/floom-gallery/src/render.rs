// SPDX-License-Identifier: MIT
//! Headless rendering through the software and web presenters.

use floom_app::{AppRunner, WidgetHost};
use floom_core::Length;
use floom_core_theme::global_theme::{is_dark, set_dark};
use floom_layout::LayoutStyle;
use floom_platform::{FakePlatform, Platform, WindowConfig};
use floom_renderer::{Presenter, RendererCapabilities};
use floom_renderer_software::SoftwarePresenter;
use floom_renderer_web::WebPresenter;
use floom_snapshot::{PixelSnapshot, SceneSnapshot, SemanticsSnapshot, encode_png, write_png};
use floom_testkit::TestApp;
use floom_types::{FontFamily, Size};
use std::path::Path;

use crate::catalog::{
    ComponentDescriptor, PreviewEnvironment, PreviewRenderer, PreviewValues, ThemeMode,
};
use crate::{GalleryError, PreviewFrame};

/// The public-domain Ahem face already bundled for Floom's screenshot goldens.
const AHEM: &[u8] = include_bytes!("../../floom-snapshot/tests/fixtures/ahem.ttf");

struct DarkGuard(bool);

impl DarkGuard {
    fn set(dark: bool) -> Self {
        let previous = is_dark();
        set_dark(dark);
        Self(previous)
    }
}

impl Drop for DarkGuard {
    fn drop(&mut self) {
        set_dark(self.0);
    }
}

pub(crate) fn validate_scale(scale: f64) -> Result<(), GalleryError> {
    if scale.is_finite() && (0.25..=4.0).contains(&scale) {
        Ok(())
    } else {
        Err(GalleryError::InvalidScale(scale))
    }
}

fn renderer_supported(entry: &ComponentDescriptor, renderer: PreviewRenderer) -> bool {
    // Both presenters render the same real fixture today. A future entry may
    // name fewer renderers, and this check keeps that refusal explicit.
    match (entry.id, renderer) {
        (_, PreviewRenderer::Software | PreviewRenderer::Web) => true,
    }
}

pub(crate) fn render_entry(
    entry: &ComponentDescriptor,
    environment: &PreviewEnvironment,
    values: &PreviewValues,
) -> Result<PreviewFrame, GalleryError> {
    validate_scale(environment.scale)?;
    if !renderer_supported(entry, environment.renderer) {
        return Err(GalleryError::UnsupportedRenderer {
            component: entry.id,
            renderer: environment.renderer,
        });
    }

    let _dark = DarkGuard::set(environment.theme == ThemeMode::Dark);
    if environment.deterministic_fonts {
        floom_text::register_font(AHEM.to_vec(), FontFamily::SansSerif);
    }
    let logical = Size::new(entry.viewport.width as f64, entry.viewport.height as f64);
    let root = entry.build(values, environment.design_system);
    let rendered = match environment.renderer {
        PreviewRenderer::Software => render_software(logical, root, environment),
        PreviewRenderer::Web => render_web(logical, root, environment),
    }?;
    let pixel_snapshot =
        PixelSnapshot::of_buffer(&rendered.pixels, rendered.width, rendered.height);
    let diagnostics = diagnostics(
        entry,
        environment,
        rendered.width,
        rendered.height,
        rendered.capabilities,
    );
    Ok(PreviewFrame {
        id: entry.id.to_string(),
        environment: *environment,
        width: rendered.width,
        height: rendered.height,
        pixels: rendered.pixels,
        pixel_hash: pixel_snapshot.hash,
        scene: rendered.scene,
        semantics: rendered.semantics,
        capabilities: rendered.capabilities,
        diagnostics,
    })
}

struct Rendered {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    capabilities: RendererCapabilities,
    scene: SceneSnapshot,
    semantics: SemanticsSnapshot,
}

fn render_software(
    logical: Size,
    root: Box<dyn floom_core::WidgetAny>,
    environment: &PreviewEnvironment,
) -> Result<Rendered, GalleryError> {
    let deterministic = environment.deterministic_fonts;
    let scale = environment.scale;
    let mut app = TestApp::new_boxed_configured(logical, root, scale, move |host| {
        if deterministic {
            host.register_font(AHEM.to_vec(), FontFamily::SansSerif);
        }
    });
    let (width, height, pixels, capabilities) = {
        let presenter: &SoftwarePresenter = app.runner().presenter();
        (
            presenter.width(),
            presenter.height(),
            presenter.pixels().to_vec(),
            presenter.capabilities(),
        )
    };
    validate_pixels(width, height, &pixels)?;
    Ok(Rendered {
        width,
        height,
        pixels,
        capabilities,
        scene: SceneSnapshot::of(app.host().scene()),
        semantics: SemanticsSnapshot::of(app.host().semantics()),
    })
}

fn render_web(
    logical: Size,
    root: Box<dyn floom_core::WidgetAny>,
    environment: &PreviewEnvironment,
) -> Result<Rendered, GalleryError> {
    let mut platform = FakePlatform::new().with_scale_factor(environment.scale);
    let mut host = WidgetHost::new();
    if environment.deterministic_fonts {
        host.register_font(AHEM.to_vec(), FontFamily::SansSerif);
    }
    let style = LayoutStyle {
        width: Some(Length::Px(logical.width as f32)),
        height: Some(Length::Px(logical.height as f32)),
        ..LayoutStyle::default()
    };
    host.mount_root_boxed(style, root);
    let mut runner = AppRunner::new(host, WebPresenter::new());
    let _window = platform.create_window(WindowConfig {
        title: "Floom gallery preview".into(),
        size: logical,
        resizable: true,
    });
    for _ in 0..6 {
        runner.pump(&mut platform);
    }
    let (width, height, pixels, capabilities) = {
        let presenter = runner.presenter();
        (
            presenter.width(),
            presenter.height(),
            presenter.pixels().to_vec(),
            presenter.capabilities(),
        )
    };
    validate_pixels(width, height, &pixels)?;
    Ok(Rendered {
        width,
        height,
        pixels,
        capabilities,
        scene: SceneSnapshot::of(runner.host().scene()),
        semantics: SemanticsSnapshot::of(runner.host().semantics()),
    })
}

fn validate_pixels(width: u32, height: u32, pixels: &[u8]) -> Result<(), GalleryError> {
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4));
    if width == 0 || height == 0 || expected != Some(pixels.len()) {
        return Err(GalleryError::Render(format!(
            "presenter produced {} bytes for {width}x{height}",
            pixels.len()
        )));
    }
    Ok(())
}

fn diagnostics(
    entry: &ComponentDescriptor,
    environment: &PreviewEnvironment,
    width: u32,
    height: u32,
    capabilities: RendererCapabilities,
) -> Vec<String> {
    let mut lines = vec![
        format!(
            "renderer: {} via {}; logical {}x{}, scale {}, physical {width}x{height}.",
            environment.renderer.id(),
            if environment.renderer == PreviewRenderer::Web {
                "WebPresenter"
            } else {
                "SoftwarePresenter"
            },
            entry.viewport.width,
            entry.viewport.height,
            environment.scale
        ),
        format!(
            "fixture: real `{}` component, pinned to {}; no user application was started.",
            entry.name,
            environment.design_system.label()
        ),
        "platform: headless FakePlatform; windowing, OS IME, native views, and hardware input are outside this preview."
            .to_string(),
        format!(
            "fonts: {}.",
            if environment.deterministic_fonts {
                "deterministic Ahem face"
            } else {
                "system fonts (machine-dependent pixels)"
            }
        ),
    ];
    if environment.renderer == PreviewRenderer::Web {
        lines.push(
            "web: headless pixels use the CPU path; in wasm this presenter blits to a canvas, which is not exercised here."
                .to_string(),
        );
    }
    let flags = [
        ("shadows", capabilities.shadows),
        ("filters", capabilities.filters),
        ("backdrop_filters", capabilities.backdrop_filters),
        ("shaders", capabilities.shaders),
    ];
    let unsupported: Vec<&str> = flags
        .into_iter()
        .filter(|(_, supported)| !supported)
        .map(|(name, _)| name)
        .collect();
    if unsupported.is_empty() {
        lines.push("unsupported effects: none reported by this presenter.".to_string());
    } else {
        lines.push(format!(
            "unsupported effects: {}; these are not drawn and are never approximated.",
            unsupported.join(", ")
        ));
    }
    lines.push(format!(
        "capabilities: shadows={} filters={} backdrop_filters={} shaders={}.",
        capabilities.shadows,
        capabilities.filters,
        capabilities.backdrop_filters,
        capabilities.shaders
    ));
    lines
}

impl PreviewFrame {
    /// The pixel snapshot form expected by `floom_snapshot::assert_pixels`.
    pub fn pixel_snapshot(&self) -> PixelSnapshot {
        PixelSnapshot::of_buffer(&self.pixels, self.width, self.height)
    }

    /// Encode the current pixels as PNG bytes.
    pub fn png(&self) -> Result<Vec<u8>, GalleryError> {
        Ok(encode_png(&self.pixels, self.width, self.height)?)
    }

    /// Write the current pixels to a PNG path.
    pub fn export_png(&self, path: impl AsRef<Path>) -> Result<(), GalleryError> {
        write_png(path, &self.pixels, self.width, self.height)?;
        Ok(())
    }
}
