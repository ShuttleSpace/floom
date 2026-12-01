//! `floom drive`: ask a running app a question and print the answer.
//!
//! The app side of this is `floom_app::drive::server`; this is only the client.
//! It prints what the app answered, line by line, so its output can be quoted
//! straight into a ledger row or read by an agent.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

const USAGE: &str = "\
USAGE: floom drive [--socket PATH] <command...>

  tree                     every node: index|role|label|value|x0,y0,x1,y1|actions
  state                    focused id, node count, keyboard navigation, native field
  tap <x> <y>              press at a point
  tap-label <label>        press the control with that label
  type <text>              type into the focused or first text field
  key <name> [shift]       tab, enter, escape, backspace, space, arrow-*, or one char
  settle [frames]          run frames until the app stops asking for more

The app must have been started with FLOOM_DRIVE=<socket path>. Use --socket to
name one directly.
";

/// Runs the subcommand. `args` are everything after `drive`.
pub fn run(args: &[String]) -> Result<(), String> {
    let mut path = std::env::var("FLOOM_DRIVE").ok();
    let mut rest = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--socket" | "-s" => {
                path = Some(iter.next().ok_or("--socket needs a path")?.clone());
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
            "no socket to drive: start the app with FLOOM_DRIVE=/tmp/drive.sock, or pass --socket\n\n{USAGE}"
        ));
    };
    if rest.is_empty() {
        return Err(format!("nothing to ask\n\n{USAGE}"));
    }

    let mut stream = UnixStream::connect(&path)
        .map_err(|err| format!("cannot reach the app at {path}: {err}"))?;
    let line = format!("{}\n", rest.join(" "));
    stream
        .write_all(line.as_bytes())
        .map_err(|err| format!("cannot send to {path}: {err}"))?;
    stream
        .flush()
        .map_err(|err| format!("cannot send to {path}: {err}"))?;

    let mut reader = BufReader::new(stream);
    let mut replies = Vec::new();
    loop {
        let mut text = String::new();
        let read = reader
            .read_line(&mut text)
            .map_err(|err| format!("cannot read from {path}: {err}"))?;
        if read == 0 {
            return Err(format!("the app at {path} closed the connection"));
        }
        let text = text.trim_end();
        if text == "." {
            break;
        }
        replies.push(text.to_string());
    }
    for reply in replies {
        println!("{reply}");
    }
    Ok(())
}
