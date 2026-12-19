// SPDX-License-Identifier: MIT
//! The standalone transport contract: publish, serve, refresh, stop.

use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::Arc;
use std::thread;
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

struct Response {
    status: u16,
    head: String,
    body: String,
}

impl Response {
    fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap_or_else(|error| {
            panic!("invalid JSON ({error}): {}", self.body);
        })
    }
}

fn raw_request(port: u16, request: &[u8]) -> Response {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect transport");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    stream.write_all(request).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    let (head, body) = response.split_once("\r\n\r\n").expect("http response head");
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .expect("status code");
    Response {
        status,
        head: head.to_string(),
        body: body.to_string(),
    }
}

fn request(port: u16, token: &str, method: &str, path: &str, extra_headers: &str) -> Response {
    let auth = if token.is_empty() {
        String::new()
    } else {
        format!("Authorization: Bearer {token}\r\n")
    };
    raw_request(
        port,
        format!(
            "{method} {path} HTTP/1.1\r\nHost: localhost\r\n{auth}{extra_headers}Connection: close\r\n\r\n"
        )
        .as_bytes(),
    )
}

fn get(port: u16, token: &str, path: &str) -> Response {
    request(
        port,
        token,
        "GET",
        path,
        &format!(
            "X-Floom-Protocol: {}.{}\r\n",
            ProtocolVersion::current().major,
            ProtocolVersion::current().minor
        ),
    )
}

#[test]
fn snapshot_host_shares_published_state_and_keeps_absent_fields_null() {
    let host = SnapshotHost::new();
    let clone = host.clone();
    assert_eq!(host.snapshots(), HostSnapshots::default());
    assert_eq!(host.frame_id(), 0);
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
    assert_eq!(host.frame_id(), 1);
    assert_eq!(host.changed_since(1), Some(vec![]));
    clone.update(|bundle| bundle.console = None);
    assert!(host.console().is_none());
    assert_eq!(host.tree(), Some(sample_tree()));
    assert_eq!(host.frame_id(), 2);
    assert_eq!(host.changed_since(1), Some(vec!["console"]));

    // The delta window is bounded: an old frame falls back to a full bundle.
    for _ in 0..70 {
        clone.update(|bundle| bundle.tree = Some(sample_tree()));
    }
    assert_eq!(host.changed_since(1), None);
    assert_eq!(host.frame_id(), 72);

    // A default adapter publishes nothing; it never invents snapshot data.
    struct Empty;
    impl HostAdapter for Empty {}
    assert_eq!(Empty.snapshots(), HostSnapshots::default());
    assert_eq!(Empty.changed_since(0), None);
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
        .map(|entry| entry.message.as_str())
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
    let token = server.token().to_string();
    assert_eq!(server.url(), format!("http://127.0.0.1:{port}"));
    assert!(
        server
            .authenticated_url()
            .contains(&format!("token={token}"))
    );

    let response = get(port, &token, "/");
    assert_eq!(response.status, 200, "{}\n{}", response.head, response.body);
    assert!(response.head.contains("text/html"));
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
        "X-Floom-Protocol",
        "Authorization",
        "Protocol mismatch",
        "Session disconnected",
        "data-node-id",
        "canvas",
    ] {
        assert!(response.body.contains(marker), "frontend missing {marker}");
    }

    let response = get(port, &token, "/api/health");
    assert_eq!(response.status, 200);
    assert_eq!(response.json()["ok"], true);

    let session = get(port, &token, "/api/session").json();
    assert_eq!(session["session_id"], server.session_id());
    assert_eq!(session["read_only"], true);
    assert_eq!(session["protocol"]["major"], 1);

    let empty = get(port, &token, "/api/snapshots").json();
    assert!(empty["tree"].is_null());
    assert_eq!(empty["session_id"], server.session_id());
    assert_eq!(empty["protocol"]["major"], 1);
    assert_eq!(empty["frame_id"], 0);
    assert!(empty["timestamp_ns"].is_number());

    let response = get(port, &token, "/api/tree");
    assert_eq!(response.status, 200);
    assert_eq!(response.body, "null");

    let published = sample_snapshots();
    host.publish(published.clone());
    let bundle = get(port, &token, "/api/snapshots").json();
    for (field, expected) in [
        ("tree", serde_json::to_value(&published.tree).unwrap()),
        ("styles", serde_json::to_value(&published.styles).unwrap()),
        ("layout", serde_json::to_value(&published.layout).unwrap()),
        ("scene", serde_json::to_value(&published.scene).unwrap()),
        (
            "performance",
            serde_json::to_value(&published.performance).unwrap(),
        ),
        ("console", serde_json::to_value(&published.console).unwrap()),
        (
            "screenshot",
            serde_json::to_value(&published.screenshot).unwrap(),
        ),
    ] {
        assert_eq!(bundle[field], expected, "{field}");
    }
    assert_eq!(bundle["frame_id"], 1);
    assert_eq!(bundle["session_id"], server.session_id());

    for (path, key) in [
        ("/api/tree", "tree"),
        ("/api/styles", "styles"),
        ("/api/layout", "layout"),
        ("/api/scene", "scene"),
        ("/api/performance", "performance"),
        ("/api/console", "console"),
        ("/api/screenshot", "screenshot"),
    ] {
        let response = get(port, &token, path);
        assert_eq!(response.status, 200, "{path}");
        assert_eq!(response.json(), bundle[key], "{path}");
    }

    // An unchanged frame only carries metadata.
    let unchanged = get(port, &token, "/api/snapshots?since=1").json();
    assert_eq!(unchanged["incremental"], true);
    assert_eq!(unchanged["unchanged"], true);
    assert_eq!(unchanged["changed"], serde_json::json!([]));
    assert!(unchanged.get("tree").is_none());
    assert_eq!(unchanged["frame_id"], 1);

    // Updating one snapshot sends only that field.
    host.update(|bundle| bundle.console = None);
    let delta = get(port, &token, "/api/snapshots?since=1").json();
    assert_eq!(delta["incremental"], true);
    assert_eq!(delta["changed"], serde_json::json!(["console"]));
    assert!(delta["console"].is_null());
    assert!(delta.get("tree").is_none());
    assert!(delta.get("screenshot").is_none());
    assert_eq!(delta["frame_id"], 2);

    let full = get(port, &token, "/api/snapshots?since=0").json();
    assert_eq!(full["incremental"], true);
    assert!(
        full["tree"].is_object(),
        "since=0 has all fields in the window"
    );

    // Replacing the bundle is visible to the transport on the next refresh.
    host.publish(HostSnapshots {
        tree: Some(sample_tree()),
        ..HostSnapshots::default()
    });
    host.update(|bundle| {
        bundle.console = Some(ConsoleSnapshot {
            version: ProtocolVersion::current(),
            entries: vec![],
        })
    });
    assert!(get(port, &token, "/api/screenshot").json().is_null());
    assert_eq!(
        get(port, &token, "/api/tree").json(),
        serde_json::to_value(&published.tree).unwrap()
    );

    let bad_since = get(port, &token, "/api/snapshots?since=abc");
    assert_eq!(bad_since.status, 400);
    assert!(
        bad_since.json()["error"]
            .as_str()
            .unwrap()
            .contains("since")
    );

    let stats = server.stats();
    assert!(stats.connections > 0);
    assert!(stats.requests > 0);
    assert_eq!(stats.io_errors, 0);

    server.shutdown().expect("shutdown");
    // After shutdown the listener is gone: a fresh connection is refused.
    assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
}

#[test]
fn transport_requires_token_and_refuses_foreign_origins() {
    let host = Arc::new(SnapshotHost::new());
    let server = TcpTransport::bind("127.0.0.1:0")
        .expect("bind")
        .serve(host)
        .expect("serve");
    let port = server.local_addr().port();
    let token = server.token().to_string();

    let unauthorized = get(port, "", "/");
    assert_eq!(unauthorized.status, 401);
    assert!(unauthorized.head.contains("WWW-Authenticate: Bearer"));
    assert!(unauthorized.body.contains("token"));

    let wrong = get(port, "deadbeef", "/api/health");
    assert_eq!(wrong.status, 401);

    let query = request(port, "", "GET", &format!("/api/health?token={token}"), "");
    assert_eq!(query.status, 200);

    let post = request(port, &token, "POST", "/api/tree", "");
    assert_eq!(post.status, 405);

    let foreign = request(
        port,
        &token,
        "GET",
        "/api/health",
        "Origin: http://evil.example\r\n",
    );
    assert_eq!(foreign.status, 403);
    for origin in [
        format!("http://127.0.0.1:{port}"),
        format!("http://localhost:{port}"),
    ] {
        let allowed = request(
            port,
            &token,
            "GET",
            "/api/health",
            &format!("Origin: {origin}\r\n"),
        );
        assert_eq!(allowed.status, 200, "{origin}");
    }

    // A listener bound to all interfaces must never be produced.
    assert!(TcpTransport::bind("0.0.0.0:0").is_err());
    assert!(TcpTransport::bind("127.0.0.1:0").is_ok());

    let stats = server.stats();
    assert_eq!(stats.unauthorized, 2);
    assert_eq!(stats.forbidden_origins, 1);
    server.shutdown().expect("shutdown");
}

#[test]
fn transport_reports_protocol_mismatch_and_bad_requests() {
    let host = Arc::new(SnapshotHost::new());
    let server = TcpTransport::bind("127.0.0.1:0")
        .expect("bind")
        .serve(host)
        .expect("serve");
    let port = server.local_addr().port();
    let token = server.token().to_string();

    let bad_method = request(port, &token, "POST", "/api/tree", "");
    assert_eq!(bad_method.status, 405);

    let missing = get(port, &token, "/not-found");
    assert_eq!(missing.status, 404);
    assert!(missing.body.contains("not found"));

    let mismatch = request(
        port,
        &token,
        "GET",
        "/api/health",
        "X-Floom-Protocol: 2.0\r\n",
    );
    assert_eq!(mismatch.status, 426);
    assert!(mismatch.json()["error"].is_string());

    let malformed_version = request(
        port,
        &token,
        "GET",
        "/api/health",
        "X-Floom-Protocol: newest\r\n",
    );
    assert_eq!(malformed_version.status, 400);

    let malformed = raw_request(port, b"BROKEN\r\n\r\n");
    assert_eq!(malformed.status, 400);

    let oversized = raw_request(
        port,
        format!(
            "GET / HTTP/1.1\r\nHost: localhost\r\nX-Pad: {}\r\n\r\n",
            "x".repeat(20_000)
        )
        .as_bytes(),
    );
    assert_eq!(oversized.status, 431);

    let stats = server.stats();
    assert!(stats.protocol_errors >= 3, "{stats:?}");
    server.shutdown().expect("shutdown");
}

#[test]
fn slow_clients_are_bounded_and_do_not_block_the_session() {
    let host = Arc::new(SnapshotHost::new());
    let server = TcpTransport::bind("127.0.0.1:0")
        .expect("bind")
        .with_max_connections(1)
        .serve(host)
        .expect("serve");
    let port = server.local_addr().port();
    let token = server.token().to_string();

    let stalled = TcpStream::connect(("127.0.0.1", port)).unwrap();
    // Let the accept loop hand the stalled socket to its worker.
    let mut accepted = false;
    for _ in 0..100 {
        if server.stats().connections >= 1 {
            accepted = true;
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(accepted);
    thread::sleep(Duration::from_millis(50));

    let refused = get(port, &token, "/api/health");
    assert_eq!(refused.status, 503);
    assert!(refused.body.contains("too many"));

    let _ = stalled.shutdown(Shutdown::Both);
    let mut recovered = false;
    for _ in 0..100 {
        let response = get(port, &token, "/api/health");
        if response.status == 200 {
            recovered = true;
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        recovered,
        "the worker slot was not released after the slow client left"
    );
    assert!(server.stats().rejected >= 1);
    server.shutdown().expect("shutdown");
}
