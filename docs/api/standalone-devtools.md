# Standalone DevTools API

The standalone devtools serve the existing `floom-inspector` snapshot protocol
over a loopback HTTP transport. They are compiled only when the optional
`devtools` feature of `floom` or a direct `floom-devtools` dependency is used;
the default `floom` feature graph contains no devtools crate.

## Host side

```rust,ignore
use std::sync::Arc;
use floom_devtools::{HostAdapter, HttpServer, SnapshotHost, TcpTransport};

// The application publishes protocol snapshots once per rendered frame.
let host = Arc::new(SnapshotHost::new());
let server: HttpServer = TcpTransport::bind("127.0.0.1:0")?
    .serve(host.clone())?;

// Later, after filling a `HostSnapshots` bundle:
host.publish(snapshots);
println!("devtools: {}", server.url());
```

- `HostAdapter` has one optional snapshot method per panel; missing data is
  served as JSON `null`, never synthesized.
- `SnapshotHost` is a thread-safe shared cell updated with `publish` or
  `update`; `ConsoleLog` is a bounded buffer producing `ConsoleSnapshot`.
- `TcpTransport::bind` accepts a socket address and serves either a concrete
  `Arc<A>` adapter or a type-erased `Arc<dyn HostAdapter>`. Dropping or
  `shutdown`ing `HttpServer` stops the accept thread and releases the port.

## HTTP endpoints

All routes are `GET` and return UTF-8 JSON except `/` and `/index.html`, which
return the embedded frontend.

| Path | Body |
| --- | --- |
| `/api/snapshots` | object with `tree`, `styles`, `layout`, `scene`, `performance`, `console`, `screenshot`; absent values are `null` |
| `/api/tree`, `/api/styles`, `/api/layout`, `/api/scene` | one snapshot or `null` |
| `/api/performance`, `/api/console`, `/api/screenshot` | one snapshot or `null` |
| `/api/health` | `{"ok":true}` |

Unknown routes return `404`; non-`GET` requests return `405`.

## Browser frontend and window modes

The embedded page has Elements, Styles, Layout, Screenshot, Console, and
Performance Timeline tabs and refreshes once per second. Its `Dock` and
`Undock` buttons set `data-mode="docked"` (narrow side panel) or
`data-mode="undocked"`, and `Open Window` opens the same page in a separate
browser window. The Screenshot tab draws the host's RGBA bytes directly onto a
canvas.

## Limits

The transport is loopback HTTP/1.1 only, has no TLS, authentication, or
websocket push, and is not a hosted browser application. The screenshot payload
is uncompressed RGBA on the wire; PNG export is performed by the browser, not
encoded by the protocol crate. Live per-node picker integration from the
in-process panel is not part of this standalone protocol.
