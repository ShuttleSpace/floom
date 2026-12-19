<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Floom 2.0 architecture

Floom 2.0 is a layered workspace: **dependencies point downward only**, and
`scripts/check-architecture-deps.sh` enforces that mechanically. A crate may
depend on its own level and below; an upward edge fails the gate unless it is
allowlisted with a written reason.

This document is the human-readable mirror of that gate. The layer table below
is parsed by `crates/app/floom/tests/docs_parity.rs`, which fails if the two drift
apart — so this page cannot quietly become wrong.

Companion pages: [`EXAMPLES.md`](EXAMPLES.md) (the golden examples) and
[`RELEASE-POLICY.md`](RELEASE-POLICY.md) (what a release has to pass).

## Layer table

| crate | layer | what it owns |
| --- | --- | --- |
| `floom-types` | L0 | engine-neutral value types: geometry, ids, events vocabulary |
| `floom-core` | L1 | the element/widget contract: `Widget`, `WidgetAny`, contexts, semantics vocabulary |
| `floom-runtime-core`, `floom-signal` | L2 | element arena, dirty propagation, task ordering, and the reactive runtime that drives them |
| `floom-layout`, `floom-style`, `floom-text`, `floom-scene`, `floom-virtual`, `floom-accessibility` | L3 | layout engine, style resolution, text shaping, the retained scene, virtualization geometry, the semantics schema |
| `floom-renderer`, `floom-renderer-software`, `floom-renderer-vello`, `floom-renderer-tui`, `floom-renderer-web` | L4 | the renderer ABI plus concrete backends (including one whose target is a character grid rather than pixels, and one that blits a raster buffer to a `<canvas>`). The Skia **recording** side of the ABI — a scene turned into Skia-shaped commands, counting what a real submit path would honour — lives in the `floom-renderer::skia_abi` module |
| `floom-platform`, `floom-platform-desktop`, `floom-platform-android`, `floom-platform-ios`, `floom-platform-harmony`, `floom-platform-embedded`, `floom-platform-web`, `floom-platform-tui`, `floom-ui-events-winit` | L4 | the windowing ABI plus concrete backends (including one whose target is a character grid). `floom-platform-ios` / `floom-platform-harmony` / `floom-platform-embedded` are separate crates, not feature-gated modules on `floom-platform`; the OS-free types and pure logic they share live in `floom-platform::mobile` |
| `floom-native` | L4 | native view composition: capability negotiation, slots, pooling |
| `floom-native-ffi` | L4 | the C ABI for native composition providers: a Swift, Java, C++ or ArkTS provider, driven by Rust |
| `floom-plugin-webview` | L5 | a plugin whose capability is a native web view, with one native half per platform (Objective-C/AppKit, WKWebView, WebView2, WebKitGTK) |
| `floom-plugin-camera`, `floom-plugin-battery`, `floom-plugin-connectivity`, `floom-plugin-device-info`, `floom-plugin-local-auth`, `floom-plugin-location`, `floom-plugin-notifications`, `floom-plugin-sensors`, `floom-plugin-share`, `floom-plugin-vibration`, `floom-plugin-package-info`, `floom-plugin-paths`, `floom-plugin-open-url`, `floom-plugin-file-dialog`, `floom-plugin-prefs`, `floom-plugin-wakelock`, `floom-plugin-network-info`, `floom-plugin-background-work`, `floom-plugin-mdns`, `floom-plugin-secure-storage`, `floom-plugin-tray` | L5 | the capability plugins: one capability each, opt-in by dependency. They live in `crates/ecosystem/plugins/`, their own workspace: the SDK ships none of them and does not build them |
| `floom-platform-android`, `floom-platform-ios` | L4 | mobile OS adapters. `floom-platform-android` carries the JNI bridge (JavaVM/activity + `with_env`), the key-code table and the window-level packages (`clipboard`, `keyboard`, `safe_area`, `system_chrome`) with real JNI implementations. `floom-platform-ios` is a UIKit staticlib with the same packages: `clipboard`/`system_chrome` via objc2, safe-area/keyboard/IME via a C ABI seam fed by the host. The crate that used to hold both (`floom-platform-mobile`) was removed; OS-free types and pure logic live in `floom-platform::mobile` |
| `floom-animation`, `floom-persistence` | L5 | framework services, widget-free by design. `floom-persistence` owns key-value stores (`MemoryStore`, `FileStore`) and versioned `RestorationSnapshot`s — it lived inside `floom-app` until it had more documentation than callers |
| _(design systems)_ | — | `floom-theme`, `floom-design`, `floom-material`, `floom-cupertino`, `floom-fluent` live in the `floom-ui` workspace, which the root workspace `exclude`s. Each DS ships one crate with a per-component feature (`floom-harmony` was removed 2026-11-15). They emit `floom-style` property values rather than paint calls, and their own dependency graph is checked by that workspace's build, not by `scripts/check-architecture-deps.sh`. |
| `floom-widgets`, `floom-widgets-data` | L6 | widgets: Tier-0 primitives, controls, composites, data widgets |
| `floom-app` | L7 | the headless app shell: `WidgetHost`, `AppRunner`, input routing, semantics publication |
| `floom-testkit`, `floom-snapshot`, `floom-dsl`, `floom-hot-reload`, `floom-inspector`, `floom-devtools`, `floom-gallery`, `floom-accuracy`, `floom-tsx` | L8 | tooling and compilers — **not** shipped in an application binary. (`floom-codegen`, the native-glue compiler, and `floom-ui-ir`, the versioned UI IR, are folded into `floom-dsl` as its `codegen` and `ui_ir` modules; the Phase-25 agent protocol is folded into `floom-accuracy` as its `agent` module) |
| `floom`, `floom-cli`, `floom-mcp` | L9 | the public facade, the scaffolder that targets it, and the MCP adapter that drives a running app: `floom::prelude`, feature bundles. It aggregates the tooling tier too, which is why it sits above L8 even though it *is* shipped. |

The editor is a satellite rather than an L5 member: the single `floom-editor`
package at `crates/ecosystem/floom-editor/floom-editor` owns its model as
`floom_editor::core` and exposes the `text_editor()` / `TextEditor` API.

## Dependency diagram

```text
L9  facade/tools  floom, floom-cli, floom-mcp
L8  tooling       floom-testkit, floom-snapshot, floom-dsl, floom-tsx,
                  floom-hot-reload, floom-inspector, floom-devtools, floom-gallery, floom-accuracy
L7  app shell     floom-app
L6  widgets       floom-widgets, floom-widgets-data
L5  services      floom-animation, floom-persistence; capability plugins
L4  ABIs/backends floom-renderer{,-software,-vello,-tui,-web},
                  floom-platform{,-desktop,-android,-ios,-harmony,-embedded,-web,-tui},
                  floom-ui-events-winit, floom-native, floom-native-ffi
L3  presentation  floom-layout, floom-style, floom-text, floom-scene,
                  floom-virtual, floom-accessibility
L2  runtime       floom-runtime-core, floom-signal
L1  contract      floom-core
L0  types         floom-types
```

Arrows point down. The layer table above is authoritative; `floom` is the
public facade at L9.

## Standalone DevTools

The in-process devtools panel reads the retained tree directly. The standalone
path in the same `floom-devtools` crate is a separate boundary: a
`HostAdapter` publishes `floom-inspector` protocol snapshots (`HostSnapshots`,
with optional data preserved as `null`), a loopback HTTP `TcpTransport` serves
them and an embedded browser frontend, and the static frontend renders the
Elements, Styles, Layout, Screenshot, Console, and Performance Timeline views.
The transport owns no render state and uses the workspace's existing JSON and
token-generation dependencies. A validated session publishes real desktop
runtime snapshots when `FLOOM_DEVTOOLS` opts in; `floom devtools` opens or
checks that authenticated loopback session. It stays behind the facade's
optional `devtools` feature and never enters the default application graph. See
[ADR 0003](adr/0003-standalone-devtools-transport.md) and
[api/standalone-devtools.md](api/standalone-devtools.md).

## Component gallery

`floom-gallery` is an L8 devtools crate that mounts real Material, Cupertino and
Fluent component fixtures through the same pinned layout, scene and software or
web presenter paths as applications. `PreviewHost` is a reusable stateful
preview seam (selection, editable controls, environment), `floom_snapshot`
provides deterministic pixel goldens, and an optional loopback HTTP server plus
embedded frontend expose the gallery for interactive preview and PNG export. It
does not enter the facade default graph and does not depend on a business app.
See [ADR 0004](adr/0004-component-gallery-preview-host.md) and
[api/component-gallery.md](api/component-gallery.md).

## Outside the root workspace

- `examples/*` are leaf applications built by the root workspace;
  `examples/floom-plugin-demo` has its own workspace and is excluded.
- `crates/vendor/*` holds pinned upstream forks and is excluded.
- `crates/ecosystem/*` holds the three satellite workspaces (`floom-ui`,
  `floom-editor`, `plugins`). The capability plugin crates are listed at L5
  because the architecture gate loads that workspace's metadata as a second
  source. The `floom-editor` and `floom-ui` design-system crates are checked by
  their own builds.

## The three ABIs

The layering exists so that the parts with the most platform-specific code are
replaceable without touching the parts with the most logic:

- **Renderer ABI (`floom-renderer`)** — a scene in, pixels out. Widgets name the
  ABI, never a backend; `floom-app` is the one crate allowed to name both.
- **Platform ABI (`floom-platform`)** — windows, surfaces, clipboard, menus.
  Same rule: widgets never name a backend.
- **Native ABI (`floom-native`)** — embedding an OS view. A provider declares
  capabilities, and the controller *negotiates* a composition mode per
  participant; a mode the backend cannot do is downgraded, never silently
  granted (a participant granted an impossible mode draws nothing, which looks
  exactly like a participant that was never asked for).

## Contributor guide

### Add a widget

1. Implement `floom_core::Widget` (+ `WidgetAny` for anything that lives in a
   type-erased tree) in `crates/widgets/floom-widgets`, or in a sibling crate if it is
   a data/media widget.
2. Keep it renderer- and platform-neutral: the gate fails a widget crate that
   names a concrete backend or an OS crate. Paint through `PaintContext`;
   declare semantics through `SemanticsHint`.
3. Re-export it from the crate root, and — if it belongs in the beginner
   surface — add it to `floom::prelude` *and* to the inventory test
   (`crates/app/floom/tests/prelude_surface.rs`).
4. Test it with the shared harness (`floom-widgets::testkit`:
   `AllocatingCreateContext`, `RecordingUpdateContext`, `SceneRecorder`,
   `dispatch`) — do not hand-roll recorders.

### Add a renderer or platform backend

1. Implement the ABI trait from `floom-renderer` (or `floom-platform`) in a new
   `crates/floom-renderer-<name>` / `crates/floom-platform-<name>` crate.
   A renderer answers `capabilities()` with what it can actually draw, and a
   platform answers `capabilities()` with what it can actually do — a
   capability that is claimed and not honoured is worse than one that is
   missing, so both defaults are pessimistic.
2. Register it in **three** places: the root `Cargo.toml` `members` list, the
   same file's `default-members` list, and the `LAYERS` table in
   `scripts/check-architecture-deps.sh`. (If you add a whole new top-level
   directory, add it to `LIB_DIRS` in that script too — the completeness guard
   only walks the directories listed there, and an unlisted directory is
   checked by nobody.)
3. Add the contract suite: backends are verified against the ABI's own tests,
   not only against their own.
4. Expose it as a facade feature bundle so an app opts in and nothing else links
   it (see `floom`'s `renderer-gpu` / `desktop`).

### Add a native plugin

Two contracts, for two different things.

**A capability that is a query** — a sensor, a battery level — uses the
plugin's own four-function C ABI: `native/common/floom_<name>.h`, with the
native half implementing it and the Rust half calling it. `floom create
--plugin` scaffolds the whole thing.

**A capability that is a native view** — a camera preview, a web view, a
video — additionally implements the provider ABI:
`crates/native/floom-native-ffi/include/floom_native_provider.h`. It is a versioned
struct of function pointers rather than four named symbols, because a provider
is an instance per window and carries a `self` pointer. `floom-native-ffi`'s
`CProvider` presents such a provider as an ordinary Rust `NativeViewProvider`,
so the controller's lifecycle invariants apply to a Swift or Java provider
exactly as they apply to a Rust one. `floom create --plugin` writes the
header next to the plugin's own.

For a provider written in Rust, see `examples/floom-native-plugin`, which
writes one and then proves negotiation, lifecycle and pooling. A provider
advertises only what it can actually do; the host downgrades requests to the
advertised set.

### Add a crate

Beyond the three registrations above: keep dependencies downward, do not name
concrete backends from below L4, and update `docs/architecture.md` — the
parity test will fail until you do.

### Add an example

Add `examples/floom2-<topic>/`, make it run headless and assert the invariant
it demonstrates, then document it in `docs/examples.md`. The parity test
requires both directions: no undocumented example, no documented example that
does not exist.
