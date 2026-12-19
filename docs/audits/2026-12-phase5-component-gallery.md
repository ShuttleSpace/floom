# Floom Phase 5 — Component Gallery Report

Date: 2026-12-19. Baseline: Phase 4 commit `20145a7e`.

Scope: Phase 5 of the remediation spec — a standalone Component Gallery built
from the real widgets and renderers, with a deterministic Preview Host,
property/theme/design-system edits, PNG export, golden regression, and an
interactive web surface. This report does not mark app-runtime browser
interaction as verified.

## 审计发现

- The showcase's existing `Gallery` page was a hand-written catalog of themed
  widget examples (`examples/floom-showcase/src/gallery/`) rather than a
  reusable gallery/preview system. The six representative families
  (`Button`, `Text`, `TextInput`, `Checkbox`, `Card`, `List`) were available
  as real Material/Cupertino/Fluent widgets.
- `floom-testkit` already boots a deterministic software `TestApp`; the
  software presenter and snapshot crate already provide RGBA snapshots, PNG
  writing, and `assert_pixels` goldens. The gallery reuses those paths instead
  of adding another renderer.
- A standalone gallery belongs in the devtools tier (L8), not in the facade's
  default dependency graph.

## 修改文件

- 新 crate `crates/devtools/floom-gallery`:
  - `Cargo.toml`
  - `src/lib.rs`, `src/catalog.rs`, `src/fixtures.rs`, `src/host.rs`,
    `src/render.rs`, `src/server.rs`, `src/gallery.html`
  - `src/bin/floom-gallery.rs`
  - `tests/gallery.rs`
  - `snapshots/gallery-button.png`, `snapshots/gallery-text.png`,
    `snapshots/gallery-text-input.png`, `snapshots/gallery-checkbox.png`,
    `snapshots/gallery-card.png`, `snapshots/gallery-list.png`
- `crates/devtools/floom-testkit/src/lib.rs` — added deterministic-font
  configuration support used by the Preview Host while keeping ordinary
  `TestApp::new` behavior unchanged.
- Workspace and gates: `Cargo.toml`, `scripts/check-architecture-deps.sh`,
  `scripts/gate.sh`, `.github/workflows/ci-core.yml`.
- Documentation: `docs/adr/0004-component-gallery-preview-host.md`,
  `docs/api/component-gallery.md`, `docs/architecture.md`,
  `docs/developer-experience.md`, `docs/progress.md`, this report.

## 架构变化

- New L8 crate `floom-gallery`; `floom-gallery` depends on widgets, design
  systems, app, renderers, snapshot and testkit for preview/golden work.
  No facade feature, default feature, or ordinary application dependency was
  added. The dependency policy and architecture gate allow only the L8 devtools
  boundary.
- `PreviewHost` is the single seam: catalog selection + environment
  (`theme`, `design_system`, `renderer`, `scale`, deterministic fonts) →
  `PreviewFrame` (physical RGBA, scene, semantics, capabilities, diagnostics,
  pixel/scene/semantics hashes, PNG export). A loopback HTTP server exposes
  the catalog, HTML UI, and rendered frames.
- `PreviewRenderer::Software` uses the existing `TestApp` +
  `SoftwarePresenter`; `PreviewRenderer::Web` uses the existing
  `floom-renderer-web::WebPresenter` with a `FakePlatform`/headless runner.
  Effects a selected renderer cannot draw are reported in diagnostics rather
  than approximated.

## 新增依赖和许可证

- Workspace crate dependency only: `floom-gallery` (version `0.2.0`,
  workspace license MIT). Existing internal crates are reused: core, types,
  widgets, app, platform, layout, text, core-theme, material, cupertino,
  fluent, renderer, renderer-software, renderer-web, snapshot, testkit.
- No new third-party dependency; `serde`/`serde_json` were already workspace
  dependencies. `cargo metadata`/governance reports root workspace packages at
  43 non-example crates, 86 packages across 4 workspaces, 3 satellites MIT.

## 验证与结果

- `cargo fmt --all` and `cargo fmt --all --check` passed.
- `cargo test -p floom-gallery -p floom-testkit --offline` passed: gallery 8
  integration tests; testkit 11 integration tests + 1 doctest.
- `cargo clippy -p floom-gallery -p floom-testkit --all-targets --offline -- -D warnings`
  exited 0.
- `cargo test -p floom --test docs_parity --offline --quiet` passed (7 tests).
- `bash scripts/check-architecture-deps.sh` → PASS.
- `python3 scripts/check-dependency-policy.py` → ok, default app graph has no
  tooling or concrete backend.
- `python3 scripts/check-workspace-governance.py` → ok, 86 packages / 4
  workspaces.
- `bash scripts/check-size-budgets.sh` → PASS; headless-floor 537560 (+0.0%),
  desktop-gpu 12850960 (+0.4%), full-app 14117712 (+1.4%), desktop-software
  6499912 (+0.3%), all under +10%.
- Full `bash scripts/gate.sh` (Rust 1.99.1) → 33 passed, 0 skipped, 0 failed
  (including fmt, clippy, test, doc, gpu 12 pixel tests, arch, governance,
  dependencies, resources, golden, platform-evidence, public-api, parity).
- Static frontend script extraction checked with `node --check` (exit 0).
- Manual loopback smoke before the final clippy pass verified `/` HTML,
  `/api/catalog` JSON, `/api/render` PNG for all fixtures, and 400 for missing
  component. The integration test also drives the server and checks headers,
  PNG signature/terminator, and error statuses.
- Headless Chrome (`--dump-dom` and `--screenshot` against a live loopback
  server) loaded the gallery, executed fetch/catalog code, listed all six
  components, and rendered the default Button frame in the page (screenshot
  `/tmp/gallery-p5.png`, not committed). Scripted clicks and download-button
  interaction were not automated.

## 未验证事项与风险

- Browser initial load/fetch/render was confirmed in headless Chrome; scripted
  control clicks, theme/property changes through the UI, and the download
  button's browser file-save behavior remain unautomated. The underlying
  host/server/golden tests cover those state changes and PNG export.
- `PreviewRenderer::Web` boots the existing headless `WebPresenter`, not a
  browser WebGL canvas; parity is tested on the shared software path.
- Default previews use a deterministic Ahem fixture font for reproducible
  goldens; `--system-fonts` is available for host-font previews but has no
  committed golden baseline.
- The gallery is a devtools binary/library, not wired into the facade or the
  ordinary showcase navigation. The existing showcase Gallery remains intact.
- Goldens are exact PNG comparisons for the six fixtures; changes to widget
  metrics, fonts, or platforms require intentional `UPDATE_SNAPSHOTS=1`
  regeneration on the same toolchain.
- Loopback HTTP has no authentication or CORS policy beyond same-origin use;
  bind to `127.0.0.1` and do not expose it on a network interface.
