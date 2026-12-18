//! The command channel: a driven app answers on a loopback port.
//!
//! A host that wants to be drivable does three things and nothing else: bind a
//! [`Server`] when it is asked to, poll it once per loop iteration, and hand
//! each [`Request`] to [`serve`]. The vocabulary itself lives in
//! [`crate::drive`], so no host invents its own.
//!
//! The wire is one line in, several lines out, terminated by a line holding a
//! single `.` — the shape of SMTP and of anything a person can type into `nc`.
//! It is deliberately not JSON: a driver's output is read by agents and quoted
//! into ledgers, and `button|Increment|0,0,78,22|activate` is legible in both.
//!
//! A TCP port rather than a unix socket, because the desktop host also runs on
//! Windows and a channel that only exists on one of its platforms is not the one
//! vocabulary. `127.0.0.1:0` picks a free port and reports it, so tests and
//! throwaway runs never collide.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};

use floom_platform::{KeyCode, Platform, PlatformEvent};
use floom_renderer::Presenter;
use floom_types::{Modifiers, Point, WindowId};

use super::Driver;
use crate::AppRunner;

/// One parsed command.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    Tree,
    State,
    Tap(Point),
    TapLabel(String),
    Type(String),
    Key(KeyCode, Modifiers),
    Settle(usize),
    /// Read the logical animation clock (None), or advance it by seconds.
    Clock(Option<f64>),
    /// Frame count and last-frame timings from the runner.
    Perf,
    /// A press from an assistive client: the semantic element, not a point.
    Press(String),
    /// Read the desktop clipboard.
    ClipboardGet,
    /// What the platform says is covered by system chrome.
    Insets,
    /// Write the last presented frame to a file.
    Screenshot(String),
    /// Which build is answering: its executable's modification time.
    Receipt,
    /// Replace the desktop clipboard.
    ClipboardSet(String),
    /// Anything the driver does not know, echoed back so a typo is visible.
    Unknown(String),
}

impl Request {
    /// Parses one line of the wire.
    pub fn parse(line: &str) -> Self {
        // Only the line terminator is noise: `type` carries text verbatim, and a
        // leading or trailing space is a character a person can type. Trimming
        // here is what made `type " world"` arrive as `world`.
        let line = line.strip_suffix('\n').unwrap_or(line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        // Exactly one separator character is dropped: what follows it belongs
        // to the operation, spaces and all.
        let (op, rest) = match line.find(char::is_whitespace) {
            Some(split) => (&line[..split], &line[split + 1..]),
            None => (line, ""),
        };
        match op {
            "tree" => Self::Tree,
            "state" => Self::State,
            "type" => Self::Type(rest.to_string()),
            "settle" => Self::Settle(rest.trim().parse().unwrap_or(8)),
            "clock" if rest.trim().is_empty() => Self::Clock(None),
            "clock" => match rest.trim().parse::<f64>() {
                Ok(seconds) if seconds.is_finite() && seconds >= 0.0 => Self::Clock(Some(seconds)),
                _ => Self::Unknown(line.to_string()),
            },
            "perf" if rest.trim().is_empty() => Self::Perf,
            "tap" => match rest.trim().split_once(char::is_whitespace) {
                Some((x, y)) => match (x.parse(), y.trim().parse()) {
                    (Ok(x), Ok(y)) => Self::Tap(Point::new(x, y)),
                    _ => Self::Unknown(line.to_string()),
                },
                None => Self::Unknown(line.to_string()),
            },
            "tap-label" => Self::TapLabel(rest.trim().to_string()),
            "press" => Self::Press(rest.trim().to_string()),
            "screenshot" if !rest.trim().is_empty() => Self::Screenshot(rest.trim().to_string()),
            "receipt" => Self::Receipt,
            "clipboard" if rest.trim().is_empty() || rest.trim() == "get" => Self::ClipboardGet,
            "insets" => Self::Insets,
            "clipboard" => match rest.strip_prefix("set ") {
                Some(text) => Self::ClipboardSet(text.to_string()),
                None => Self::Unknown(line.to_string()),
            },
            "key" => parse_key(rest).unwrap_or_else(|| Self::Unknown(line.to_string())),
            _ => Self::Unknown(line.to_string()),
        }
    }
}

fn parse_key(text: &str) -> Option<Request> {
    let (name, modifier) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let modifiers = match modifier.trim() {
        "" => Modifiers::NONE,
        "shift" => Modifiers::SHIFT,
        other => return Some(Request::Unknown(format!("unknown modifier {other}"))),
    };
    let code = match name {
        "tab" => KeyCode::TAB,
        "enter" | "return" => KeyCode::ENTER,
        "escape" => KeyCode::ESCAPE,
        "backspace" => KeyCode::BACKSPACE,
        "space" => KeyCode::SPACE,
        "arrow-up" => KeyCode::ARROW_UP,
        "arrow-down" => KeyCode::ARROW_DOWN,
        "arrow-left" => KeyCode::ARROW_LEFT,
        "arrow-right" => KeyCode::ARROW_RIGHT,
        other => {
            let mut chars = other.chars();
            let (Some(ch), None) = (chars.next(), chars.next()) else {
                return Some(Request::Unknown(format!("unknown key {other}")));
            };
            KeyCode::from_char(ch)
        }
    };
    Some(Request::Key(code, modifiers))
}

/// Takes every request that has arrived and answers it.
///
/// Every host calls this once per loop iteration: the desktop loop from
/// `about_to_wait`, the UIKit pump, the Android and OpenHarmony pumps. Keeping
/// it here is what stops four hosts from growing four answer paths.
///
/// Returns how many requests were answered, so a loop that had to answer one
/// can be sure it painted afterwards.
pub fn answer<R: Presenter, P: Platform>(
    server: &mut Server,
    runner: &mut crate::AppRunner<R>,
    platform: &mut P,
    window: WindowId,
) -> usize {
    server.poll();
    let mut answered = 0;
    while let Some((client, request)) = server.next_request() {
        let reply = serve(runner, platform, window, &request);
        server.reply(client, &reply);
        answered += 1;
    }
    server.reap();
    answered
}

/// Runs one request against a live app and returns the lines to answer with.
pub fn serve<R: Presenter, P: Platform>(
    runner: &mut AppRunner<R>,
    platform: &mut P,
    window: WindowId,
    request: &Request,
) -> Vec<String> {
    let mut driver = Driver::new(runner, platform, window);
    match request {
        Request::Tree => driver
            .tree()
            .iter()
            .map(|node| {
                format!(
                    "{}|{}|{}|{}|{},{},{},{}|{}",
                    node.index,
                    node.role,
                    node.label,
                    node.value,
                    node.rect.x0,
                    node.rect.y0,
                    node.rect.x1,
                    node.rect.y1,
                    node.actions.join(",")
                )
            })
            .collect(),
        Request::State => {
            let state = driver.state();
            vec![format!(
                "focused={:?} nodes={} keyboard_nav={} native_text={} native_slot={:?}",
                state.focused,
                state.nodes,
                state.keyboard_navigation,
                state.native_text,
                state.native_slot
            )]
        }
        Request::Tap(at) => vec![format!("tapped={}", driver.tap(*at))],
        Request::TapLabel(label) => vec![format!("tapped={}", driver.tap_label(label))],
        Request::Type(text) => vec![format!("typed={}", driver.type_text(text))],
        Request::Key(code, modifiers) => {
            vec![format!("pressed={}", driver.key_with(*code, *modifiers))]
        }
        Request::Settle(limit) => vec![format!("frames={}", driver.settle(*limit))],
        Request::Clock(None) => vec![format!("clock={:.3}", driver.clock_now())],
        Request::Clock(Some(seconds)) => vec![format!("clock={:.3}", driver.clock(*seconds))],
        Request::Perf => {
            let perf = driver.perf();
            let ms = |value: Option<f64>| {
                value.map_or_else(|| "none".to_string(), |ms| format!("{ms:.3}"))
            };
            vec![format!(
                "frames={} frame_ms={} paint_ms={}",
                perf.frames,
                ms(perf.frame_ms),
                ms(perf.paint_ms)
            )]
        }
        Request::Press(label) => vec![format!("pressed={}", driver.press(label))],
        Request::Receipt => vec![receipt_line()],
        Request::Screenshot(path) => vec![match driver.screenshot(path) {
            Some((width, height)) => format!("shot={width}x{height} path={path}"),
            None => "shot=none".to_string(),
        }],
        Request::ClipboardGet => vec![match driver.clipboard_get() {
            Some(text) => format!("clipboard={text:?}"),
            None => "clipboard=none".to_string(),
        }],
        Request::ClipboardSet(text) => vec![format!("set={}", driver.clipboard_set(text))],
        Request::Insets => {
            let insets = driver.insets();
            // Named fields rather than four numbers: a reader has to be able to
            // tell top from bottom without counting.
            vec![format!(
                "insets=top {} right {} bottom {} left {}",
                insets.top, insets.right, insets.bottom, insets.left
            )]
        }
        Request::Unknown(line) => vec![format!("unknown={line}")],
    }
}

/// The running executable's identity, enough for a driver to tell whether the
/// app it is talking to predates the source it is about (`floom verify`'s
/// `fresh-build` check). Nanoseconds so a same-second edit cannot look fresh.
///
/// It answers the *binary's* mtime, not the newest compiled source: Cargo only
/// relinks when it decides to, so the comparison is done where the source tree
/// is known — beside the CLI, not inside the app.
fn receipt_line() -> String {
    let Ok(exe) = std::env::current_exe() else {
        return "receipt=none".to_string();
    };
    let Ok(meta) = std::fs::metadata(&exe) else {
        return "receipt=none".to_string();
    };
    let Ok(modified) = meta.modified() else {
        return "receipt=none".to_string();
    };
    let nanos = modified
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!(
        "receipt=mtime_ns={nanos} exe={} bytes={}",
        exe.display(),
        meta.len()
    )
}

struct Client {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    seen: usize,
}

/// The listening end of the command channel.
pub struct Server {
    listener: TcpListener,
    at: SocketAddr,
    clients: Vec<Client>,
    ready: VecDeque<(usize, Request)>,
}

impl Server {
    /// Binds `at` (`host:port`; port `0` asks the OS for a free one).
    pub fn bind(at: impl AsRef<str>) -> std::io::Result<Self> {
        let listener = TcpListener::bind(at.as_ref())?;
        listener.set_nonblocking(true)?;
        let at = listener.local_addr()?;
        Ok(Self {
            listener,
            at,
            clients: Vec::new(),
            ready: VecDeque::new(),
        })
    }

    /// The address a client connects to, with the port the OS chose.
    pub fn at(&self) -> SocketAddr {
        self.at
    }

    /// Takes whatever has arrived, without blocking.
    ///
    /// Called once per loop iteration: a driven run must not cost the app a
    /// thread of its own, and a request that arrives between frames is handled
    /// on the next one.
    pub fn poll(&mut self) {
        while let Ok((stream, _)) = self.listener.accept() {
            let _ = stream.set_nonblocking(true);
            let Ok(writer) = stream.try_clone() else {
                continue;
            };
            self.clients.push(Client {
                reader: BufReader::new(stream),
                writer,
                seen: 0,
            });
        }
        for index in 0..self.clients.len() {
            let mut line = String::new();
            loop {
                line.clear();
                match self.clients[index].reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if line.trim().is_empty() {
                            continue;
                        }
                        let request = Request::parse(&line);
                        self.ready.push_back((index, request));
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => break,
                }
            }
        }
    }

    /// The next request and the client to answer.
    pub fn next_request(&mut self) -> Option<(usize, Request)> {
        self.ready.pop_front()
    }

    /// Answers `client` with `lines`, terminated by a lone `.`.
    ///
    /// A closed client is dropped here rather than reported: a driver that
    /// disconnects mid-run is a driver that stopped, not an app failure.
    pub fn reply(&mut self, client: usize, lines: &[String]) {
        let Some(entry) = self.clients.get_mut(client) else {
            return;
        };
        let mut text = String::new();
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
        text.push_str(".\n");
        if entry.writer.write_all(text.as_bytes()).is_err() {
            entry.seen = usize::MAX;
        }
        let _ = entry.writer.flush();
    }

    /// Requests still waiting to be answered.
    pub fn pending(&self) -> usize {
        self.ready.len()
    }

    /// Forgets clients whose peer went away.
    pub fn reap(&mut self) {
        self.clients.retain(|client| client.seen != usize::MAX);
    }
}

/// A key press synthesised by a driver, for hosts that need to say which
/// modifier was held.
pub fn key_with(code: KeyCode, modifiers: Modifiers) -> PlatformEvent {
    PlatformEvent::Key {
        window: WindowId::default(),
        code,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_is_one_word_on_the_wire() {
        assert_eq!(Request::parse("receipt\n"), Request::Receipt);
        assert_eq!(Request::parse("receipt"), Request::Receipt);
        assert!(
            receipt_line().starts_with("receipt=mtime_ns="),
            "the running test binary must have a readable mtime: {}",
            receipt_line()
        );
    }
}
