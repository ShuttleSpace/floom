// SPDX-License-Identifier: MIT
//! `floom verify --host <host>`: run the app for real and check what it showed.
//!
//! `floom verify` on its own runs the app's own `cargo fmt` / `cargo check` /
//! `cargo test`. Those answer "does the source hold together". They do not answer
//! "does this app, on a host, present a frame and a named control tree" — an app
//! can pass every test and still come up blank. So this phase launches the app
//! with the drive channel on, asks it the questions a user's eyes would, and
//! writes the answers to `verify-report.json` in the command artifact directory.
//!
//! Copied from Expo Exact's `verify` (see `docs/competitors/expo-exact.md` §4):
//! one command, one exit code, and every check named with what it proves.
//!
//! Only the host the machine is running on is driven today. Other hosts need a
//! device loop (`docs/testing/manual-checks.md`) or the platform's own packaging
//! step; `--host` refuses them by name rather than pretending.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// One named check and its outcome. `ok == None` never happens: a check that
/// could not run is a failure with the reason in `detail`.
pub struct Check {
    pub name: &'static str,
    pub ok: bool,
    pub detail: String,
}

/// What one host verification found, as written to `verify-report.json`.
pub struct Report {
    pub host: String,
    pub commit: String,
    pub checks: Vec<Check>,
    pub artifacts: Vec<String>,
    /// Executable mtime reported by the app, in Unix nanoseconds.
    pub build_mtime_ns: Option<u128>,
    /// Newest source file in the app directory, in Unix nanoseconds.
    pub source_mtime_ns: Option<u128>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.checks.iter().all(|c| c.ok)
    }
}

const DRIVE_WAIT: Duration = Duration::from_secs(45);

/// The host this machine can launch directly, or the reason it cannot.
pub fn local_host() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "unknown"
    }
}

/// Runs the host phase for `host` in `dir` and returns the report.
pub fn run(dir: &Path, host: &str, artifact_dir: Option<&Path>) -> Result<Report, String> {
    let local = local_host();
    if host != local {
        return Err(format!(
            "`--host {host}` is not driven from this machine ({local}).\n\
             The hosts `floom verify --host` launches today are the desktop ones: macos, linux, windows.\n\
             A phone or simulator run is a manual row: docs/testing/manual-checks.md"
        ));
    }

    let mut child = launch(dir)?;
    let addr = match wait_for_drive(&mut child) {
        Ok(addr) => addr,
        Err(err) => {
            stop(&mut child);
            return Err(err);
        }
    };

    let source_mtime_ns = newest_source_ns(dir);
    let (mut checks, build_mtime_ns) = ask_the_app(host, &addr, source_mtime_ns);
    checks.push(process_alive_check(&mut child));
    checks.push(screenshot_check(&addr, artifact_dir));
    stop(&mut child);
    Ok(finish(
        dir,
        host,
        checks,
        build_mtime_ns,
        source_mtime_ns,
        artifact_dir,
    ))
}

/// Spawns `cargo run` with the drive channel on loopback, port 0 so two runs
/// never collide.
fn launch(dir: &Path) -> Result<Child, String> {
    let mut cmd = Command::new("cargo");
    cmd.args(["run", "--quiet"])
        .current_dir(dir)
        .env("FLOOM_DRIVE", "127.0.0.1:0")
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        // The app announces the channel on stderr (`eprintln!` in
        // `crates/app/floom/src/platform.rs`), so that is the pipe to read.
        .stderr(Stdio::piped());
    // Its own group, so stopping the run also stops the app cargo spawned.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.spawn()
        .map_err(|e| format!("cannot start the app with `cargo run`: {e}"))
}

/// Reads stdout until the app announces where its drive channel is listening.
/// The announcement is what `floom_app::drive::server` prints when it binds
/// port 0, so no port has to be guessed or configured.
fn wait_for_drive(child: &mut Child) -> Result<String, String> {
    let stderr = child
        .stderr
        .take()
        .ok_or("the app was started without a readable stderr")?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if let Some(addr) = line.trim().strip_prefix("floom: driving on ") {
                let _ = tx.send(addr.trim().to_string());
                return;
            }
        }
    });
    match rx.recv_timeout(DRIVE_WAIT) {
        Ok(addr) => Ok(addr),
        Err(_) => Err(format!(
            "the app did not print `floom: driving on <addr>` within {}s — \
             it is built without the drive channel, or it panicked before creating a window",
            DRIVE_WAIT.as_secs()
        )),
    }
}

fn ask_the_app(
    host: &str,
    addr: &str,
    source_mtime_ns: Option<u128>,
) -> (Vec<Check>, Option<u128>) {
    let _ = host; // named in the report; no per-host check differs yet
    let mut checks = Vec::new();

    let receipt = crate::drive::ask(addr, "receipt");
    let build_mtime_ns = receipt
        .as_ref()
        .ok()
        .and_then(|lines| parse_receipt_mtime(lines));
    let receipt_text = match &receipt {
        Ok(lines) => Some(lines.join(" ")),
        Err(err) => Some(format!("receipt request failed: {err}")),
    };
    checks.push(fresh_build_check(
        receipt_text,
        build_mtime_ns,
        source_mtime_ns,
    ));

    let settle = crate::drive::ask(addr, "settle");
    checks.push(match settle {
        Ok(reply) => {
            let frames: usize = reply
                .join(" ")
                .trim_start_matches("frames=")
                .parse()
                .unwrap_or(usize::MAX);
            // settle stops when the app stops asking for frames or the cap (8) is
            // hit. Hitting the cap means the app never goes idle — an animation
            // loop or a repaint every frame — which is the difference between
            // "it rendered" and "it settled".
            Check {
                name: "settles",
                ok: frames < 8,
                detail: format!("settle answered {frames} frames (cap 8)"),
            }
        }
        Err(err) => Check {
            name: "settles",
            ok: false,
            detail: err,
        },
    });

    let tree = crate::drive::ask(addr, "tree");
    match &tree {
        Ok(lines) => {
            checks.push(Check {
                name: "tree-non-empty",
                ok: !lines.is_empty(),
                detail: format!("{} node(s) in the tree", lines.len()),
            });
            checks.push(named_controls(lines));
        }
        Err(err) => {
            checks.push(Check {
                name: "tree-non-empty",
                ok: false,
                detail: err.clone(),
            });
            checks.push(Check {
                name: "controls-are-named",
                ok: false,
                detail: err.clone(),
            });
        }
    }
    checks.push(interaction_check(addr, &tree));

    (checks, build_mtime_ns)
}

/// Presses one real control through its accessibility action, then proves the
/// app is still answering with a frame and a tree. A tree that renders is not
/// the same thing as a control that does what it says.
fn interaction_check(addr: &str, tree: &Result<Vec<String>, String>) -> Check {
    let fail = |detail: String| Check {
        name: "interaction",
        ok: false,
        detail,
    };
    let lines = match tree {
        Ok(lines) => lines,
        Err(err) => {
            return fail(format!(
                "cannot choose an interactive control: tree failed: {err}"
            ));
        }
    };
    let activate: Vec<(&str, &str, &str)> = lines
        .iter()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').collect();
            let actions = cells.get(5).copied().unwrap_or("");
            if cells.len() >= 6 && actions.split(',').any(|a| a.trim() == "activate") {
                Some((
                    cells[0],
                    cells.get(1).copied().unwrap_or(""),
                    cells.get(2).copied().unwrap_or(""),
                ))
            } else {
                None
            }
        })
        .collect();
    let Some(&(index, role, label)) = activate
        .iter()
        .find(|(_, _, label)| !label.trim().is_empty())
    else {
        let detail = if activate.is_empty() {
            "the tree has no control with the activate action".to_string()
        } else {
            format!(
                "activate control node(s) {} have no label to press",
                activate
                    .iter()
                    .map(|(index, _, _)| *index)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        return fail(detail);
    };

    let before = match crate::drive::ask(addr, "perf") {
        Ok(lines) => match parse_frames(&lines) {
            Some(frames) => frames,
            None => {
                return fail(format!(
                    "`perf` did not report a frame count: {}",
                    lines.join(" ")
                ));
            }
        },
        Err(err) => return fail(format!("cannot read frames before interaction: {err}")),
    };
    let pressed = match crate::drive::ask(addr, &format!("press {label}")) {
        Ok(lines) => lines.join(" "),
        Err(err) => return fail(format!("cannot press node {index} ({label:?}): {err}")),
    };
    if pressed.trim() != "pressed=true" {
        return fail(format!(
            "node {index} {role} {label:?} did not activate: press answered {pressed:?}"
        ));
    }
    let settled = match crate::drive::ask(addr, "settle") {
        Ok(lines) => match parse_frames(&lines) {
            Some(frames) => frames,
            None => {
                return fail(format!(
                    "`settle` did not report a frame count: {}",
                    lines.join(" ")
                ));
            }
        },
        Err(err) => {
            return fail(format!(
                "cannot settle after activating node {index}: {err}"
            ));
        }
    };
    let after = match crate::drive::ask(addr, "perf") {
        Ok(lines) => match parse_frames(&lines) {
            Some(frames) => frames,
            None => {
                return fail(format!(
                    "`perf` did not report a frame count after interaction: {}",
                    lines.join(" ")
                ));
            }
        },
        Err(err) => return fail(format!("cannot read frames after interaction: {err}")),
    };
    let after_tree = match crate::drive::ask(addr, "tree") {
        Ok(lines) => lines,
        Err(err) => {
            return fail(format!(
                "the app stopped answering `tree` after interaction: {err}"
            ));
        }
    };
    if after_tree.is_empty() {
        return fail("the app answered `tree` with no nodes after interaction".to_string());
    }
    Check {
        name: "interaction",
        ok: true,
        detail: format!(
            "activated node {index} {role} {label:?}; frames {before} -> {after}; settle {settled} frame(s); tree still {} node(s)",
            after_tree.len()
        ),
    }
}

fn parse_frames(lines: &[String]) -> Option<usize> {
    lines
        .iter()
        .flat_map(|line| line.split_whitespace())
        .find_map(|token| token.strip_prefix("frames="))
        .and_then(|value| value.parse().ok())
}

/// The launched app must survive the interaction; `cargo run` also exits when
/// the app does, so a dead child is visible here before the screenshot request.
fn process_alive_check(child: &mut Child) -> Check {
    match child.try_wait() {
        Ok(None) => Check {
            name: "process-still-running",
            ok: true,
            detail: "the launched app is still running after interaction".to_string(),
        },
        Ok(Some(status)) => Check {
            name: "process-still-running",
            ok: false,
            detail: format!("the launched app exited during interaction: {status}"),
        },
        Err(err) => Check {
            name: "process-still-running",
            ok: false,
            detail: format!("cannot check whether the app is still running: {err}"),
        },
    }
}

/// Asks the app for the last presented frame and checks that it carries
/// content rather than a blank surface.
fn screenshot_check(addr: &str, artifact_dir: Option<&Path>) -> Check {
    let (path, temporary) = match artifact_dir {
        Some(dir) => (dir.join("verify-shot.bmp"), false),
        None => (
            std::env::temp_dir().join(format!("floom-verify-shot-{}.bmp", std::process::id())),
            true,
        ),
    };
    let result = screenshot_check_at(&path, addr);
    if temporary {
        let _ = fs::remove_file(&path);
    }
    result
}

fn screenshot_check_at(path: &Path, addr: &str) -> Check {
    let _ = fs::remove_file(path);
    let command = format!("screenshot {}", path.display());
    let reply = match crate::drive::ask(addr, &command) {
        Ok(lines) => lines.join(" "),
        Err(err) => {
            return Check {
                name: "frame-has-content",
                ok: false,
                detail: err,
            };
        }
    };
    let Some((width, height)) = parse_shot_reply(&reply) else {
        return Check {
            name: "frame-has-content",
            ok: false,
            detail: format!("screenshot answered: {reply}"),
        };
    };
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            return Check {
                name: "frame-has-content",
                ok: false,
                detail: format!(
                    "the app reported {width}x{height} but cannot read {}: {err}",
                    path.display()
                ),
            };
        }
    };
    match bmp_ink(&bytes) {
        Ok((bmp_width, bmp_height, ink)) if ink > 0 => Check {
            name: "frame-has-content",
            ok: true,
            detail: format!(
                "{bmp_width}x{bmp_height} BMP, {ink} pixel(s) differ from the background"
            ),
        },
        Ok((bmp_width, bmp_height, _)) => Check {
            name: "frame-has-content",
            ok: false,
            detail: format!("{bmp_width}x{bmp_height} frame is a single blank colour"),
        },
        Err(err) => Check {
            name: "frame-has-content",
            ok: false,
            detail: format!("unreadable screenshot: {err}"),
        },
    }
}

fn parse_shot_reply(reply: &str) -> Option<(u32, u32)> {
    let token = reply
        .split_whitespace()
        .find_map(|token| token.strip_prefix("shot="))?;
    let (width, height) = token.split_once('x')?;
    Some((width.parse().ok()?, height.parse().ok()?))
}

/// Reads a 24-bit bottom-up BMP and counts pixels that differ from the first
/// pixel, which is the background on Floom's white-cleared present target.
fn bmp_ink(bytes: &[u8]) -> Result<(u32, u32, u64), String> {
    if bytes.len() < 54 || &bytes[..2] != b"BM" {
        return Err("not a BMP".into());
    }
    let offset = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let width = i32::from_le_bytes(bytes[18..22].try_into().unwrap());
    let height = i32::from_le_bytes(bytes[22..26].try_into().unwrap());
    let bpp = u16::from_le_bytes(bytes[28..30].try_into().unwrap());
    if width <= 0 || height <= 0 || bpp != 24 {
        return Err(format!(
            "expected a positive 24-bit BMP, got {width}x{height} {bpp}bpp"
        ));
    }
    let (w, h) = (width as u32, height as u32);
    let row = (w as usize * 3).div_ceil(4) * 4;
    let end = offset
        .checked_add(row * h as usize)
        .ok_or("BMP dimensions overflow")?;
    if end > bytes.len() {
        return Err("BMP is shorter than its header claims".into());
    }
    let pixels = &bytes[offset..end];
    let first = [pixels[0], pixels[1], pixels[2]];
    let mut ink = 0u64;
    for y in 0..h as usize {
        let start = y * row;
        for x in 0..w as usize {
            let i = start + x * 3;
            if [pixels[i], pixels[i + 1], pixels[i + 2]] != first {
                ink += 1;
            }
        }
    }
    Ok((w, h, ink))
}

/// Reads `mtime_ns=<n>` from the `receipt` reply.
fn parse_receipt_mtime(lines: &[String]) -> Option<u128> {
    lines
        .iter()
        .flat_map(|line| line.split_whitespace())
        .find_map(|token| token.strip_prefix("receipt=mtime_ns="))
        .and_then(|value| value.parse().ok())
}

fn fresh_build_check(
    receipt: Option<String>,
    build_mtime_ns: Option<u128>,
    source_mtime_ns: Option<u128>,
) -> Check {
    let Some(build) = build_mtime_ns else {
        return Check {
            name: "fresh-build",
            ok: false,
            detail: match receipt {
                Some(line) => format!("the app gave no usable receipt: {line}"),
                None => "the app did not answer `receipt`".to_string(),
            },
        };
    };
    let Some(source) = source_mtime_ns else {
        return Check {
            name: "fresh-build",
            ok: false,
            detail: "no source files found to compare with the running binary".to_string(),
        };
    };
    if build >= source {
        Check {
            name: "fresh-build",
            ok: true,
            detail: format!("binary mtime {build} >= newest source {source}"),
        }
    } else {
        Check {
            name: "fresh-build",
            ok: false,
            detail: format!(
                "the running binary ({build}) is older than its source ({source});                  rebuild with `cargo build` and rerun `floom verify`"
            ),
        }
    }
}

/// A source file is one whose edit can change the app: the Rust/TS source and
/// the manifests around it. `verify-report.json` and screenshots are outputs,
/// not inputs; counting them would make every second run stale.
fn is_source_file(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name == "verify-report.json" || name == "verify-shot.bmp" {
        return false;
    }
    matches!(
        path.extension().and_then(|e| e.to_str()).unwrap_or(""),
        "rs" | "toml"
            | "tsx"
            | "ts"
            | "ets"
            | "swift"
            | "kt"
            | "java"
            | "m"
            | "mm"
            | "c"
            | "h"
            | "cpp"
            | "hpp"
    )
}

/// Newest modification time under `dir`, skipping build trees. Recursive
/// because an app may keep sources beside `src/`; symlinks are not followed,
/// so a loop cannot trap it.
fn newest_source_ns(dir: &Path) -> Option<u128> {
    fn walk(dir: &Path, best: &mut Option<u128>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if matches!(name.as_ref(), "target" | ".git" | "node_modules" | "build") {
                    continue;
                }
                walk(&path, best);
            } else if file_type.is_file() && is_source_file(&path) {
                let Ok(meta) = entry.metadata() else { continue };
                let Ok(modified) = meta.modified() else {
                    continue;
                };
                let Ok(since) = modified.duration_since(std::time::UNIX_EPOCH) else {
                    continue;
                };
                let ns = since.as_nanos();
                *best = Some(best.map_or(ns, |current| current.max(ns)));
            }
        }
    }
    let mut best = None;
    walk(dir, &mut best);
    best
}

/// An interactive control with no label is a control no screen reader can
/// announce and no label-based driver can press. `static_text` is excluded on
/// purpose: decorative empty text is harmless, an unnamed button is not.
fn named_controls(lines: &[String]) -> Check {
    let is_control = |role: &str| {
        matches!(
            role,
            "button"
                | "text_field"
                | "text_view"
                | "link"
                | "check_box"
                | "radio"
                | "switch"
                | "image_button"
                | "tab"
                | "menu_item"
        )
    };
    let unnamed: Vec<&str> = lines
        .iter()
        .filter(|line| {
            let cells: Vec<&str> = line.split('|').collect();
            // index|role|label|value|x0,y0,x1,y1|actions
            let role = cells.get(1).copied().unwrap_or("");
            let label = cells.get(2).copied().unwrap_or("");
            is_control(role) && label.trim().is_empty()
        })
        .map(|line| line.split('|').next().unwrap_or("?"))
        .collect();
    Check {
        name: "controls-are-named",
        ok: unnamed.is_empty(),
        detail: if unnamed.is_empty() {
            "every control has a non-empty label".to_string()
        } else {
            format!("unnamed control node(s): {}", unnamed.join(", "))
        },
    }
}

fn finish(
    dir: &Path,
    host: &str,
    checks: Vec<Check>,
    build_mtime_ns: Option<u128>,
    source_mtime_ns: Option<u128>,
    artifact_dir: Option<&Path>,
) -> Report {
    let commit = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(dir)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let artifacts = if artifact_dir
        .map(|artifact_dir| artifact_dir.join("verify-shot.bmp").is_file())
        .unwrap_or(false)
    {
        vec!["verify-shot.bmp".to_string()]
    } else {
        Vec::new()
    };
    Report {
        host: host.to_string(),
        commit,
        checks,
        artifacts,
        build_mtime_ns,
        source_mtime_ns,
    }
}

/// Writes `verify-report.json` and prints the same facts in plain lines.
///
/// Hand-written JSON on purpose: `floom-cli` is dependency-free by design (see
/// its `Cargo.toml`), and the report has no strings that need escaping today.
pub fn write(report: &Report, dir: Option<&Path>) -> Result<(), String> {
    let mut json = String::new();
    json.push_str("{\n");
    json.push_str(&format!("  \"host\": \"{}\",\n", report.host));
    json.push_str(&format!("  \"commit\": \"{}\",\n", report.commit));
    json.push_str(&format!("  \"ok\": {},\n", report.ok()));
    json.push_str(&format!(
        "  \"build_mtime_ns\": {},\n",
        option_u128(report.build_mtime_ns)
    ));
    json.push_str(&format!(
        "  \"source_mtime_ns\": {},\n",
        option_u128(report.source_mtime_ns)
    ));
    json.push_str("  \"checks\": [\n");
    for (i, check) in report.checks.iter().enumerate() {
        json.push_str(&format!(
            "    {{ \"name\": \"{}\", \"ok\": {}, \"detail\": \"{}\" }}{}\n",
            check.name,
            check.ok,
            escape(&check.detail),
            if i + 1 == report.checks.len() {
                ""
            } else {
                ","
            }
        ));
    }
    json.push_str("  ],\n");
    json.push_str("  \"artifacts\": [");
    for (i, art) in report.artifacts.iter().enumerate() {
        json.push_str(&format!(
            "\"{}\"{}",
            escape(art),
            if i + 1 == report.artifacts.len() {
                ""
            } else {
                ", "
            }
        ));
    }
    json.push_str("]\n}\n");
    let path = dir.map(|dir| dir.join("verify-report.json"));
    if let Some(path) = &path {
        fs::write(path, json).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }

    println!("host verify ({}) on commit {}", report.host, report.commit);
    for check in &report.checks {
        println!(
            "{} {:<18} {}",
            if check.ok { "PASS" } else { "FAIL" },
            check.name,
            check.detail
        );
    }
    match path {
        Some(path) => println!("report: {}", path.display()),
        None => println!("report: not written (--no-artifacts)"),
    }
    Ok(())
}

fn option_u128(value: Option<u128>) -> String {
    value.map_or_else(|| "null".to_string(), |n| n.to_string())
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "")
}

/// Stops the app and the cargo process that owns it.
fn stop(child: &mut Child) {
    #[cfg(unix)]
    {
        let pid = child.id();
        let _ = Command::new("kill")
            .args(["-TERM", &format!("-{pid}")])
            .status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};
    use std::thread::JoinHandle;

    fn fake_host<F>(
        requests: usize,
        handler: F,
    ) -> (String, Arc<Mutex<Vec<String>>>, JoinHandle<()>)
    where
        F: Fn(usize, &str) -> Vec<String> + Send + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let server_seen = Arc::clone(&seen);
        let handle = std::thread::spawn(move || {
            for index in 0..requests {
                let (mut socket, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(socket.try_clone().unwrap());
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let command = line.trim_end_matches(['\r', '\n']).to_string();
                server_seen.lock().unwrap().push(command.clone());
                for reply in handler(index, &command) {
                    writeln!(socket, "{reply}").unwrap();
                }
                writeln!(socket, ".").unwrap();
                socket.flush().unwrap();
            }
        });
        (addr, seen, handle)
    }

    fn tree_with_button() -> Result<Vec<String>, String> {
        Ok(vec![
            "0|static_text|Overview||0,0,80,10|".to_string(),
            "1|button|Open||0,0,80,22|activate".to_string(),
        ])
    }

    #[test]
    fn interaction_presses_a_named_control_and_records_frames() {
        let (addr, seen, handle) = fake_host(5, |index, _| match index {
            0 => vec!["frames=3 frame_ms=1.000 paint_ms=none".to_string()],
            1 => vec!["pressed=true".to_string()],
            2 => vec!["frames=2".to_string()],
            3 => vec!["frames=5 frame_ms=1.000 paint_ms=0.500".to_string()],
            _ => vec!["1|button|Open||0,0,80,22|activate".to_string()],
        });
        let check = interaction_check(&addr, &tree_with_button());
        handle.join().unwrap();
        assert!(check.ok, "{}", check.detail);
        assert!(
            check.detail.contains("node 1 button \"Open\""),
            "{}",
            check.detail
        );
        assert!(check.detail.contains("frames 3 -> 5"), "{}", check.detail);
        assert_eq!(
            *seen.lock().unwrap(),
            vec!["perf", "press Open", "settle", "perf", "tree"]
        );
    }

    #[test]
    fn a_refused_activation_fails_but_a_long_settle_is_recorded() {
        let (addr, seen, handle) = fake_host(2, |index, _| {
            if index == 0 {
                vec!["frames=3".to_string()]
            } else {
                vec!["pressed=false".to_string()]
            }
        });
        let refused = interaction_check(&addr, &tree_with_button());
        handle.join().unwrap();
        assert!(!refused.ok);
        assert!(
            refused.detail.contains("did not activate"),
            "{}",
            refused.detail
        );
        assert!(
            refused.detail.contains("pressed=false"),
            "{}",
            refused.detail
        );
        assert_eq!(*seen.lock().unwrap(), vec!["perf", "press Open"]);

        // A control may start an animation; `settle` reaching its cap is a
        // frame count to report, not a failed press.
        let (addr, _, handle) = fake_host(5, |index, _| match index {
            0 => vec!["frames=3".to_string()],
            1 => vec!["pressed=true".to_string()],
            2 => vec!["frames=8".to_string()],
            3 => vec!["frames=11".to_string()],
            _ => vec!["1|button|Open||0,0,80,22|activate".to_string()],
        });
        let busy = interaction_check(&addr, &tree_with_button());
        handle.join().unwrap();
        assert!(busy.ok, "{}", busy.detail);
        assert!(busy.detail.contains("settle 8 frame(s)"), "{}", busy.detail);
        assert!(busy.detail.contains("frames 3 -> 11"), "{}", busy.detail);
    }

    #[test]
    fn a_tree_without_a_named_activate_control_fails_before_pressing() {
        let no_actions =
            interaction_check("unused", &Ok(vec!["0|button|Open||0,0,80,22|".to_string()]));
        assert!(!no_actions.ok);
        assert!(
            no_actions
                .detail
                .contains("no control with the activate action"),
            "{}",
            no_actions.detail
        );

        let unnamed = interaction_check(
            "unused",
            &Ok(vec!["0|button|||0,0,80,22|activate".to_string()]),
        );
        assert!(!unnamed.ok);
        assert!(
            unnamed.detail.contains("have no label to press"),
            "{}",
            unnamed.detail
        );
    }

    #[test]
    fn a_tree_that_disappears_after_activation_fails() {
        let (addr, _, handle) = fake_host(5, |index, _| match index {
            0 => vec!["frames=3".to_string()],
            1 => vec!["pressed=true".to_string()],
            2 => vec!["frames=1".to_string()],
            3 => vec!["frames=4".to_string()],
            _ => Vec::new(),
        });
        let check = interaction_check(&addr, &tree_with_button());
        handle.join().unwrap();
        assert!(!check.ok);
        assert!(check.detail.contains("with no nodes"), "{}", check.detail);
    }

    #[test]
    fn an_unnamed_button_fails_and_a_named_one_passes() {
        let unnamed = vec!["0|button|||0,0,80,30|activate".to_string()];
        let check = named_controls(&unnamed);
        assert!(
            !check.ok,
            "a button with no label is a control nothing can announce"
        );
        assert!(check.detail.contains('0'));

        let named = vec!["0|button|Save||0,0,80,30|activate".to_string()];
        assert!(named_controls(&named).ok);
    }

    #[test]
    fn decorative_empty_text_is_not_a_control() {
        let lines = vec![
            "0|static_text|||0,0,10,10|".to_string(),
            "1|text_field|type here||0,10,200,50|activate".to_string(),
        ];
        assert!(
            named_controls(&lines).ok,
            "static_text is decoration; the named field must not be flagged"
        );
    }

    #[test]
    fn the_report_json_records_each_check_and_the_commit() {
        let dir = std::env::temp_dir().join("floom-verify-report-test");
        std::fs::create_dir_all(&dir).unwrap();
        let report = Report {
            host: "macos".into(),
            commit: "abc1234".into(),
            build_mtime_ns: Some(200),
            source_mtime_ns: Some(100),
            checks: vec![
                Check {
                    name: "settles",
                    ok: true,
                    detail: "settle answered 2 frames (cap 8)".into(),
                },
                Check {
                    name: "tree-non-empty",
                    ok: false,
                    detail: "quote \"and\" slash \\".into(),
                },
            ],
            artifacts: vec![],
        };
        write(&report, Some(&dir)).unwrap();
        let json = std::fs::read_to_string(dir.join("verify-report.json")).unwrap();
        assert!(json.contains("\"commit\": \"abc1234\""), "{json}");
        assert!(
            json.contains("\"ok\": false"),
            "a failing check must make the report fail: {json}"
        );
        assert!(
            json.contains("quote \\\"and\\\" slash \\\\"),
            "detail must be escaped: {json}"
        );
        assert!(json.contains("\"build_mtime_ns\": 200"), "{json}");
        assert!(json.contains("\"source_mtime_ns\": 100"), "{json}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_binary_older_than_its_source_is_stale() {
        let fresh = fresh_build_check(Some("receipt=mtime_ns=200".into()), Some(200), Some(100));
        assert!(fresh.ok, "a binary newer than its source is fresh");
        assert!(fresh.detail.contains(">= newest source"));

        let stale = fresh_build_check(Some("receipt=mtime_ns=100".into()), Some(100), Some(200));
        assert!(!stale.ok, "a binary older than its source must fail");
        assert!(
            stale.detail.contains("older than its source"),
            "the detail must say what to do: {}",
            stale.detail
        );
        assert!(stale.detail.contains("cargo build"));
    }

    #[test]
    fn a_missing_receipt_is_a_failure_not_a_pass() {
        assert!(!fresh_build_check(None, None, Some(1)).ok);
        assert!(!fresh_build_check(Some("receipt=none".into()), None, Some(1)).ok);
        assert!(!fresh_build_check(Some("receipt=mtime_ns=1".into()), Some(1), None).ok);
    }

    #[test]
    fn the_receipt_reply_parses_its_timestamp() {
        let lines = vec!["receipt=mtime_ns=123456 exe=/tmp/app bytes=99".to_string()];
        assert_eq!(parse_receipt_mtime(&lines), Some(123456));
        assert_eq!(parse_receipt_mtime(&["receipt=none".to_string()]), None);
    }

    #[test]
    fn source_scan_skips_build_outputs_and_reads_newest() {
        let dir = std::env::temp_dir().join("floom-verify-source-scan-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("target")).unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/main.rs"), "fn main() {}").unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]").unwrap();
        // An output newer than any source must not count as an input.
        std::fs::write(dir.join("verify-report.json"), "{}").unwrap();
        std::fs::write(dir.join("target/newer.rs"), "// build output").unwrap();
        let newest = newest_source_ns(&dir);
        assert!(newest.is_some(), "the app has source files");
        assert!(!is_source_file(Path::new("verify-report.json")));
        assert!(is_source_file(Path::new("src/main.rs")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_shot_reply_and_bmp_must_show_something() {
        assert_eq!(
            parse_shot_reply("shot=320x240 path=/tmp/x.bmp"),
            Some((320, 240))
        );
        assert_eq!(parse_shot_reply("shot=none"), None);

        let blank = make_bmp(4, 2, &[[255, 255, 255]; 8]);
        assert_eq!(
            bmp_ink(&blank).unwrap(),
            (4, 2, 0),
            "a blank frame has no ink"
        );
        let mut pixels = [[255, 255, 255]; 8];
        pixels[3] = [0, 0, 0];
        let with_ink = make_bmp(4, 2, &pixels);
        assert_eq!(
            bmp_ink(&with_ink).unwrap(),
            (4, 2, 1),
            "one dark pixel is content"
        );
        // Width 3 has a padded 12-byte row; row padding must not read as ink.
        let odd_blank = make_bmp(3, 2, &[[255, 255, 255]; 6]);
        assert_eq!(bmp_ink(&odd_blank).unwrap(), (3, 2, 0));
        assert!(bmp_ink(b"not a bmp").is_err());
    }

    fn make_bmp(width: u32, height: u32, bgr_pixels: &[[u8; 3]]) -> Vec<u8> {
        let row = (width as usize * 3).div_ceil(4) * 4;
        let pixels = row * height as usize;
        let mut out = Vec::with_capacity(54 + pixels);
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&((54 + pixels) as u32).to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&(width as i32).to_le_bytes());
        out.extend_from_slice(&(height as i32).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&24u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(pixels as u32).to_le_bytes());
        out.extend_from_slice(&[0; 16]);
        for y in 0..height as usize {
            let start = out.len();
            for x in 0..width as usize {
                out.extend_from_slice(&bgr_pixels[y * width as usize + x]);
            }
            out.resize(start + row, 0);
        }
        out
    }
}
