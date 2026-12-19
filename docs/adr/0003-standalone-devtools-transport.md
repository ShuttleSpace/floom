# ADR 0003: Standalone DevTools use a host adapter and a loopback HTTP transport

- Status: accepted
- Date: 2026-12-19
- Context: remediation Phase 4 standalone DevTools

## Context

The in-process panel reads the retained `LiveTree` directly. A browser frontend
cannot: it runs outside the application process and must consume the versioned
wire snapshots already defined by `floom-inspector`. The repository already has
the Elements, Style, Layout, Scene, Performance, and tree probing code, and the
remediation spec requires a host adapter, an independent transport, a web
frontend, and dock/undock plus a separate-window workflow without adding
default-application dependencies or merging crates.

## Decision

Keep the existing in-process panel and protocol 1.0. Add a standalone seam in
the existing `floom-devtools` crate:

- `host::HostAdapter` returns optional protocol snapshots; `SnapshotHost`
  publishes one consistent bundle per refresh, and `ConsoleLog` is a bounded
  host-side console buffer.
- `transport::TcpTransport` serves a small HTTP/1.1 GET protocol on a loopback
  `TcpListener` with no web framework or async runtime. Each session has a
  random bearer token, enforces same-loopback browser origins, supports bounded
  `since=` deltas over a retained frame window, and caps concurrent request
  workers. Each response is one snapshot or the static frontend; the server
  thread is owned by `HttpServer`.
- `web` embeds a dependency-free HTML/CSS/JS frontend with Elements, Styles,
  Layout, Screenshot, Console, and Performance Timeline views. Screenshots are
  raw RGBA protocol bytes drawn to a canvas; PNG export remains a frontend
  concern.
- `floom-inspector` adds additive `ConsoleSnapshot` and `ScreenshotSnapshot`
  types under the same 1.0 protocol. Existing snapshots and compatibility
  rules are unchanged.
- The desktop `run_desktop_with_devtools` loop publishes real runtime snapshots
  when `FLOOM_DEVTOOLS` is set; the dependency-free `floom devtools` CLI opens
  or validates the authenticated session. Ordinary apps keep the panel and open
  no socket.

The feature remains behind the facade's optional `devtools` feature. No new
crate or default app-graph edge is introduced; per-session tokens reuse the
workspace's existing `getrandom` dependency.

## Consequences

- A host can publish snapshots from any render loop, including non-Floom test
  hosts, while the browser frontend stays independent of `LiveTree`.
- The transport is plaintext loopback with a per-session bearer token and
  Origin checks but no TLS; it is not a remote debugging protocol. Embedding
  outside loopback needs a reviewed fronting proxy or a later transport.
- Snapshot bundles are cloned per request and uncompressed RGBA screenshots can
  be large. This is acceptable for a local inspection tool; no hot rendering
  path calls the transport.
- The in-app panel remains the zero-network default. Browser frontend scope is
  intentionally small and vanilla rather than a second application framework.
  Screenshot capture happens only when the opt-in standalone session is active.
