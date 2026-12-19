// SPDX-License-Identifier: MIT
//! The standalone transport contract: publish, serve, refresh, stop.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use floom_devtools::{
    ConsoleLog, HostAdapter, HostSnapshots, HttpServer, SnapshotHost, TcpTransport,
};
use floom_inspector::{
    ConsoleSnapshot, LayoutDto, LayoutEntry, LayoutSnapshot, PerformanceSnapshot, ProtocolVersion,
    SceneLines, ScreenshotSnapshot, StyleEntry, StylePropsDto, StyleSnapshot, TreeNodeInfo,
    TreeSnapshot,
};

fn sample_tree() -> TreeSnapshot {
    TreeSnapshot {
        version: ProtocolVersion::current(),
        root: 1,
        nodes: vec![TreeNodeInfo {
            id: 1,
            kind: "host".into(),
            key: Some("app.root".into()),
            source: None,
            parent: None,
            children: vec![],
        }],
    }
}

fn sample_snapshots() -> HostSnapshots {
    HostSnapshots {
        tree: Some(sample_tree()),
        styles: Some(StyleSnapshot {
            version: ProtocolVersion::current(),
            entries: vec![StyleEntry {
                id: 1,
                state: "normal".into(),
                style: StylePropsDto {
                    background: None,
                    foreground: None,
                    opacity: None,
                    font_size: None,
                    padding: None,
                    radius: None,
                    border_width: None,
                    border_color: None,
                    elevation: None,
                },
            }],
        }),
        layout: Some(LayoutSnapshot {
            version: ProtocolVersion::current(),
            entries: vec![LayoutEntry {
                id: 1,
                layout: LayoutDto {
                    width: Some(320.0),
                    height: None,
                    flex_grow: None,
                    axis: None,
                    gap: None,
                    main_align: None,
                    cross_align: None,
                    position: None,
                    inset: None,
                },
            }],
        }),
        scene: Some(SceneLines {
            version: ProtocolVersion::current(),
            lines: vec!["Rect { bounds: 0..320 }".into()],
        }),
        performance: Some(PerformanceSnapshot::default()),
        console: Some(ConsoleSnapshot {
            version: ProtocolVersion::current(),
            entries: vec![],
        }),
        screenshot: Some(ScreenshotSnapshot::from_rgba(1, 1, vec![10, 20, 30, 255])),
    }
}

fn get(port: u16, path: &str) -> (u16, String, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect transport");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    let (head, body) = response.split_once("\r\n\r\n").expect("http response head");
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .expect("status code");
    (status, head.to_string(), body.to_string())
}

fn request(port: u16, method: &str, path: &str) -> (u16, String, String) {
    if method == "GET" {
        return get(port, path);
    }
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect transport");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    let (head, body) = response.split_once("\r\n\r\n").expect("http response head");
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .expect("status code");
    (status, head.to_string(), body.to_string())
}

#[test]
fn snapshot_host_shares_published_state_and_keeps_absent_fields_null() {
    let host = SnapshotHost::new();
    let clone = host.clone();
    assert_eq!(host.snapshots(), HostSnapshots::default());
    let json: serde_json::Value =
        serde_json::from_str(&host.snapshots().to_json()).expect("bundle JSON");
    assert!(
        json.as_object()
            .unwrap()
            .values()
            .all(|value| value.is_null())
    );

    let snapshots = sample_snapshots();
    clone.publish(snapshots.clone());
    assert_eq!(host.current(), snapshots);
    clone.update(|bundle| bundle.console = None);
    assert!(host.console().is_none());
    assert_eq!(host.tree(), Some(sample_tree()));

    // A default adapter publishes nothing; it never invents snapshot data.
    struct Empty;
    impl HostAdapter for Empty {}
    assert_eq!(Empty.snapshots(), HostSnapshots::default());
}

#[test]
fn console_log_is_bounded_and_produces_protocol_snapshots() {
    let log = ConsoleLog::new(2);
    log.push("info", "first", None, 1);
    log.push("warn", "second", None, 2);
    log.push("error", "third", None, 3);
    let snapshot = log.snapshot();
    assert_eq!(snapshot.version, ProtocolVersion::current());
    let messages: Vec<_> = snapshot
        .entries
        .iter()
        .map(|e| e.message.as_str())
        .collect();
    assert_eq!(messages, ["second", "third"]);
    assert_eq!(snapshot.entries[1].level, "error");
    assert_eq!(snapshot.entries[1].time_ns, 3);
}

#[test]
fn transport_serves_the_frontend_and_every_snapshot_endpoint() {
    let host = Arc::new(SnapshotHost::new());
    let server: HttpServer = TcpTransport::bind("127.0.0.1:0")
        .expect("bind")
        .serve(host.clone())
        .expect("serve");
    let port = server.local_addr().port();
    assert_eq!(server.url(), format!("http://127.0.0.1:{port}"));

    let (status, head, body) = get(port, "/");
    assert_eq!(status, 200, "{head}\n{body}");
    assert!(head.contains("text/html"));
    for marker in [
        "Elements",
        "Styles",
        "Layout",
        "Screenshot",
        "Console",
        "Performance Timeline",
        "data-mode",
        "dock",
        "undock",
        "Open Window",
        "/api/snapshots",
        "canvas",
    ] {
        assert!(body.contains(marker), "frontend missing {marker}");
    }

    let (status, _, body) = get(port, "/api/health");
    assert_eq!(status, 200);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body).unwrap()["ok"],
        true
    );

    // Before the host publishes, every field is explicitly null, not invented.
    let (status, _, body) = get(port, "/api/snapshots");
    assert_eq!(status, 200);
    let empty: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert!(
        empty
            .as_object()
            .unwrap()
            .values()
            .all(|value| value.is_null())
    );
    let (status, _, body) = get(port, "/api/tree");
    assert_eq!(status, 200);
    assert_eq!(body, "null");

    let published = sample_snapshots();
    host.publish(published.clone());
    let (status, _, body) = get(port, "/api/snapshots");
    assert_eq!(status, 200);
    let bundle: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        bundle["tree"],
        serde_json::to_value(&published.tree).unwrap()
    );
    assert_eq!(
        bundle["styles"],
        serde_json::to_value(&published.styles).unwrap()
    );
    assert_eq!(
        bundle["layout"],
        serde_json::to_value(&published.layout).unwrap()
    );
    assert_eq!(
        bundle["scene"],
        serde_json::to_value(&published.scene).unwrap()
    );
    assert_eq!(
        bundle["performance"],
        serde_json::to_value(&published.performance).unwrap()
    );
    assert_eq!(
        bundle["console"],
        serde_json::to_value(&published.console).unwrap()
    );
    assert_eq!(
        bundle["screenshot"],
        serde_json::to_value(&published.screenshot).unwrap()
    );

    for (path, key) in [
        ("/api/tree", "tree"),
        ("/api/styles", "styles"),
        ("/api/layout", "layout"),
        ("/api/scene", "scene"),
        ("/api/performance", "performance"),
        ("/api/console", "console"),
        ("/api/screenshot", "screenshot"),
    ] {
        let (status, _, body) = get(port, path);
        assert_eq!(status, 200, "{path}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&body).unwrap(),
            bundle[key],
            "{path}"
        );
    }

    // Replacing the bundle is visible to the transport on the next refresh.
    host.publish(HostSnapshots {
        tree: Some(sample_tree()),
        ..HostSnapshots::default()
    });
    let (_, _, body) = get(port, "/api/screenshot");
    assert_eq!(body, "null");
    let (_, _, body) = get(port, "/api/tree");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body).unwrap(),
        serde_json::to_value(&published.tree).unwrap()
    );

    server.shutdown().expect("shutdown");
    // After shutdown the listener is gone: a fresh connection is refused.
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
}

#[test]
fn transport_reports_http_errors_for_bad_requests() {
    let host = Arc::new(SnapshotHost::new());
    let server = TcpTransport::bind("127.0.0.1:0")
        .expect("bind")
        .serve(host)
        .expect("serve");
    let port = server.local_addr().port();
    let (status, _, body) = get(port, "/not-found");
    assert_eq!(status, 404);
    assert!(body.contains("not found"));
    let (status, _, _) = request(port, "POST", "/api/tree");
    assert_eq!(status, 405);
    server.shutdown().expect("shutdown");
}
