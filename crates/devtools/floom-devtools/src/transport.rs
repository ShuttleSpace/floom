// SPDX-License-Identifier: MIT
//! A loopback-only HTTP transport for the standalone devtools.
//!
//! The transport owns no runtime state. It serves one JSON refresh from a
//! [`HostAdapter`](crate::host::HostAdapter) and the embedded static frontend.
//! Every request needs the per-session bearer token, cross-origin browser
//! requests are refused, and a bounded number of connections keeps a slow
//! client from pinning the accept loop or growing memory without limit.

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use floom_inspector::ProtocolVersion;

use crate::host::HostAdapter;
use crate::web::WEB_APP_HTML;

const MAX_HEADER_BYTES: usize = 16 * 1024;
/// Concurrent request workers. A stalled client occupies one slot for at most
/// the read/write timeouts; further clients get 503 instead of spawning work.
const DEFAULT_MAX_CONNECTIONS: usize = 8;

/// Counters recorded by one transport. They make disconnects, refused clients
/// and protocol errors observable without logging every poll.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TransportStats {
    pub connections: u64,
    pub requests: u64,
    pub rejected: u64,
    pub unauthorized: u64,
    pub forbidden_origins: u64,
    pub protocol_errors: u64,
    pub io_errors: u64,
}

#[derive(Debug, Default)]
struct Counters {
    connections: AtomicU64,
    requests: AtomicU64,
    rejected: AtomicU64,
    unauthorized: AtomicU64,
    forbidden_origins: AtomicU64,
    protocol_errors: AtomicU64,
    io_errors: AtomicU64,
}

impl Counters {
    fn snapshot(&self) -> TransportStats {
        TransportStats {
            connections: self.connections.load(Ordering::Relaxed),
            requests: self.requests.load(Ordering::Relaxed),
            rejected: self.rejected.load(Ordering::Relaxed),
            unauthorized: self.unauthorized.load(Ordering::Relaxed),
            forbidden_origins: self.forbidden_origins.load(Ordering::Relaxed),
            protocol_errors: self.protocol_errors.load(Ordering::Relaxed),
            io_errors: self.io_errors.load(Ordering::Relaxed),
        }
    }
}

#[derive(Clone)]
struct Session {
    token: String,
    session_id: String,
    addr: SocketAddr,
}

/// A bound but not yet serving HTTP transport.
pub struct TcpTransport {
    listener: TcpListener,
    session: Session,
    max_connections: usize,
}

fn random_hex(bytes: usize) -> io::Result<String> {
    let mut buffer = vec![0u8; bytes];
    getrandom::fill(&mut buffer).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(buffer.iter().map(|byte| format!("{byte:02x}")).collect())
}

impl TcpTransport {
    /// Bind an address, typically `127.0.0.1:0` so the OS picks a free port.
    /// A fresh bearer token and session id are generated for this bound
    /// transport; neither is reused by another session.
    pub fn bind(addr: impl ToSocketAddrs) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        // A devtools endpoint is never exposed beyond loopback, even when the
        // caller asks for 0.0.0.0 or a LAN address.
        if !addr.ip().is_loopback() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the standalone devtools transport binds loopback addresses only",
            ));
        }
        let session = Session {
            token: random_hex(16)?,
            session_id: random_hex(8)?,
            addr,
        };
        Ok(Self {
            listener,
            session,
            max_connections: DEFAULT_MAX_CONNECTIONS,
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    pub fn token(&self) -> &str {
        &self.session.token
    }

    pub fn session_id(&self) -> &str {
        &self.session.session_id
    }

    /// The loopback URL including the bearer token needed to open the page.
    pub fn url(&self) -> String {
        format!("http://{}/?token={}", self.session.addr, self.session.token)
    }

    /// Cap simultaneous request workers. Zero is clamped to one.
    pub fn with_max_connections(mut self, max: usize) -> Self {
        self.max_connections = max.max(1);
        self
    }

    /// Serve the adapter on a background thread.
    pub fn serve<A>(self, adapter: Arc<A>) -> io::Result<HttpServer>
    where
        A: HostAdapter + 'static,
    {
        self.serve_dyn(adapter)
    }

    /// Serve a type-erased adapter.
    pub fn serve_dyn(self, adapter: Arc<dyn HostAdapter>) -> io::Result<HttpServer> {
        let addr = self.session.addr;
        let token = self.session.token.clone();
        let session_id = self.session.session_id.clone();
        let shutdown = Arc::new(AtomicBool::new(false));
        let stop = shutdown.clone();
        let active = Arc::new(AtomicUsize::new(0));
        let counters = Arc::new(Counters::default());
        let worker_counters = Arc::clone(&counters);
        let session = self.session.clone();
        let max_connections = self.max_connections;
        let thread = thread::Builder::new()
            .name("floom-devtools-http".into())
            .spawn(move || {
                accept_loop(
                    self.listener,
                    adapter,
                    stop,
                    active,
                    session,
                    max_connections,
                    worker_counters,
                )
            })?;
        Ok(HttpServer {
            addr,
            token,
            session_id,
            shutdown,
            thread: Some(thread),
            counters,
        })
    }
}

/// A running transport. Dropping it stops the accept loop and joins its thread.
pub struct HttpServer {
    addr: SocketAddr,
    token: String,
    session_id: String,
    shutdown: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    counters: Arc<Counters>,
}

impl HttpServer {
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// The base loopback URL without credentials.
    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// The loopback URL including the per-session token.
    pub fn authenticated_url(&self) -> String {
        format!("http://{}/?token={}", self.addr, self.token)
    }

    pub fn stats(&self) -> TransportStats {
        self.counters.snapshot()
    }

    /// Stop accepting connections and wait for the accept loop to exit.
    pub fn shutdown(mut self) -> io::Result<()> {
        self.stop()
    }

    fn stop(&mut self) -> io::Result<()> {
        self.shutdown.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            thread
                .join()
                .map_err(|_| io::Error::other("devtools transport thread panicked"))?;
        }
        Ok(())
    }
}

impl Drop for HttpServer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn accept_loop(
    listener: TcpListener,
    adapter: Arc<dyn HostAdapter>,
    shutdown: Arc<AtomicBool>,
    active: Arc<AtomicUsize>,
    session: Session,
    max_connections: usize,
    counters: Arc<Counters>,
) {
    while !shutdown.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((mut stream, _addr)) => {
                // Some platforms let an accepted socket inherit the listener's
                // nonblocking mode; request workers need blocking timeouts.
                let _ = stream.set_nonblocking(false);
                counters.connections.fetch_add(1, Ordering::Relaxed);
                if active.load(Ordering::Acquire) >= max_connections {
                    counters.rejected.fetch_add(1, Ordering::Relaxed);
                    let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
                    let _ = respond(
                        &mut stream,
                        &session,
                        503,
                        "application/json; charset=utf-8",
                        br#"{"error":"too many concurrent devtools connections"}"#,
                    );
                    let _ = stream.shutdown(std::net::Shutdown::Write);
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
                    let mut drain = [0u8; 1024];
                    while stream.read(&mut drain).unwrap_or(0) > 0 {}
                    continue;
                }
                active.fetch_add(1, Ordering::AcqRel);
                let worker_adapter = Arc::clone(&adapter);
                let worker_session = session.clone();
                let worker_counters = Arc::clone(&counters);
                let worker_active = Arc::clone(&active);
                let spawned = thread::Builder::new()
                    .name("floom-devtools-client".into())
                    .spawn(move || {
                        if handle_connection(
                            stream,
                            worker_adapter.as_ref(),
                            &worker_session,
                            &worker_counters,
                        )
                        .is_err()
                        {
                            worker_counters.io_errors.fetch_add(1, Ordering::Relaxed);
                        }
                        worker_active.fetch_sub(1, Ordering::AcqRel);
                    });
                if spawned.is_err() {
                    active.fetch_sub(1, Ordering::AcqRel);
                    counters.io_errors.fetch_add(1, Ordering::Relaxed);
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
}

struct Request {
    method: String,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
}

fn parse_request(request: &[u8]) -> Result<Request, (u16, String)> {
    let text = std::str::from_utf8(request).map_err(|_| (400, "request is not UTF-8".into()))?;
    let mut lines = text.split("\r\n");
    let mut parts = lines.next().unwrap_or_default().split_whitespace();
    let method = parts.next().ok_or((400, "missing method".into()))?;
    let target = parts.next().ok_or((400, "missing target".into()))?;
    let (path, query_text) = target.split_once('?').unwrap_or((target, ""));
    let mut query = HashMap::new();
    for pair in query_text.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        query.insert(percent_decode(key), percent_decode(value));
    }
    let mut headers = HashMap::new();
    for line in lines {
        if line.is_empty() {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err((400, "malformed header".into()));
        };
        headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
    }
    Ok(Request {
        method: method.to_string(),
        path: path.to_string(),
        query,
        headers,
    })
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hi = (bytes[index + 1] as char).to_digit(16);
            let lo = (bytes[index + 2] as char).to_digit(16);
            if let (Some(hi), Some(lo)) = (hi, lo) {
                out.push((hi * 16 + lo) as u8);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn token_matches(provided: &str, expected: &str) -> bool {
    let provided = provided.as_bytes();
    let expected = expected.as_bytes();
    if provided.len() != expected.len() {
        return false;
    }
    let mut difference = 0u8;
    for (left, right) in provided.iter().zip(expected.iter()) {
        difference |= left ^ right;
    }
    difference == 0
}

fn authorized(request: &Request, token: &str) -> bool {
    let query_token = request.query.get("token").map(String::as_str);
    if query_token.is_some_and(|value| token_matches(value, token)) {
        return true;
    }
    request
        .headers
        .get("authorization")
        .and_then(|value| value.strip_prefix("Bearer "))
        .is_some_and(|value| token_matches(value.trim(), token))
}

fn origin_allowed(origin: &str, addr: &SocketAddr) -> bool {
    origin == format!("http://{addr}")
        || origin == format!("http://127.0.0.1:{}", addr.port())
        || origin == format!("http://localhost:{}", addr.port())
}

fn handle_connection(
    mut stream: TcpStream,
    adapter: &dyn HostAdapter,
    session: &Session,
    counters: &Counters,
) -> io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut request_bytes = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        request_bytes.extend_from_slice(&chunk[..read]);
        if request_bytes.windows(4).any(|window| window == b"\r\n\r\n") {
            break;
        }
        if request_bytes.len() >= MAX_HEADER_BYTES {
            let response = respond(
                &mut stream,
                session,
                431,
                "application/json; charset=utf-8",
                br#"{"error":"request headers too large"}"#,
            );
            // Drain what the peer already sent so closing the socket yields the
            // 431 response instead of a TCP reset on platforms that send one
            // when unread bytes remain.
            let _ = stream.shutdown(std::net::Shutdown::Write);
            let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
            let mut drain = [0u8; 4096];
            while stream.read(&mut drain).unwrap_or(0) > 0 {}
            return response;
        }
    }
    counters.requests.fetch_add(1, Ordering::Relaxed);
    let request = match parse_request(&request_bytes) {
        Ok(request) => request,
        Err((status, message)) => {
            counters.protocol_errors.fetch_add(1, Ordering::Relaxed);
            return respond_json_error(&mut stream, session, status, &message);
        }
    };
    if let Some(origin) = request.headers.get("origin")
        && !origin_allowed(origin, &session.addr)
    {
        counters.forbidden_origins.fetch_add(1, Ordering::Relaxed);
        return respond_json_error(
            &mut stream,
            session,
            403,
            "origin is not this loopback session",
        );
    }
    if !authorized(&request, &session.token) {
        counters.unauthorized.fetch_add(1, Ordering::Relaxed);
        return respond(
            &mut stream,
            session,
            401,
            "application/json; charset=utf-8",
            br#"{"error":"a valid session token is required"}"#,
        );
    }
    let requested_version = match request.headers.get("x-floom-protocol") {
        Some(value) => match parse_version(value) {
            Some(version) => Some(version),
            None => {
                counters.protocol_errors.fetch_add(1, Ordering::Relaxed);
                return respond_json_error(
                    &mut stream,
                    session,
                    400,
                    "invalid X-Floom-Protocol header",
                );
            }
        },
        None => None,
    };
    if let Some(client) = requested_version
        && let Err(message) = ProtocolVersion::current().accepts_err(client)
    {
        counters.protocol_errors.fetch_add(1, Ordering::Relaxed);
        return respond_json_error(&mut stream, session, 426, &message);
    }
    if request.method != "GET" {
        return respond(
            &mut stream,
            session,
            405,
            "application/json; charset=utf-8",
            br#"{"error":"the standalone transport is read-only: use GET"}"#,
        );
    }

    match request.path.as_str() {
        "/" | "/index.html" => respond(
            &mut stream,
            session,
            200,
            "text/html; charset=utf-8",
            WEB_APP_HTML.as_bytes(),
        ),
        "/api/session" => {
            let body = serde_json::json!({
                "session_id": session.session_id,
                "protocol": ProtocolVersion::current(),
                "read_only": true,
            })
            .to_string();
            respond(
                &mut stream,
                session,
                200,
                "application/json; charset=utf-8",
                body.as_bytes(),
            )
        }
        "/api/snapshots" => {
            let since = match request.query.get("since") {
                Some(raw) => match raw.parse::<u64>() {
                    Ok(frame) => Some(frame),
                    Err(_) => {
                        counters.protocol_errors.fetch_add(1, Ordering::Relaxed);
                        return respond_json_error(
                            &mut stream,
                            session,
                            400,
                            "since must be a non-negative frame id",
                        );
                    }
                },
                None => None,
            };
            let body = snapshot_envelope(adapter, session, since);
            respond(
                &mut stream,
                session,
                200,
                "application/json; charset=utf-8",
                body.as_bytes(),
            )
        }
        "/api/tree" | "/api/styles" | "/api/layout" | "/api/scene" | "/api/performance"
        | "/api/console" | "/api/screenshot" => {
            let key = request.path.trim_start_matches("/api/");
            let value = serde_json::from_str::<serde_json::Value>(&adapter.snapshots().to_json())
                .unwrap_or(serde_json::Value::Null);
            let body = value
                .get(key)
                .map(serde_json::Value::to_string)
                .unwrap_or_else(|| "null".to_string());
            respond(
                &mut stream,
                session,
                200,
                "application/json; charset=utf-8",
                body.as_bytes(),
            )
        }
        "/api/health" => respond(
            &mut stream,
            session,
            200,
            "application/json; charset=utf-8",
            br#"{"ok":true}"#,
        ),
        _ => respond(
            &mut stream,
            session,
            404,
            "application/json; charset=utf-8",
            br#"{"error":"not found"}"#,
        ),
    }
}

fn parse_version(value: &str) -> Option<ProtocolVersion> {
    let (major, minor) = value.trim().split_once('.')?;
    Some(ProtocolVersion::new(
        major.parse().ok()?,
        minor.parse().ok()?,
    ))
}

fn snapshot_envelope(adapter: &dyn HostAdapter, session: &Session, since: Option<u64>) -> String {
    let mut value = serde_json::from_str::<serde_json::Value>(&adapter.snapshots().to_json())
        .unwrap_or_else(|_| serde_json::json!({}));
    if let Some(object) = value.as_object_mut() {
        if let Some(since) = since
            && let Some(changed) = adapter.changed_since(since)
        {
            for field in SNAPSHOT_KEYS {
                if !changed.contains(&field) {
                    object.remove(field);
                }
            }
            object.insert("incremental".into(), serde_json::json!(true));
            object.insert("changed".into(), serde_json::json!(changed));
            if changed.is_empty() {
                object.insert("unchanged".into(), serde_json::json!(true));
            }
        }
        object.insert(
            "protocol".into(),
            serde_json::to_value(ProtocolVersion::current()).unwrap_or(serde_json::Value::Null),
        );
        object.insert("session_id".into(), serde_json::json!(session.session_id));
        object.insert("frame_id".into(), serde_json::json!(adapter.frame_id()));
        object.insert(
            "timestamp_ns".into(),
            serde_json::json!(adapter.timestamp_ns()),
        );
    }
    value.to_string()
}

const SNAPSHOT_KEYS: [&str; 7] = [
    "tree",
    "styles",
    "layout",
    "scene",
    "performance",
    "console",
    "screenshot",
];

fn respond_json_error(
    stream: &mut TcpStream,
    session: &Session,
    status: u16,
    message: &str,
) -> io::Result<()> {
    let body = serde_json::json!({ "error": message }).to_string();
    respond(
        stream,
        session,
        status,
        "application/json; charset=utf-8",
        body.as_bytes(),
    )
}

fn respond(
    stream: &mut TcpStream,
    session: &Session,
    status: u16,
    content_type: &str,
    body: &[u8],
) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        426 => "Upgrade Required",
        431 => "Request Header Fields Too Large",
        503 => "Service Unavailable",
        _ => "Error",
    };
    let authenticate = if status == 401 {
        "WWW-Authenticate: Bearer\r\n"
    } else {
        ""
    };
    let headers = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nX-Frame-Options: DENY\r\nCross-Origin-Resource-Policy: same-origin\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data:; connect-src 'self'\r\n{authenticate}X-Floom-Protocol: {}\r\nX-Floom-Session: {}\r\nConnection: close\r\n\r\n",
        body.len(),
        ProtocolVersion::current(),
        session.session_id,
    );
    stream.write_all(headers.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}
