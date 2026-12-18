//! `floom drive`: ask a running app a question and print the answer.
//!
//! The app side of this is `floom_app::drive::server`; this is only the client.
//! It prints what the app answered, line by line, so its output can be quoted
//! straight into a ledger row or read by an agent.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

const USAGE: &str = "\
USAGE: floom drive [--at HOST:PORT] <command...>

  tree                     every node: index|role|label|value|x0,y0,x1,y1|actions
  state                    focused id, node count, keyboard navigation, native field
  tap <x> <y>              press at a point
  tap-label <label>        press the control with that label
  type <text>              type into the focused or first text field
  key <name> [shift]       tab, enter, escape, backspace, space, arrow-*, or one char
  settle [frames]          run frames until the app stops asking for more
  clock [seconds]          read the logical clock, or advance it and request a frame
  perf                     frames presented and the last frame's timings

The app must have been started with FLOOM_DRIVE=<host:port>. Use --at to name
one directly.
";

/// Runs the subcommand. `args` are everything after `drive`.
pub fn run(args: &[String]) -> Result<(), String> {
    let mut path = std::env::var("FLOOM_DRIVE").ok();
    let mut rest = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--at" | "--socket" | "-s" => {
                path = Some(iter.next().ok_or("--at needs HOST:PORT")?.clone());
            }
            "help" | "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            other => rest.push(other.to_string()),
        }
    }
    let Some(path) = path else {
        return Err(format!(
            "no app to drive: start it with FLOOM_DRIVE=127.0.0.1:7878, or pass --at\n\n{USAGE}"
        ));
    };
    if rest.is_empty() {
        return Err(format!("nothing to ask\n\n{USAGE}"));
    }

    for reply in ask(&path, &rest.join(" "))? {
        println!("{reply}");
    }
    Ok(())
}

/// Sends one command and collects the reply lines, up to the `.` terminator.
/// Shared with `floom verify --host`, which asks the same questions and checks
/// the answers instead of printing them.
pub fn ask(addr: &str, command: &str) -> Result<Vec<String>, String> {
    let mut stream =
        TcpStream::connect(addr).map_err(|err| format!("cannot reach the app at {addr}: {err}"))?;
    let line = format!("{command}\n");
    stream
        .write_all(line.as_bytes())
        .map_err(|err| format!("cannot send to {addr}: {err}"))?;
    stream
        .flush()
        .map_err(|err| format!("cannot send to {addr}: {err}"))?;

    let mut reader = BufReader::new(stream);
    let mut replies = Vec::new();
    loop {
        let mut text = String::new();
        let read = reader
            .read_line(&mut text)
            .map_err(|err| format!("cannot read from {addr}: {err}"))?;
        if read == 0 {
            return Err(format!("the app at {addr} closed the connection"));
        }
        let text = text.trim_end();
        if text == "." {
            break;
        }
        replies.push(text.to_string());
    }
    Ok(replies)
}
