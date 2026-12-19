# Standalone DevTools API

The standalone DevTools serve the versioned `floom-inspector` 1.0 snapshot
protocol over a loopback HTTP/1.1 transport. They are compiled only when the
optional `devtools` feature of `floom` or a direct `floom-devtools` dependency is
used; the default `floom` feature graph contains no devtools crate.

## Host side

```rust,ignore
use std::sync::Arc;
use floom_devtools::{HostSnapshots, SnapshotHost, TcpTransport};

let host = Arc::new(SnapshotHost::new());
let transport = TcpTransport::bind("127.0.0.1:0")?;
let server = transport.serve(host.clone())?;

// Once per presented frame: publish the observed host snapshots.
host.publish_frame(frame_id, timestamp_ns, snapshots);
println!("devtools: {}", server.authenticated_url());
```

- `HostAdapter` has one optional snapshot method per panel (tree, styles,
  layout, scene, performance, console, screenshot), plus `frame_id`,
  `timestamp_ns`, and `changed_since`. Missing data is served as JSON `null`,
  never synthesized.
- `SnapshotHost` is a thread-safe cell. `publish`, `update`, and `publish_frame`
  record the frame and a bounded 64-frame change mask; `changed_since` returns
  changed field names for the retained window, an empty list for the current
  frame, or `None` when a full snapshot is required. `ConsoleLog` is a bounded
  buffer producing `ConsoleSnapshot`.
- `TcpTransport::bind` accepts a loopback address only. `serve` accepts either a
  concrete `Arc<A>` adapter or a type-erased `Arc<dyn HostAdapter>` and returns
  `HttpServer`; dropping or `shutdown`ing it stops the accept thread and
  releases the port. `TcpTransport::with_max_connections` caps concurrent
  workers (default 8); excess clients receive `503` rather than unbounded
  threads or memory.
- `run_desktop_with_devtools` wires a real desktop application when
  `FLOOM_DEVTOOLS` is set: `1`, `true`, or `on` binds `127.0.0.1:0`, a literal
  loopback `HOST:PORT` is also accepted, and unset/`0`/`false`/`off` leaves the
  transport off. It publishes real tree/style/layout/scene/performance,
  presenter screenshot pixels, console lifecycle/transport events, and the
  presented frame id after each pumped frame. Outside this opt-in, no socket is
  opened.

## Authentication and security

Every request needs the per-session bearer token, supplied either as the page
query `?token=<token>` or as `Authorization: Bearer <token>`. A missing or wrong
token returns `401` with `WWW-Authenticate: Bearer`; a foreign browser `Origin`
returns `403`. The session prints its authenticated URL as
`floom: devtools on http://127.0.0.1:PORT/?token=... (session ID)`.

Clients may send `X-Floom-Protocol: major.minor`; malformed or incompatible
versions return `400`/`426` with an explicit message instead of data. Responses
carry `X-Floom-Protocol`, `X-Floom-Session`, and restrictive security headers.
The socket binds loopback only; it is not a remote debugging transport. TLS and
Origin/referrer verification for non-browser clients are not provided.

## HTTP endpoints

All routes are `GET` and return UTF-8 JSON except `/` and `/index.html`, which
return the embedded frontend.

| Path | Body |
| --- | --- |
| `/api/snapshots` | object with `tree`, `styles`, `layout`, `scene`, `performance`, `console`, `screenshot`, plus `protocol`, `session_id`, `frame_id`, `timestamp_ns`; absent values are `null` |
| `/api/snapshots?since=N` | changed fields in the retained frame window, with `incremental:true` and `changed:[...]`; full snapshot if `N` is outside history; `400` if malformed |
| `/api/tree`, `/api/styles`, `/api/layout`, `/api/scene` | one snapshot or `null` |
| `/api/performance`, `/api/console`, `/api/screenshot` | one snapshot or `null` |
| `/api/health` | `{"ok":true}` |

Unknown routes return `404`; non-`GET` requests return `405`.

## Browser frontend and CLI

The embedded page has Elements, Styles, Layout, Screenshot, Console, and
Performance Timeline tabs and refreshes once per second (incrementally when
the server supports it). Its `Dock` and `Undock` buttons set
`data-mode="docked"` or `data-mode="undocked"`, and `Open Window` opens the same
page in a separate browser window. The Screenshot tab draws the host's RGBA
bytes onto a canvas. When the app stops answering, the status reads
`Session disconnected`; a protocol mismatch is shown explicitly.

With the app started as `FLOOM_DEVTOOLS=1 <app>`, use the dependency-free CLI:

```text
floom devtools --at 'http://127.0.0.1:PORT/?token=...' --open
floom devtools --at 127.0.0.1:PORT --token TOKEN
```

`--open` launches the authenticated URL in the default browser; otherwise the
CLI validates the session and prints its session id, frame id, and published
snapshot fields. A stopped app, wrong token, foreign host, or protocol mismatch
produces an explicit error.

## Limits

The transport is loopback HTTP/1.1 only, with no TLS or websocket push. The
screenshot payload is uncompressed RGBA on the wire; PNG export is performed by
the browser, not encoded by the protocol crate. `floom devtools` connects to an
app that enabled the opt-in session; it does not attach to an arbitrary process.
Per-node picker integration from the in-process panel is not part of this
standalone protocol.
