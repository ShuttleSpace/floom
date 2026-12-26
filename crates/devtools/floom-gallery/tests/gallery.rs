// SPDX-License-Identifier: MIT
//! Contract, renderer, and golden-regression tests for the component gallery.

use floom_gallery::{
    DesignSystemChoice, GalleryError, PreviewEnvironment, PreviewHost, PreviewRenderer, catalog,
    server::GalleryServer, stories, story,
};
use floom_snapshot::{SceneSnapshot, SemanticsSnapshot, assert_pixels_within};
use floom_testkit::TestApp;
use floom_types::{FontFamily, Size};

const AHEM: &[u8] = include_bytes!("../../floom-snapshot/tests/fixtures/ahem.ttf");
use std::io::{Read, Write};
use std::net::TcpStream;

fn software() -> PreviewEnvironment {
    PreviewEnvironment::default()
}

#[test]
fn catalog_declares_complete_representative_entries() {
    let ids: Vec<_> = catalog().iter().map(|entry| entry.id).collect();
    assert_eq!(
        ids,
        ["button", "text", "text-input", "checkbox", "card", "list"]
    );
    for entry in catalog() {
        assert!(!entry.name.is_empty() && !entry.description.is_empty());
        assert!(entry.viewport.width > 0 && entry.viewport.height > 0);
        assert!(!entry.source.is_empty() && entry.api_docs.starts_with("docs/api/"));
        assert!(
            !entry.controls.is_empty(),
            "{} has no editable controls",
            entry.id
        );
        assert_eq!(PreviewRenderer::ALL.len(), 2);
        let values = entry.default_values();
        assert!(values.get("missing").is_none());
    }
}

#[test]
fn every_fixture_renders_real_ink_and_reports_capabilities() {
    for entry in catalog() {
        let frame = PreviewHost::render_id(entry.id, software()).unwrap();
        assert_eq!(frame.width, entry.viewport.width);
        assert_eq!(frame.height, entry.viewport.height);
        assert_eq!(
            frame.pixels.len(),
            (frame.width * frame.height * 4) as usize
        );
        let background = &frame.pixels[..4.min(frame.pixels.len())];
        let (pixels, _) = frame.pixels.as_chunks::<4>();
        let changed = pixels.iter().filter(|pixel| *pixel != background).count();
        assert!(changed > 50, "{} painted only the background", entry.id);
        assert!(!frame.pixel_hash.is_empty());
        assert!(!frame.scene.hash.is_empty());
        assert!(!frame.semantics.hash.is_empty());
        assert!(
            frame
                .diagnostics
                .iter()
                .any(|line| line.contains("unsupported effects"))
        );
        assert!(
            !frame.capabilities.shaders,
            "software/web fixtures do not use custom shaders"
        );
    }
}

#[test]
fn software_and_web_presenters_agree_on_the_reference_pixel() {
    let environment = software();
    for id in ["button", "card", "list"] {
        let software_frame = PreviewHost::render_id(id, environment).unwrap();
        let mut web = environment;
        web.renderer = PreviewRenderer::Web;
        let web_frame = PreviewHost::render_id(id, web).unwrap();
        assert_eq!(software_frame.pixel_hash, web_frame.pixel_hash, "{id}");
        assert_eq!(software_frame.scene.hash, web_frame.scene.hash, "{id}");
    }
}

#[test]
fn theme_design_system_scale_and_properties_change_rendering() {
    let host = PreviewHost::new();
    let first = host.render().unwrap();
    let mut theme = *host.environment();
    theme.theme = floom_gallery::ThemeMode::Dark;
    let dark = PreviewHost::render_id("button", theme).unwrap();
    assert_ne!(first.pixel_hash, dark.pixel_hash);

    let mut ds = *host.environment();
    ds.design_system = DesignSystemChoice::Fluent;
    let fluent = PreviewHost::render_id("button", ds).unwrap();
    assert_ne!(first.pixel_hash, fluent.pixel_hash);

    let mut scaled = *host.environment();
    scaled.scale = 2.0;
    let scaled_frame = PreviewHost::render_id("button", scaled).unwrap();
    assert_eq!((scaled_frame.width, scaled_frame.height), (720, 360));
    assert_ne!(first.pixel_hash, scaled_frame.pixel_hash);

    let mut changed = host;
    changed.set_property("label", "Changed label").unwrap();
    assert_ne!(first.pixel_hash, changed.render().unwrap().pixel_hash);
}

#[test]
fn invalid_selection_properties_and_scale_are_rejected() {
    assert!(matches!(
        PreviewHost::render_id("nope", software()),
        Err(GalleryError::UnknownComponent(_))
    ));
    let mut host = PreviewHost::new();
    assert!(matches!(
        host.select("nope"),
        Err(GalleryError::UnknownComponent(_))
    ));
    assert!(matches!(
        host.set_property("missing", "x"),
        Err(GalleryError::InvalidProperty { .. })
    ));
    host.select("checkbox").unwrap();
    assert!(matches!(
        host.set_property("checked", "maybe"),
        Err(GalleryError::InvalidProperty { .. })
    ));
    assert!(matches!(
        host.set_scale(0.0),
        Err(GalleryError::InvalidScale(_))
    ));
    assert!(matches!(
        host.set_scale(f64::NAN),
        Err(GalleryError::InvalidScale(_))
    ));
    assert!(matches!(
        host.set_scale(9.0),
        Err(GalleryError::InvalidScale(_))
    ));
}

#[test]
fn design_system_lookup_rejects_unknown_ids() {
    for choice in DesignSystemChoice::ALL {
        assert_eq!(DesignSystemChoice::from_id(choice.id()), Some(choice));
    }
    assert!(DesignSystemChoice::from_id("other").is_none());
}

#[test]
fn stories_and_catalog_name_the_same_six_scenes() {
    let story_ids: Vec<_> = stories().iter().map(|story| story.id).collect();
    let catalog_ids: Vec<_> = catalog().iter().map(|entry| entry.id).collect();
    assert_eq!(story_ids, catalog_ids);
    for story in stories() {
        let entry = story.entry();
        assert_eq!(story.component, entry.id);
        assert_eq!(story.title, entry.name);
        assert_eq!(story.description, entry.description);
        assert!(story.snapshot.scene && story.snapshot.semantics && story.snapshot.pixels);
        assert_eq!(story.snapshot.tolerance, floom_snapshot::Tolerance::EXACT);
        assert_eq!(story.snapshot_name(), format!("gallery-{}", story.id));
    }
    assert!(story("missing").is_none());
    assert!(
        stories()
            .iter()
            .all(|entry| Some(entry.id) == story(entry.id).map(|s| s.id))
    );
}

#[test]
fn a_story_renders_the_catalog_fixture_itself() {
    let environment = software();
    for story in stories() {
        let from_story = story.render(environment).unwrap();
        let from_catalog = PreviewHost::render_id(story.component, environment).unwrap();
        assert_eq!(
            from_story.pixel_hash, from_catalog.pixel_hash,
            "{}",
            story.id
        );
        assert_eq!(
            from_story.scene.hash, from_catalog.scene.hash,
            "{}",
            story.id
        );
        assert_eq!(
            from_story.semantics.hash, from_catalog.semantics.hash,
            "{}",
            story.id
        );
    }
}

#[test]
fn a_story_builds_the_same_headless_scene_as_its_own_render() {
    let environment = software();
    for story in stories() {
        let entry = story.entry();
        let size = Size::new(entry.viewport.width as f64, entry.viewport.height as f64);
        let values = entry.default_values();
        floom_text::register_font(AHEM.to_vec(), FontFamily::SansSerif);
        let root = story.build(&values, environment.design_system);
        let app = TestApp::new_boxed_configured(size, root, 1.0, |host| {
            host.register_font(AHEM.to_vec(), FontFamily::SansSerif);
        });
        let rendered = story.render(environment).unwrap();
        assert_eq!(
            SceneSnapshot::of(app.host().scene()).hash,
            rendered.scene.hash,
            "{} built a different scene headless than through its render",
            story.id
        );
        assert_eq!(
            SemanticsSnapshot::of(app.host().semantics()).hash,
            rendered.semantics.hash,
            "{} built different semantics headless than through its render",
            story.id
        );
    }
}

#[test]
fn golden_regression_for_all_six_fixtures() {
    let environment = software();
    for story in stories() {
        let frame = story.render(environment).unwrap();
        let name = story.snapshot_name();
        if story.snapshot.scene {
            frame
                .scene
                .assert(env!("CARGO_MANIFEST_DIR"), &format!("{name}.scene"));
        }
        if story.snapshot.semantics {
            frame
                .semantics
                .assert(env!("CARGO_MANIFEST_DIR"), &format!("{name}.semantics"));
        }
        if story.snapshot.pixels {
            assert_pixels_within(
                &frame.pixel_snapshot(),
                env!("CARGO_MANIFEST_DIR"),
                &name,
                story.snapshot.tolerance,
            );
        }
    }
}

fn request(addr: std::net::SocketAddr, path: &str) -> Vec<u8> {
    let mut stream = TcpStream::connect(addr).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = Vec::new();
    stream.read_to_end(&mut response).unwrap();
    response
}

#[test]
fn standalone_server_serves_ui_catalog_png_and_errors() {
    let server = GalleryServer::start(0).unwrap();
    let address = server.local_addr();
    assert_eq!(address.ip().to_string(), "127.0.0.1");

    let index = String::from_utf8(request(address, "/")).unwrap();
    assert!(index.starts_with("HTTP/1.1 200 OK"));
    assert!(index.contains("Floom Component Gallery"));
    assert!(index.contains("api/render"));

    let catalog_response = String::from_utf8(request(address, "/api/catalog")).unwrap();
    assert!(catalog_response.starts_with("HTTP/1.1 200 OK"));
    let body = catalog_response.split("\r\n\r\n").nth(1).unwrap();
    let json: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(json["components"].as_array().unwrap().len(), 6);
    assert_eq!(json["renderers"].as_array().unwrap().len(), 2);
    assert_eq!(json["design_systems"].as_array().unwrap().len(), 3);

    let png = request(
        address,
        "/api/render?id=button&theme=dark&design_system=cupertino&renderer=web&scale=1.5",
    );
    let split = png.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let headers = String::from_utf8_lossy(&png[..split]);
    let body = &png[split + 4..];
    assert!(headers.starts_with("HTTP/1.1 200 OK"));
    assert!(headers.contains("Content-Type: image/png"));
    assert!(headers.contains("X-Floom-Component: button"));
    assert!(headers.contains("X-Floom-Width: 540"));
    assert!(headers.contains("X-Floom-Height: 270"));
    assert!(headers.contains("X-Floom-Pixel-Hash:"));
    assert!(headers.contains("X-Floom-Diagnostics:"));
    assert!(body.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert!(body.ends_with(b"IEND\xaeB`\x82"));

    assert!(request(address, "/api/render?id=nope").starts_with(b"HTTP/1.1 400 Bad Request"));
    assert!(request(address, "/missing").starts_with(b"HTTP/1.1 404 Not Found"));
}
