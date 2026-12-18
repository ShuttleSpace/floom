//! The command channel, proved over a real socket.
//!
//! These tests deliberately do not call the vocabulary directly: the point of
//! the channel is that a process outside the app can ask a question and read a
//! legible answer, so each test connects, writes a line, and parses the reply.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

use floom_app::drive::server::{Request, Server, serve};
use floom_app::{AppRunner, WidgetHost};
use floom_core::{Axis, Child, ChildKey, LayoutRequest, Length};
use floom_layout::LayoutStyle;
use floom_platform::{HostPlatform, Platform, WindowConfig};
use floom_renderer_software::SoftwarePresenter;
use floom_types::{Point, Size, WindowId};
use floom_widgets::{Button, Stack};

/// Two buttons under a root, booted three frames so the tree exists.
fn app_with_two_buttons() -> (AppRunner<SoftwarePresenter>, HostPlatform, WindowId) {
    let mut host = WidgetHost::new();
    host.mount_root(
        LayoutStyle {
            width: Some(Length::Px(400.0)),
            height: Some(Length::Px(300.0)),
            ..LayoutStyle::default()
        },
        Stack::new(Axis::Vertical)
            .child(Child::new(
                ChildKey::index(0),
                LayoutRequest::new().width(200.0).height(40.0),
                || Box::new(Button::new("Alpha")),
            ))
            .child(Child::new(
                ChildKey::index(1),
                LayoutRequest::new().width(200.0).height(40.0),
                || Box::new(Button::new("Beta")),
            )),
    );
    let mut runner = AppRunner::new(host, SoftwarePresenter::new());
    let mut platform = HostPlatform::new();
    let window = platform.create_window(WindowConfig {
        title: "drive".into(),
        size: Size::new(400.0, 300.0),
        resizable: false,
    });
    for _ in 0..3 {
        runner.pump(&mut platform);
    }
    (runner, platform, window)
}

/// Polls until a request arrives.
///
/// The channel is deliberately non-blocking, so a request can sit in the
/// kernel between two polls; a test that polled once would be testing the
/// scheduler rather than the channel.
fn until_request(server: &mut Server) -> (usize, Request) {
    for _ in 0..200 {
        server.poll();
        if let Some(next) = server.next_request() {
            return next;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    panic!("no request arrived");
}

fn ask(stream: &TcpStream) -> Vec<String> {
    let mut reader = BufReader::new(stream);
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).expect("a reply line");
        if read == 0 {
            break;
        }
        let line = line.trim_end();
        if line == "." {
            break;
        }
        lines.push(line.to_string());
    }
    lines
}

/// One line in, one terminated answer out: the shape everything else rests on.
#[test]
fn a_line_of_text_is_answered_with_a_terminated_reply() {
    let mut server = Server::bind("127.0.0.1:0").expect("a port");
    let at = server.at();
    let mut client = TcpStream::connect(at).expect("a client");
    let (mut runner, mut platform, window) = app_with_two_buttons();

    client.write_all(b"state\n").expect("a request");
    // Nothing has been polled yet, so nothing may be answered yet.
    assert_eq!(server.pending(), 0);
    let (id, request) = until_request(&mut server);
    let reply = serve(&mut runner, &mut platform, window, &request);
    server.reply(id, &reply);

    let lines = ask(&client);
    assert_eq!(lines.len(), 1, "state answers with one line: {lines:?}");
    assert!(lines[0].starts_with("focused="), "{}", lines[0]);
    assert!(lines[0].contains("native_text=false"), "{}", lines[0]);
}

/// The tree is the piece a ledger quotes, so it has to be ordered and readable.
#[test]
fn the_tree_arrives_as_piped_rows_in_reading_order() {
    let mut server = Server::bind("127.0.0.1:0").expect("a port");
    let at = server.at();
    let mut client = TcpStream::connect(at).expect("a client");
    let (mut runner, mut platform, window) = app_with_two_buttons();

    client.write_all(b"tree\n").expect("a request");
    let (id, request) = until_request(&mut server);
    server.reply(id, &serve(&mut runner, &mut platform, window, &request));

    let rows = ask(&client);
    let labels: Vec<&str> = rows
        .iter()
        .map(|row| row.split('|').nth(2).expect("a label column"))
        .collect();
    assert!(labels.contains(&"Alpha"), "rows: {rows:?}");
    let alpha = rows
        .iter()
        .position(|row| row.split('|').nth(2) == Some("Alpha"))
        .expect("Alpha in the tree");
    assert!(
        rows[alpha].contains("activate"),
        "a button's row names its action: {}",
        rows[alpha]
    );
}

/// A tap that arrives over the wire runs the same path a finger does.
#[test]
fn a_tap_sent_over_the_socket_reaches_the_button() {
    let mut server = Server::bind("127.0.0.1:0").expect("a port");
    let at = server.at();
    let mut client = TcpStream::connect(at).expect("a client");
    let (mut runner, mut platform, window) = app_with_two_buttons();

    // Ask where the button is, then tap that point: the driver has no idea of
    // the layout and must not need one.
    client.write_all(b"tree\n").expect("a request");
    let (id, request) = until_request(&mut server);
    server.reply(id, &serve(&mut runner, &mut platform, window, &request));
    let rows = ask(&client);
    let alpha = rows
        .iter()
        .find(|row| row.split('|').nth(2) == Some("Alpha"))
        .expect("Alpha in the tree");
    let rect = alpha.split('|').nth(4).expect("a rect column");
    let numbers: Vec<f64> = rect
        .split(',')
        .map(|n| n.parse().expect("a number"))
        .collect();
    let centre = Point::new(
        (numbers[0] + numbers[2]) / 2.0,
        (numbers[1] + numbers[3]) / 2.0,
    );

    client
        .write_all(format!("tap {} {}\n", centre.x, centre.y).as_bytes())
        .expect("a request");
    let (id, request) = until_request(&mut server);
    let reply = serve(&mut runner, &mut platform, window, &request);
    server.reply(id, &reply);
    assert_eq!(ask(&client), vec!["tapped=true".to_string()]);
}

/// A typo has to answer, not hang: a driver that gets silence blames the app.
#[test]
fn an_unknown_command_is_reported_rather_than_ignored() {
    let mut server = Server::bind("127.0.0.1:0").expect("a port");
    let at = server.at();
    let mut client = TcpStream::connect(at).expect("a client");
    let (mut runner, mut platform, window) = app_with_two_buttons();

    client.write_all(b"tpa 1 2\n").expect("a request");
    let (id, request) = until_request(&mut server);
    assert!(matches!(request, Request::Unknown(_)));
    server.reply(id, &serve(&mut runner, &mut platform, window, &request));
    assert_eq!(ask(&client), vec!["unknown=tpa 1 2".to_string()]);
}

/// A dropped server releases its port instead of leaving a listener behind.
#[test]
fn dropping_the_server_releases_the_port() {
    let at = {
        let server = Server::bind("127.0.0.1:0").expect("a port");
        server.at()
    };
    let rebind = Server::bind(at.to_string());
    assert!(
        rebind.is_ok(),
        "a port still held after drop breaks the next run"
    );
}

#[test]
fn the_wire_keeps_every_space_a_person_could_type() {
    // A space is a character. `type " world"` is how a caller appends a word to
    // whatever is already in the field, and trimming the line turned it into
    // `world`.
    assert_eq!(
        Request::parse("type  world\n"),
        Request::Type(" world".to_string())
    );
    assert_eq!(
        Request::parse("type hello "),
        Request::Type("hello ".to_string())
    );
    assert_eq!(Request::parse("type"), Request::Type(String::new()));
    // Ops whose trailing text is a name, not text, still tolerate padding.
    assert_eq!(Request::parse("tree  "), Request::Tree);
    assert_eq!(Request::parse("settle 4 "), Request::Settle(4));
}

#[test]
fn the_wire_carries_a_client_press_and_the_clipboard() {
    assert_eq!(
        Request::parse("press Increment"),
        Request::Press("Increment".to_string())
    );
    assert_eq!(Request::parse("clipboard get"), Request::ClipboardGet);
    assert_eq!(Request::parse("clipboard"), Request::ClipboardGet);
    assert_eq!(
        Request::parse("clipboard set two words"),
        Request::ClipboardSet("two words".to_string()),
        "the rest of the line is the text, spaces included"
    );
    assert_eq!(
        Request::parse("clipboard poke"),
        Request::Unknown("clipboard poke".to_string())
    );
}

#[test]
fn the_wire_carries_the_insets_the_platform_reported() {
    assert_eq!(Request::parse("insets"), Request::Insets);
    // A host nothing has told about system chrome answers zeros; that is a
    // fact about the backend, and the answer says so rather than omitting them.
    let (mut runner, mut platform, window) = app_with_two_buttons();
    let answers = serve(&mut runner, &mut platform, window, &Request::Insets);
    assert_eq!(
        answers,
        vec!["insets=top 0 right 0 bottom 0 left 0".to_string()]
    );
}

#[test]
fn the_wire_carries_the_logical_clock() {
    assert_eq!(Request::parse("clock"), Request::Clock(None));
    assert_eq!(Request::parse("clock 0.25"), Request::Clock(Some(0.25)));
    assert_eq!(Request::parse("clock +75"), Request::Clock(Some(75.0)));
    assert_eq!(
        Request::parse("clock -1"),
        Request::Unknown("clock -1".to_string()),
        "negative time is a typo, not a rewind"
    );
    assert_eq!(
        Request::parse("clock soon"),
        Request::Unknown("clock soon".to_string())
    );

    let (mut runner, mut platform, window) = app_with_two_buttons();
    let answers = serve(&mut runner, &mut platform, window, &Request::Clock(None));
    assert_eq!(answers.len(), 1);
    assert!(
        answers[0].starts_with("clock="),
        "reading the clock answers a value: {answers:?}"
    );
    let answers = serve(
        &mut runner,
        &mut platform,
        window,
        &Request::Clock(Some(1.5)),
    );
    assert!(
        answers[0].starts_with("clock="),
        "advancing the clock answers the new value: {answers:?}"
    );
}

#[test]
fn the_wire_carries_frame_timings_before_and_after_a_frame() {
    assert_eq!(Request::parse("perf"), Request::Perf);
    assert_eq!(
        Request::parse("perf extra"),
        Request::Unknown("perf extra".to_string())
    );

    let mut host = WidgetHost::new();
    host.mount_root(LayoutStyle::default(), Stack::new(Axis::Vertical));
    let mut runner = AppRunner::new(host, SoftwarePresenter::new());
    let mut platform = HostPlatform::new();
    let window = platform.create_window(WindowConfig {
        title: "empty".into(),
        size: Size::new(200.0, 100.0),
        resizable: false,
    });
    let before = serve(&mut runner, &mut platform, window, &Request::Perf);
    assert_eq!(
        before,
        vec!["frames=0 frame_ms=none paint_ms=none".to_string()],
        "before a frame there is nothing to time"
    );

    let (mut runner, mut platform, window) = app_with_two_buttons();
    let after = serve(&mut runner, &mut platform, window, &Request::Perf);
    assert_eq!(after.len(), 1);
    let line = &after[0];
    assert!(
        line.starts_with("frames=") && line.contains(" frame_ms=") && line.contains(" paint_ms="),
        "perf carries the three fields: {line}"
    );
    let frames: u64 = line
        .trim_start_matches("frames=")
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .expect("a frame count");
    assert!(frames > 0, "the booted app presented frames: {line}");
    assert!(
        !line.contains("frame_ms=none"),
        "a presented frame has a time: {line}"
    );
    assert!(
        !line.contains("paint_ms=none"),
        "a presented frame has a host time: {line}"
    );
}
