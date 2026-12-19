// SPDX-License-Identifier: MIT
//! A small standalone HTTP server for browsing the gallery. It serves the
//! catalog, rendered PNGs, and a three-column preview page from loopback only.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde_json::{Value, json};

use crate::catalog::{
    ControlKind, DesignSystemChoice, PreviewEnvironment, PreviewRenderer, PreviewValues, ThemeMode,
    catalog,
};
use crate::{GalleryError, PreviewHost};

const INDEX_HTML: &str = include_str!("gallery.html");

/// A running gallery HTTP server. Dropping it stops the accept thread.
pub struct GalleryServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl GalleryServer {
    /// Start serving on `127.0.0.1:port` (0 chooses a free port).
    pub fn start(port: u16) -> std::io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", port))?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = Arc::clone(&stop);
        let thread = thread::Builder::new()
            .name("floom-gallery-http".into())
            .spawn(move || {
                while !stop_thread.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => handle_connection(stream),
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(10));
                        }
                        Err(_) => thread::sleep(Duration::from_millis(20)),
                    }
                }
            })?;
        Ok(Self {
            addr,
            stop,
            thread: Some(thread),
        })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for GalleryServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// The catalog in the JSON shape the gallery page consumes.
pub fn catalog_json() -> String {
    let components: Vec<Value> = catalog()
        .iter()
        .map(|entry| {
            let controls: Vec<Value> = entry
                .controls
                .iter()
                .map(|control| {
                    let (kind, default, options) = match &control.kind {
                        ControlKind::Text { default } => ("text", default.clone(), Vec::new()),
                        ControlKind::Toggle { default } => {
                            ("toggle", default.to_string(), Vec::new())
                        }
                        ControlKind::Choice { options, default } => (
                            "choice",
                            options
                                .get(*default)
                                .map(|option| option.value.clone())
                                .unwrap_or_default(),
                            options.iter().map(|option| option.value.clone()).collect(),
                        ),
                    };
                    json!({
                        "key": control.key,
                        "label": control.label,
                        "kind": kind,
                        "default": default,
                        "options": options,
                    })
                })
                .collect();
            json!({
                "id": entry.id,
                "name": entry.name,
                "category": entry.category,
                "description": entry.description,
                "viewport": { "width": entry.viewport.width, "height": entry.viewport.height },
                "controls": controls,
                "source": entry.source,
                "api_docs": entry.api_docs,
            })
        })
        .collect();
    json!({
        "components": components,
        "themes": ThemeMode::ALL.iter().map(|theme| theme.id()).collect::<Vec<_>>(),
        "design_systems": DesignSystemChoice::ALL.iter().map(|ds| ds.id()).collect::<Vec<_>>(),
        "renderers": PreviewRenderer::ALL.iter().map(|renderer| renderer.id()).collect::<Vec<_>>(),
    })
    .to_string()
}

fn handle_connection(mut stream: TcpStream) {
    // macOS accepts from a non-blocking listener in non-blocking mode; a
    // non-blocking write_all stops at the socket buffer and drops the socket.
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let mut buffer = vec![0u8; 16 * 1024];
    let mut read = 0;
    while read < buffer.len() {
        match stream.read(&mut buffer[read..]) {
            Ok(0) => break,
            Ok(count) => {
                read += count;
                if buffer[..read]
                    .windows(4)
                    .any(|window| window == b"\r\n\r\n")
                {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let request = String::from_utf8_lossy(&buffer[..read]);
    let Some(request_line) = request.lines().next() else {
        let _ = respond(
            &mut stream,
            "400 Bad Request",
            "text/plain; charset=utf-8",
            &[],
            b"bad request",
        );
        return;
    };
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    if method != "GET" {
        let _ = respond(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain; charset=utf-8",
            &[],
            b"GET only",
        );
        return;
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    match path {
        "/" | "/index.html" => {
            let _ = respond(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                &[("Cache-Control", "no-store".to_string())],
                INDEX_HTML.as_bytes(),
            );
        }
        "/api/catalog" => {
            let body = catalog_json();
            let _ = respond(
                &mut stream,
                "200 OK",
                "application/json; charset=utf-8",
                &[("Cache-Control", "no-store".to_string())],
                body.as_bytes(),
            );
        }
        "/api/render" => handle_render(&mut stream, query),
        _ => {
            let _ = respond(
                &mut stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                &[],
                b"not found",
            );
        }
    }
}

fn handle_render(stream: &mut TcpStream, query: &str) {
    let pairs = parse_query(query);
    let mut id = None;
    let mut environment = PreviewEnvironment::default();
    let mut overrides = PreviewValues::new();
    for (key, value) in pairs {
        match key.as_str() {
            "id" => id = Some(value),
            "theme" => match ThemeMode::from_id(&value) {
                Some(theme) => environment.theme = theme,
                None => return bad_request(stream, &format!("unknown theme `{value}`")),
            },
            "design_system" | "ds" => match DesignSystemChoice::from_id(&value) {
                Some(ds) => environment.design_system = ds,
                None => return bad_request(stream, &format!("unknown design system `{value}`")),
            },
            "renderer" => match PreviewRenderer::from_id(&value) {
                Some(renderer) => environment.renderer = renderer,
                None => return bad_request(stream, &format!("unknown renderer `{value}`")),
            },
            "scale" => match value.parse::<f64>() {
                Ok(scale) => environment.scale = scale,
                Err(_) => return bad_request(stream, "scale must be a number"),
            },
            "deterministic" => match value.as_str() {
                "1" | "true" | "on" => environment.deterministic_fonts = true,
                "0" | "false" | "off" => environment.deterministic_fonts = false,
                _ => return bad_request(stream, "deterministic must be 1/0/true/false"),
            },
            _ => overrides.set(key, value),
        }
    }
    let Some(id) = id.filter(|id| !id.is_empty()) else {
        return bad_request(stream, "missing `id` query parameter");
    };
    let frame = match PreviewHost::render_with(&id, environment, &overrides) {
        Ok(frame) => frame,
        Err(error) => {
            let status = match error {
                GalleryError::UnknownComponent(_)
                | GalleryError::UnsupportedRenderer { .. }
                | GalleryError::InvalidScale(_)
                | GalleryError::InvalidProperty { .. } => "400 Bad Request",
                _ => "500 Internal Server Error",
            };
            let _ = respond(
                stream,
                status,
                "text/plain; charset=utf-8",
                &[],
                error.to_string().as_bytes(),
            );
            return;
        }
    };
    let Ok(png) = frame.png() else {
        let _ = respond(
            stream,
            "500 Internal Server Error",
            "text/plain; charset=utf-8",
            &[],
            b"PNG encode failed",
        );
        return;
    };
    let capabilities = format!(
        "shadows={}; filters={}; backdrop_filters={}; shaders={}",
        frame.capabilities.shadows,
        frame.capabilities.filters,
        frame.capabilities.backdrop_filters,
        frame.capabilities.shaders
    );
    let headers = [
        ("Cache-Control", "no-store".to_string()),
        ("X-Floom-Component", frame.id.clone()),
        ("X-Floom-Width", frame.width.to_string()),
        ("X-Floom-Height", frame.height.to_string()),
        ("X-Floom-Pixel-Hash", frame.pixel_hash.clone()),
        ("X-Floom-Scene-Hash", frame.scene.hash.clone()),
        ("X-Floom-Semantics-Hash", frame.semantics.hash.clone()),
        ("X-Floom-Capabilities", capabilities),
        (
            "X-Floom-Diagnostics",
            serde_json::to_string(&frame.diagnostics).unwrap_or_else(|_| "[]".to_string()),
        ),
    ];
    let _ = respond(stream, "200 OK", "image/png", &headers, &png);
}

fn bad_request(stream: &mut TcpStream, message: &str) {
    let body = format!("bad request: {message}\n");
    let _ = respond(
        stream,
        "400 Bad Request",
        "text/plain; charset=utf-8",
        &[],
        body.as_bytes(),
    );
}

fn respond(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    headers: &[(&str, String)],
    body: &[u8],
) -> std::io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (name, value) in headers {
        head.push_str(name);
        head.push_str(": ");
        head.push_str(value);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn parse_query(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode(key), percent_decode(value))
        })
        .collect()
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                if let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2])) {
                    out.push((high << 4) | low);
                    index += 3;
                } else {
                    out.push(bytes[index]);
                    index += 1;
                }
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
