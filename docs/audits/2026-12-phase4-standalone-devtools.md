<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Floom Phase 4 — Standalone DevTools Report

Date: 2026-12-19. Baseline: Phase 3 commit `1902a727`.

Scope: Phase 4 of the remediation spec — retain the versioned
`floom-inspector` protocol and the optional in-app panel, and add a
host-adapter/transport/browser-frontend path for standalone DevTools. Phase 5
(Component Gallery) is not marked complete.

## 审计发现

- Phase 2 left `floom-inspector` as the only protocol and `floom-devtools` as
  the headless inspector + in-app panel. There was no host-facing snapshot
  adapter, no independent transport, and no browser frontend; the protocol had
  tree/style/layout/scene/performance snapshots but no console or screenshot
  payload types.
- The facade `default` feature is `[]`; `floom-devtools` is gated behind the
  optional `devtools` feature. Adding standalone support inside the existing
  crates preserves that boundary instead of creating a new architecture layer.

## 修改文件

- 协议与传输（新增/修改）：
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
- 文档与架构决定：
  - `docs/adr/0003-standalone-devtools-transport.md`
  - `docs/api/standalone-devtools.md`
  - `docs/architecture.md`
  - `docs/developer-experience.md`
  - `docs/progress.md`

## 架构变化

- Added the `HostAdapter` / `SnapshotHost` / `ConsoleLog` seam,
  `TcpTransport` / `HttpServer` loopback HTTP transport, and embedded vanilla
  web frontend inside existing `floom-devtools`; added additive
  `ConsoleSnapshot` and `ScreenshotSnapshot` protocol DTOs under protocol 1.0.
- No crate merged, removed, split, or moved between layers. The existing
  in-process `DevtoolsPanel` remains optional.
- ADR: `docs/adr/0003-standalone-devtools-transport.md`.

## 新增依赖和许可证

No new crate or dependency was added, and `Cargo.lock` is unchanged. The
transport and server use the standard library; JSON/HTML serving reuses the
workspace's existing `serde_json` dependency. All affected workspace crates are
MIT-licensed.

## 执行命令与验证证据

```text
cargo fmt --all --check
-> passed

cargo clippy -p floom-inspector -p floom-devtools --all-targets --offline -- -D warnings
-> passed

cargo test -p floom-inspector -p floom-devtools --offline
-> passed: floom-inspector 11 protocol tests; floom-devtools 109 tests
   (basis: 8 inspector + 27 panel + 16 pick + 10 profiler + 22 readouts + 4 standalone + 22 tree)

cargo test -p floom --test docs_parity --offline --quiet
-> 7 passed

cargo check -p floom --all-features --offline
-> passed

bash scripts/check-size-budgets.sh
-> PASS: headless-floor 537560 B (+0.0%), desktop-gpu 12850960 B (+0.4%),
   full-app 14117712 B (+1.4%), desktop-software 6499912 B (+0.3%)

bash scripts/gate.sh fmt dependencies module-paths tests-assert links parity gates release public-api arch
-> gate: 10 passed, 0 skipped, 0 failed
```

Standalone tests start a real `TcpTransport` on `127.0.0.1:0`, exercise the
embedded frontend and every snapshot endpoint, verify absent data is `null`,
publish/replace bundles through the shared host, check HTTP 404/405, and prove
shutting the server releases the loopback port. Protocol tests pin
`ConsoleSnapshot` and `ScreenshotSnapshot` JSON round trips/validation. The
dependency-policy gate confirms no tooling entered the facade default graph.

## 性能与体积变化

No render-loop or application hot path was changed; the transport is pull-based
HTTP and snapshots are cloned only on a devtools refresh. The optional crates
were not added to the default app graph. Release-size comparison is within
budget (largest delta +1.4% full-app, compared with the checked-in local
baseline).

## 未验证事项

- No browser engine interaction run (headless/manual Chrome click-through of
  Dock/Undock, the separate window, canvas draw, or JS timeline rendering); the
  frontend HTML/scripts are exercised only as the HTTP body and by static
  contract assertions.
- No real application has wired `SnapshotHost` to a live frame loop yet; the
  transport/host lifecycle is verified with real loopback sockets and test
  snapshots, not with a production window + screenshot capture.
- No `floom-inspector` semver release was cut; protocol additions are additive
  under the existing 1.0 compatibility rule but no external client was tested.
- No cross-platform CI run was triggered in this phase; only this macOS host
  gate subset and Rust 1.99.1 tests were run.

## 剩余风险

- The frontend is intentionally a small vanilla page; browser-specific layout
  behavior, tab/selection state, and large screenshot RGBA payload performance
  are not yet covered by an automated browser harness.
- The loopback transport has no authentication/TLS and handles one request at a
  time; it is intended for local development only, not remote exposure.
- Live host integration (including a real screenshot capture source and
  console forwarding from the application) remains a follow-up wiring task;
  the API explicitly keeps missing data `null` rather than fabricating it.
