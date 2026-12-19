// SPDX-License-Identifier: MIT
//! A dependency-free, loopback HTTP transport for the standalone devtools.
//!
//! The transport owns no runtime state. It serves one JSON refresh from a
//! [`HostAdapter`](crate::host::HostAdapter) and the embedded static frontend.
//! It is deliberately independent of the application window: an embedder can
//! run it in a thread while the host publishes snapshots, or tests can bind
//! `127.0.0.1:0` and drive it with a plain `TcpStream`.

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::host::HostAdapter;
use crate::web::WEB_APP_HTML;

const MAX_HEADER_BYTES: usize = 16 * 1024;

/// A bound but not yet serving HTTP transport.
pub struct TcpTransport {
    listener: TcpListener,
}

impl TcpTransport {
    /// Bind an address, typically `127.0.0.1:0` so the OS picks a free port.
    pub fn bind(addr: impl ToSocketAddrs) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;
        Ok(Self { listener })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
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
        let addr = self.listener.local_addr()?;
        let shutdown = Arc::new(AtomicBool::new(false));
        let stop = shutdown.clone();
        let thread = thread::Builder::new()
            .name("floom-devtools-http".into())
            .spawn(move || accept_loop(self.listener, adapter, stop))?;
        Ok(HttpServer {
            addr,
            shutdown,
            thread: Some(thread),
        })
    }
}

/// A running transport. Dropping it stops the accept loop and joins its thread.
pub struct HttpServer {
    addr: SocketAddr,
    shutdown: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl HttpServer {
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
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

fn accept_loop(listener: TcpListener, adapter: Arc<dyn HostAdapter>, shutdown: Arc<AtomicBool>) {
    while !shutdown.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, _addr)) => {
                let _ = handle_connection(stream, adapter.as_ref());
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
}

fn handle_connection(mut stream: TcpStream, adapter: &dyn HostAdapter) -> io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut request = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..read]);
        if request.windows(4).any(|window| window == b"\r\n\r\n") {
            break;
        }
        if request.len() >= MAX_HEADER_BYTES {
            return respond(
                &mut stream,
                431,
                "text/plain; charset=utf-8",
                b"request headers too large",
            );
        }
    }
    let head = String::from_utf8_lossy(&request);
    let mut requested = head.lines().next().unwrap_or_default().split_whitespace();
    let method = requested.next().unwrap_or_default();
    let target = requested.next().unwrap_or_default();
    let path = target.split('?').next().unwrap_or(target);
    if method != "GET" {
        return respond(
            &mut stream,
            405,
            "text/plain; charset=utf-8",
            b"method not allowed",
        );
    }

    match path {
        "/" | "/index.html" => respond(
            &mut stream,
            200,
            "text/html; charset=utf-8",
            WEB_APP_HTML.as_bytes(),
        ),
        "/api/snapshots" => {
            let body = adapter.snapshots().to_json();
            respond(
                &mut stream,
                200,
                "application/json; charset=utf-8",
                body.as_bytes(),
            )
        }
        "/api/tree" => respond_field(&mut stream, adapter, "tree"),
        "/api/styles" => respond_field(&mut stream, adapter, "styles"),
        "/api/layout" => respond_field(&mut stream, adapter, "layout"),
        "/api/scene" => respond_field(&mut stream, adapter, "scene"),
        "/api/performance" => respond_field(&mut stream, adapter, "performance"),
        "/api/console" => respond_field(&mut stream, adapter, "console"),
        "/api/screenshot" => respond_field(&mut stream, adapter, "screenshot"),
        "/api/health" => respond(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            br#"{"ok":true}"#,
        ),
        _ => respond(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            br#"{"error":"not found"}"#,
        ),
    }
}

fn respond_field(stream: &mut TcpStream, adapter: &dyn HostAdapter, key: &str) -> io::Result<()> {
    let all = adapter.snapshots().to_json();
    let value: serde_json::Value = serde_json::from_str(&all).unwrap_or(serde_json::Value::Null);
    let body = value
        .get(key)
        .map(serde_json::Value::to_string)
        .unwrap_or_else(|| "null".to_string());
    respond(
        stream,
        200,
        "application/json; charset=utf-8",
        body.as_bytes(),
    )
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &[u8]) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        404 => "Not Found",
        405 => "Method Not Allowed",
        431 => "Request Header Fields Too Large",
        _ => "Error",
    };
    let headers = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(headers.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}
