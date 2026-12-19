// SPDX-License-Identifier: MIT
//! Contract, renderer, and golden-regression tests for the component gallery.

use floom_gallery::{
    DesignSystemChoice, GalleryError, PreviewEnvironment, PreviewHost, PreviewRenderer, catalog,
    server::GalleryServer,
};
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
fn golden_regression_for_all_six_fixtures() {
    let environment = software();
    for entry in catalog() {
        let frame = PreviewHost::render_id(entry.id, environment).unwrap();
        let name = format!("gallery-{}", entry.id);
        floom_snapshot::assert_pixels(&frame.pixel_snapshot(), env!("CARGO_MANIFEST_DIR"), &name);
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
