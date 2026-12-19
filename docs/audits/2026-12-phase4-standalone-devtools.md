<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Floom Phase 4 — Standalone DevTools Report

Date: 2026-12-19. Baseline: Phase 3 commit `1902a727`. Follow-up verified against
Phase 5 commit `c75f7523`; Phase 4 is complete at the behavioral level below,
with the limits listed under unverified items.

Scope: Phase 4 of the remediation spec — retain the versioned
`floom-inspector` protocol and the optional in-app panel, and add a host-adapter,
secure loopback transport, browser frontend, real desktop wiring, and a CLI
entry path for standalone DevTools.

## 审计发现

- Phase 2 left `floom-inspector` as the protocol and `floom-devtools` as the
  headless inspector plus in-app panel. There was no host-facing snapshot
  adapter, no independent transport, and no browser frontend.
- The first Phase 4 cut had the transport and frontend but did not connect a
  real desktop frame loop, had no session authentication, no delta transfer,
  no bounded-client limit, and no CLI path. Review of `docs/progress.md` §47 and
  the original audit exposed those gaps; this follow-up closes them without
  changing the layering decision or adding a crate.
- The facade `default` feature remains `[]`; `floom-devtools` remains optional
  behind `devtools`, and `floom-gallery` remains an L8 devtools crate.

## 修改文件

- 协议与传输：
  - `crates/devtools/floom-inspector/src/console.rs`
  - `crates/devtools/floom-inspector/src/screenshot.rs`
  - `crates/devtools/floom-inspector/src/error.rs`
  - `crates/devtools/floom-inspector/src/lib.rs`
  - `crates/devtools/floom-inspector/tests/protocol.rs`
  - `crates/devtools/floom-devtools/src/host.rs`
  - `crates/devtools/floom-devtools/src/transport.rs`
  - `crates/devtools/floom-devtools/src/web.rs`
  - `crates/devtools/floom-devtools/src/web/app.html`
  - `crates/devtools/floom-devtools/src/lib.rs`
  - `crates/devtools/floom-devtools/tests/standalone.rs`
- 真实应用接线与 CLI：
  - `crates/app/floom/src/lib.rs`
  - `crates/app/floom-cli/src/main.rs`
  - `crates/app/floom-cli/src/devtools.rs`
- 文档与架构决定：
  - `docs/adr/0003-standalone-devtools-transport.md`
  - `docs/api/standalone-devtools.md`
  - `docs/architecture.md`
  - `docs/developer-experience.md`
  - `docs/progress.md`

## 架构变化

- Added `HostAdapter` / `SnapshotHost` / `ConsoleLog`, frame/timestamp metadata,
  bounded 64-frame change masks and `changed_since` incremental snapshots.
- `TcpTransport` now binds loopback only, creates a random per-session bearer
  token and session id, checks `Origin`, enforces protocol headers, caps
  concurrent request workers (default 8, `503` over limit), bounds request
  headers and drains rejected sockets so clients observe the response.
- `HostSnapshots` publishes tree, styles, layout, scene, scene lines,
  performance, console and raw RGBA screenshot snapshots; absent fields remain
  `null`. The embedded frontend consumes incremental updates and shows
  `Session disconnected` or protocol errors.
- `run_desktop_with_devtools` opts in through `FLOOM_DEVTOOLS=1` (or a literal
  loopback `HOST:PORT`), publishes the real presented frame's tree, style,
  layout, scene, profiler performance, presenter screenshot, and transport
  console events after pumping. It opens no socket when the env is unset.
- The dependency-free `floom devtools` CLI validates an authenticated session,
  prints its session/frame/published fields, reports unauthorized, incompatible
  protocol and stopped-session errors, and can open the frontend (`--open`).
- No crate merged, removed, split, or moved between layers. The in-app panel
  remains optional. ADR: `docs/adr/0003-standalone-devtools-transport.md`.

## 新增依赖和许可证

No new crate was added. `floom-devtools` now declares the workspace's already
locked `getrandom = "0.3"` to generate per-session tokens (Cargo.lock adds the
dependency edge). Its license is `MIT OR Apache-2.0`. All affected workspace
crates remain MIT-licensed. Transport, CLI client and HTTP server use the
standard library; JSON serving uses the existing workspace `serde_json`.

## 执行命令与验证证据

```text
cargo fmt --all --check
-> passed

cargo clippy -p floom-inspector -p floom-devtools -p floom --features floom/devtools --all-targets --offline -- -D warnings
-> passed

cargo clippy -p floom-cli --all-targets --offline -- -D warnings
-> passed

cargo test -p floom-devtools -p floom-inspector -p floom-cli --offline
-> passed: floom-cli 144 unit + 3 artifacts; floom-devtools 8 inspector + 27 panel +
   16 pick + 10 profiler + 22 readouts + 6 standalone + 22 tree; floom-inspector 11 protocol

cargo test -p floom --features devtools --offline
-> passed: 4 unit, 5 acceptance, 24 devtools_integration, 7 docs_parity, 5 feature_graph,
   3 host_api, 7 prelude_surface and other suites; no failures

bash scripts/check-architecture-deps.sh
-> PASS (no new forbidden edges)

python3 scripts/check-dependency-policy.py
-> ok: default app graph has no tooling or concrete backend

python3 scripts/check-workspace-governance.py
-> ok: 86 packages across 4 workspaces, metadata/CI coverage intact

bash scripts/check-size-budgets.sh
-> PASS: headless-floor 539920 B (+0.4%), desktop-gpu 12882240 B (+0.6%),
   full-app 14458880 B (+3.8%), desktop-software 6537160 B (+0.9%) within +10%

./scripts/gate.sh (Rust 1.99.1)
-> gate: 33 passed, 0 skipped, 0 failed
```

Real macOS verification (2026-12-19, Rust 1.99.1 build):
- Launched `FLOOM_DEVTOOLS=127.0.0.1:0 ./target/debug/floom-showcase`.
- App printed `floom: devtools on http://127.0.0.1:62731/?token=... (session ...)`.
- `./target/debug/floom devtools --at <url>` reported session, frame 95, protocol
  1.0 and published fields; `/api/snapshots` returned a 48-node tree, 126 scene
  lines, and a 2360x1640 RGBA screenshot (15,481,600 bytes), plus styles, layout,
  performance and console.
- Unauthenticated `/api/health` returned `401`; wrong token, `--protocol 2.0`
  (426), and after killing the app (`Connection refused`) each produced an
  explicit CLI error and exit 1. Reconnect after relaunch was not separately
  automated.
- Standalone loopback tests cover frontend serving, every snapshot endpoint,
  null fields, publish/replace, 404/405, unauthorized/foreign-origin/protocol
  responses, bounded connections and port release.

## 性能与体积变化

No ordinary application hot path was changed. The opt-in desktop session copies
the presenter capture and publishes snapshots once per presented frame; without
`FLOOM_DEVTOOLS` it allocates nothing and opens no socket. The HTTP transport is
pull-based, snapshots are cloned only for requests, delta history retains 64
frame masks, and concurrent workers are capped. Release-size comparison remains
inside every budget; the largest delta is +3.8% on full-app against the
checked-in local baseline (prior Phase 5 changes included).

## 未验证事项

- Browser-engine interaction behavior was not clicked through in this follow-up
  (Dock/Undock state persistence, canvas PNG export, JS timeline rendering and
  the `Session disconnected` banner in a live browser); HTML/JS contracts and
  HTTP responses are tested, and prior Phase 5 headless Chrome checks are
  separate.
- Cross-platform CI was not run for this follow-up; only this macOS host and
  Rust 1.99.1 tests were run. No `floom-inspector` semver release was cut.
- Screenshot capture is verified only on the macOS Vello desktop path; other
  desktop/mobile hosts have no direct standalone-session proof here.

## 剩余风险

- The frontend is intentionally vanilla and small; browser-specific layout and
  large screenshot payload performance are not covered by a browser harness.
- The transport is plaintext loopback with bearer-token and loopback-Origin
  checks, but no TLS or non-browser client attestation; it must not be exposed
  publicly. A later transport may front it with TLS/reverse proxy.
- Snapshot capture is synchronous on the devtools-presented frame boundary and
  copies raw RGBA; high-resolution sessions may consume noticeable transient
  memory despite bounded request concurrency.
- `floom devtools` requires the app to opt in with `FLOOM_DEVTOOLS`; it does not
  attach to an arbitrary process. Discovery is URL-based (printed by the app or
  passed with `--at`).
