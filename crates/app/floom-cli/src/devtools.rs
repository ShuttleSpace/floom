// SPDX-License-Identifier: MIT
//! `floom devtools`: connect to an app's standalone DevTools session.
//!
//! The transport lives in the app behind `FLOOM_DEVTOOLS`, so the CLI is a
//! dependency-free client: it checks the session, reports what the app
//! published, and can open the browser frontend.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Command;
use std::time::Duration;

const USAGE: &str = "\
USAGE: floom devtools [--at HOST:PORT | --url URL] [--token TOKEN] [--open]

  --at ADDR       session address, or the URL printed as `floom: devtools on ...`
  --url URL       authenticated session URL (same as --at URL)
  --token TOKEN   bearer token when --at names only HOST:PORT
  --open          open the authenticated frontend in the default browser
  --protocol VER  protocol version to request (default 1.0; for diagnostics)

Start the app with FLOOM_DEVTOOLS=1 to enable a loopback session. Normal apps
open no socket, and DevTools is not part of the default dependency graph.";

#[derive(Debug, Clone, PartialEq, Eq)]
struct Endpoint {
    host: String,
    port: u16,
    token: Option<String>,
    url: String,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut endpoint = None;
    let mut token = std::env::var("FLOOM_DEVTOOLS_TOKEN").ok();
    let mut open = false;
    let mut protocol = "1.0".to_string();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "help" | "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--at" | "--url" => {
                let value = iter.next().ok_or(format!("{arg} needs a value"))?;
                endpoint = Some(parse_endpoint(value)?);
            }
            "--token" => {
                token = Some(iter.next().ok_or("--token needs a value")?.clone());
            }
            "--protocol" => {
                protocol = iter.next().ok_or("--protocol needs a value")?.clone();
            }
            "--open" => open = true,
            other => return Err(format!("unknown devtools argument `{other}`\n\n{USAGE}")),
        }
    }

    if endpoint.is_none()
        && let Ok(url) = std::env::var("FLOOM_DEVTOOLS_URL")
    {
        endpoint = Some(parse_endpoint(url.trim())?);
    }
    let Some(mut endpoint) = endpoint else {
        return Err(format!(
            "no DevTools session named: pass --at URL from the app's `floom: devtools on ...` line\n\n{USAGE}"
        ));
    };
    if token.is_none() {
        token = endpoint.token.take();
    }
    let Some(token) = token else {
        return Err(format!(
            "the session URL has no token; pass --token with the value printed by the app\n\n{USAGE}"
        ));
    };
    endpoint.token = Some(token.clone());
    endpoint.url = format!("http://{}:{}/?token={token}", endpoint.host, endpoint.port);

    let response = get(&endpoint, "/api/snapshots", &token, &protocol)?;
    if response.status != 200 {
        return Err(explain_status(&response));
    }
    if let Some(server_protocol) = response.header("x-floom-protocol")
        && server_protocol.trim() != protocol
    {
        return Err(format!(
            "protocol mismatch: requested {protocol}, server {server_protocol}"
        ));
    }
    if !response.body.contains("\"protocol\"") {
        return Err(format!(
            "protocol error: the app answered without a protocol version: {}",
            response.body
        ));
    }
    println!(
        "devtools: session {} at {} (frame {}, protocol {})",
        response
            .header("x-floom-session")
            .unwrap_or("unknown")
            .trim(),
        endpoint.url,
        json_number(&response.body, "frame_id").unwrap_or(0),
        protocol
    );
    let fields = [
        "tree",
        "styles",
        "layout",
        "scene",
        "performance",
        "console",
        "screenshot",
    ];
    let published: Vec<&str> = fields
        .iter()
        .copied()
        .filter(|key| {
            let needle = format!("\"{key}\":");
            response
                .body
                .find(&needle)
                .is_some_and(|at| !response.body[at + needle.len()..].starts_with("null"))
        })
        .collect();
    println!(
        "snapshots: {}",
        if published.is_empty() {
            "none published yet".to_string()
        } else {
            published.join(", ")
        }
    );
    if open {
        open_browser(&endpoint.url)?;
        println!("opened the standalone DevTools frontend");
    }
    Ok(())
}

fn explain_status(response: &Response) -> String {
    let detail = json_string(&response.body, "error").unwrap_or_else(|| response.body.clone());
    match response.status {
        401 => format!("unauthorized: {detail}. Pass the token from the app's URL."),
        426 => format!("protocol mismatch: {detail}"),
        403 => format!("forbidden: {detail}"),
        404 => format!("no DevTools session at this address: {detail}"),
        status => format!("DevTools request failed with HTTP {status}: {detail}"),
    }
}

struct Response {
    status: u16,
    headers: String,
    body: String,
}

impl Response {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.trim()
                .eq_ignore_ascii_case(name)
                .then_some(value.trim())
        })
    }
}

fn get(endpoint: &Endpoint, path: &str, token: &str, protocol: &str) -> Result<Response, String> {
    let address = format!("{}:{}", endpoint.host, endpoint.port);
    let mut stream = TcpStream::connect(&address)
        .map_err(|err| format!("cannot reach the DevTools session at {address}: {err}"))?;
    let timeout = Some(Duration::from_secs(5));
    let _ = stream.set_read_timeout(timeout);
    let _ = stream.set_write_timeout(timeout);
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {address}\r\nAuthorization: Bearer {token}\r\nX-Floom-Protocol: {protocol}\r\nConnection: close\r\n\r\n"
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|err| format!("cannot send to {address}: {err}"))?;
    stream
        .flush()
        .map_err(|err| format!("cannot send to {address}: {err}"))?;
    let mut bytes = Vec::new();
    stream
        .read_to_end(&mut bytes)
        .map_err(|err| format!("cannot read from {address}: {err}"))?;
    parse_response(&bytes)
}

fn parse_response(bytes: &[u8]) -> Result<Response, String> {
    let split = bytes
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or("the DevTools session closed before sending HTTP headers")?;
    let headers = std::str::from_utf8(&bytes[..split])
        .map_err(|_| "the DevTools response headers are not UTF-8")?;
    let status = headers
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or("the DevTools session sent an invalid HTTP status line")?;
    let body = String::from_utf8_lossy(&bytes[split + 4..]).replace("\r\n", "\n");
    Ok(Response {
        status,
        headers: headers.to_string(),
        body,
    })
}

fn parse_endpoint(raw: &str) -> Result<Endpoint, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("the DevTools address is empty".into());
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };
    let rest = with_scheme
        .strip_prefix("http://")
        .ok_or("only http:// loopback DevTools sessions are supported")?;
    let (authority, query) = rest.split_once('?').unwrap_or((rest, ""));
    let authority = authority.split('/').next().unwrap_or(authority);
    let (host, port) = if let Some(after_bracket) = authority.strip_prefix('[') {
        let (host, tail) = after_bracket
            .split_once(']')
            .ok_or("the IPv6 DevTools address has no closing bracket")?;
        let port = tail
            .strip_prefix(':')
            .ok_or("the DevTools address has no port")?
            .parse::<u16>()
            .map_err(|_| "the DevTools port must be 1..65535")?;
        (host.to_string(), port)
    } else {
        let (host, port) = authority
            .rsplit_once(':')
            .ok_or("the DevTools address needs a port, e.g. 127.0.0.1:1234")?;
        let port = port
            .parse::<u16>()
            .map_err(|_| "the DevTools port must be 1..65535")?;
        (host.to_string(), port)
    };
    if !matches!(host.as_str(), "127.0.0.1" | "localhost" | "::1") {
        return Err(format!(
            "DevTools sessions are loopback only; `{host}` is not 127.0.0.1, localhost or ::1"
        ));
    }
    let token = query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == "token" && !value.is_empty()).then(|| value.to_string())
    });
    let display_host = if host == "::1" {
        "[::1]".to_string()
    } else {
        host.clone()
    };
    Ok(Endpoint {
        host,
        port,
        token,
        url: format!("http://{display_host}:{port}/"),
    })
}

fn open_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = Command::new("open");
        command.arg(url);
        command
    };
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", "", url]);
        command
    };
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let mut command = {
        let mut command = Command::new("xdg-open");
        command.arg(url);
        command
    };
    command
        .spawn()
        .map_err(|err| format!("could not open a browser for {url}: {err}"))?;
    Ok(())
}

fn json_number(body: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\":");
    let rest = &body[body.find(&needle)? + needle.len()..];
    let digits: String = rest
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

fn json_string(body: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":\"");
    let rest = &body[body.find(&needle)? + needle.len()..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    fn serve_once(response: String) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind probe");
        let address = listener.local_addr().expect("address");
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept probe");
            let mut request = [0u8; 1024];
            let _ = stream.read(&mut request);
            stream
                .write_all(response.as_bytes())
                .expect("write probe response");
        });
        (address.to_string(), handle)
    }

    #[test]
    fn parses_the_authenticated_url_printed_by_the_app() {
        let endpoint =
            parse_endpoint("http://127.0.0.1:41234/?token=deadbeef").expect("printed URL");
        assert_eq!(endpoint.host, "127.0.0.1");
        assert_eq!(endpoint.port, 41234);
        assert_eq!(endpoint.token.as_deref(), Some("deadbeef"));
        assert!(parse_endpoint("https://127.0.0.1:1/?token=x").is_err());
        assert!(parse_endpoint("http://example.com:1/?token=x").is_err());
    }

    #[test]
    fn incompatible_protocol_says_so_instead_of_printing_data() {
        let body = r#"{"error":"protocol major mismatch: reader is 1.0, snapshot is 2.0"}"#;
        let raw = format!(
            "HTTP/1.1 426 Upgrade Required\r\nX-Floom-Protocol: 1.0\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let (address, handle) = serve_once(raw);
        let endpoint = parse_endpoint(&address).expect("endpoint");
        let response = get(&endpoint, "/api/snapshots", "token", "2.0").expect("response");
        assert_eq!(response.status, 426);
        let message = explain_status(&response);
        assert!(message.contains("protocol mismatch"), "got: {message}");
        assert!(message.contains("snapshot is 2.0"), "got: {message}");
        handle.join().expect("probe thread");
    }

    #[test]
    fn healthy_session_reports_its_published_snapshots() {
        let body = r#"{"protocol":{"major":1,"minor":0},"frame_id":7,"tree":{"version":{"major":1,"minor":0},"nodes":[]},"styles":null}"#;
        let raw = format!(
            "HTTP/1.1 200 OK\r\nX-Floom-Protocol: 1.0\r\nX-Floom-Session: abc\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let (address, handle) = serve_once(raw);
        let endpoint = parse_endpoint(&address).expect("endpoint");
        let response = get(&endpoint, "/api/snapshots", "token", "1.0").expect("response");
        assert_eq!(response.status, 200);
        assert_eq!(response.header("x-floom-session"), Some("abc"));
        assert_eq!(json_number(&response.body, "frame_id"), Some(7));
        assert!(response.body.contains("\"tree\""));
        handle.join().expect("probe thread");
    }
}
