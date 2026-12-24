<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floom Authors -->

# Floom

**English** | [简体中文](README.zh-CN.md)

A native Rust UI library with fine-grained reactivity and great ergonomics

[![CI core](https://github.com/ShuttleSpace/floom/actions/workflows/ci-core.yml/badge.svg)](https://github.com/ShuttleSpace/floom/actions/workflows/ci-core.yml)
[![MSRV 1.91](https://img.shields.io/badge/MSRV-1.91-orange.svg)](Cargo.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Floom builds native desktop, mobile and embedded interfaces from a retained widget tree. You describe the tree once in Rust, keep it alive, and update it through the host when state changes. Rendering goes through [vello](https://github.com/linebender/vello) on wgpu, with a CPU rasteriser, a terminal grid and a canvas backend for cases where a GPU or a window is not available.

Floom continues the [Floem](https://github.com/lapce/floem) project, with thanks to the Floem authors and contributors.

_The project is still maturing (currently 0.2.0). We will make occasional breaking changes and add missing features on our way to v1._

> **Naming and availability.** The package owned by an unrelated project on crates.io is named `floom`. The 1.0 distribution name for this library is **`flooming`**, while the Rust import crate stays `floom` (`use floom::prelude::*`). There is no crates.io release yet — depend on this repository (path or git) until the publication switch lands. Details: [docs/release-policy.md](docs/release-policy.md#naming--decided-for-10-2026-12-18).

## Features

- **Native rendering, several backends.** [vello](https://github.com/linebender/vello) on wgpu (Metal / Vulkan / GL / WebGPU) is the GPU path. A CPU rasteriser (`floom-renderer-software`) covers machines without a usable GPU, a character-grid backend (`tui`) runs in a terminal, and a `<canvas>` blit covers the web target. There is no browser runtime and no Skia submit path — Skia exists only as a command recorder that counts what a real submit path would honour. Per-backend coverage: [docs/renderer-backend-support.md](docs/renderer-backend-support.md).
- **Cross-platform.** macOS, Linux and Windows open real windows in CI; the iOS simulator is built, installed and launched in CI; Android and OpenHarmony are emulator-tested. Web and embedded are target-gated. Current per-target status, including what is device-gated: [docs/platforms.md](docs/platforms.md) and [docs/gates/](docs/gates/).
- **Retained widget tree.** `build` runs once. Widgets stay mounted and you mutate or remount them through the host, so a view function is never re-run on every state change.
- **Fine-grained reactivity.** The `floom::reactive` surface (built on `floom-signal`) provides signals and scopes; `SyncBaseSignal` crosses the `Send + Sync` builder boundary that mounted widget factories use. Inspired by [leptos_reactive](https://crates.io/crates/leptos_reactive).
- **Flexbox and Grid layout.** [Taffy](https://crates.io/crates/taffy) supplies flexbox, grid and block layout for every node through `LayoutStyle`.
- **Customizable widgets.** Built-in widgets cover primitives, controls, forms, text input, surfaces, overlays, focus, canvas, scrolling, lists, grids and navigation. Data widgets (charts, data grids, trees, media) live beside them in `floom-widgets-data`, and a [virtual list](crates/widgets/floom-virtual/src/lib.rs) is available for long collections.
- **Styling, themes and design systems.** Layout and paint styles come from typed style values; design tokens, global themes and the Material, Cupertino and Fluent kits live in the `floom-ui` project (see [Ecosystem](#ecosystem)).
- **Transitions and animations.** Tweened props, keyframe tracks, repeat modes, easing curves and damped springs — usable from the style and motion APIs (`floom::animation`). Presence transitions cover subtrees appearing and disappearing.
- **Developer tooling.** A `floom` CLI covers the project lifecycle, a Chrome-shaped inspector (tree, picker, per-frame budget, style, semantics) opens with F12 in apps wired for it, and a standalone browser DevTools session publishes the live tree over loopback. `floom run --watch` rebuilds and relaunches on source changes.
- **Accessibility and native text input.** OS accessibility bridges and native text-input providers expose Floom controls and fields on desktop and mobile targets, tracking each platform's IME and text-editing session. Where each capability stands is recorded in [docs/gates/](docs/gates/).
- **Agent tooling.** A running app can expose an agent protocol (tree, semantics, tap, type, screenshot, performance) over an in-process or loopback transport, and [`floom-mcp`](crates/app/floom-mcp/README.md) adapts it to the Model Context Protocol. `floom skill` prints the bundled agent guide.

## Quickstart

### Scaffold with the CLI

The shortest path from a checkout of this repository to a running window:

```sh
# 1. install the CLI from this checkout (once)
cargo install --path crates/app/floom-cli

# 2. scaffold an app and run it
floom create myapp --platforms macos --floom-path "$PWD/crates/app/floom"
cd myapp
cargo run
```

`--platforms` takes a comma-separated subset of `macos,linux,windows,android,ios,ohos,web,tui`; leave it out to scaffold every platform's host files. `--floom-path` points the generated `Cargo.toml` at this checkout (there is no crates.io release yet). Add `--style tsx` instead to scaffold a single-file `app.tsx` app that `floom run app.tsx` compiles and launches.

### Add Floom to an existing crate

```toml
# Cargo.toml
[dependencies]
floom = { path = "path/to/floom/crates/app/floom", features = ["desktop", "renderer-gpu"] }
```

```rust
use std::sync::atomic::{AtomicI32, Ordering};

use floom::prelude::*;

static COUNT: AtomicI32 = AtomicI32::new(0);
static SHOWN: AtomicI32 = AtomicI32::new(0);

fn main() {
    floom::run("Counter", Size::new(360.0, 240.0), |host| {
        let root = Stack::new(Axis::Vertical)
            .gap(8.0)
            .child(Child::new(ChildKey::index(0), LayoutRequest::new(), || {
                Box::new(Text::new("Count: 0"))
            }))
            .child(Child::new(ChildKey::index(1), LayoutRequest::new(), || {
                Box::new(Button::new("Increment").on_click(|| {
                    COUNT.fetch_add(1, Ordering::Relaxed);
                }))
            }));
        host.mount_root(LayoutStyle::default(), root);

        // `on_click` handlers are `'static` and cannot capture the host, so the
        // label reads the counter back on the next frame.
        host.on_frame(|host| {
            let count = COUNT.load(Ordering::Relaxed);
            if SHOWN.load(Ordering::Relaxed) == count {
                return;
            }
            if let Some(node) = host.node_at(1)
                && let Some(text) = host.widget_mut::<Text>(node)
            {
                text.set_content(format!("Count: {count}"));
                SHOWN.store(count, Ordering::Relaxed);
            }
        });
        host.frame();
    })
    .expect("open a window");
}
```

`cargo run` opens the window. Three facts explain the shape of that code:

- **Features are empty by default.** `floom` compiles no backend until you ask for one. `desktop` adds the winit window/input backend and `renderer-gpu` adds vello + wgpu. On a machine without a usable GPU, enable `desktop` and `renderer-software` instead (and do not enable `renderer-gpu`) — `floom::run` then opens the same window painted by the CPU rasteriser.
- **The build closure runs once.** The tree is retained; handlers change state, and `host.on_frame` reconciles the widgets with `host.widget_mut::<T>(node)`.
- **`host.frame()` paints the first frame.** After that, the platform's event loop drives frames.

When the first crates.io release ships, the dependency line becomes `floom-gui = { version = "0.2", features = ["desktop", "renderer-gpu"] }`; the import name stays `floom`.

### Cargo features

| feature | adds |
| --- | --- |
| `desktop` | winit window / input backend (macOS, Linux, Windows) |
| `mobile` | Android backend |
| `ios`, `harmony`, `harmony-winit` | iOS and OpenHarmony backends |
| `web` | wasm canvas backend |
| `tui` | terminal character-grid backend |
| `embedded` | framebuffer + software backend for boards |
| `renderer-gpu` | vello renderer over wgpu |
| `renderer-software` | CPU rasteriser |
| `devtools` | inspector, standalone DevTools, hot-reload support |
| `full` | remaining dev-time tooling crates (`floom-accuracy`, `floom-snapshot`, `floom-testkit`, `floom-ui-events-winit`) |

`default = []`. Pick the backend bundle for your target and one renderer; optional crates are not linked unless their feature is enabled.

## CLI

`floom` is the project-level entry point (`cargo install --path crates/app/floom-cli` from this checkout):

| command | what it does |
| --- | --- |
| `floom create <name>` / `floom init <name>` | scaffold an app (`--template app|plugin`, `--style rust|tsx`, `--platforms`, `--floom-path`); `init` writes into the current directory |
| `floom run <app.tsx>` | compile a TSX app and launch it; `--watch` rebuilds and relaunches on changes, `--features` selects backends, `--release` / `--no-run` behave as named |
| `floom check <dir>` | type-check the project in the given directory (default: the current one) |
| `floom test <dir>` | run the project's tests, exporting artifacts to `target/floom-artifacts/<name>/` |
| `floom verify <dir>` | format check, type check and tests in one command; `--host <host>` also launches the app and drives it through a real interaction |
| `floom snapshot <dir>` | run snapshot tests; `--update` rewrites the goldens |
| `floom package <dir>` | build a release binary, or an artifact for one target with `--platform android|ios|ohos|web|windows|linux|macos` |
| `floom devtools [--at HOST:PORT] [--open]` | connect to a running standalone DevTools session (start the app with `FLOOM_DEVTOOLS=1` to publish one) |
| `floom doctor <dir>` | report which platforms this machine can build and which targets are missing |
| `floom skill` / `floom errors` | print the bundled agent guide / the CLI error reference |

## Examples

```sh
cargo run -p floom-showcase              # the application: seven routes over the stack
cargo run -p floom-showcase -- --headless
cargo run -p floom-window --features real          # winit + vello GPU window
cargo run -p floom-window-software                 # winit + software renderer
cargo run -p floom-native-plugin                   # native provider plugin, headless
```

`floom-showcase` mounts every Tier-0 widget (`/components`), signals (`/signals`), the ported design-system kits (`/kits`), the full Material/Cupertino/Fluent gallery (`/gallery`), the editor (`/editor`) and the devtools page (`/devtools`). Press F12 in its window, or launch with `FLOOM_DEVTOOLS=1` to publish a standalone DevTools session.

The remaining examples are platform and device gates (`floom-android`, `floom-ios`, `floom-ohos`, `floom-macos`, `floom-probe`, `floom-plugin-demo`). See [examples/README.md](examples/README.md) and [docs/examples.md](docs/examples.md) for the command each one needs.

## Platform support

| target | backend | status |
| --- | --- | --- |
| macOS (`aarch64-apple-darwin`) | winit + vello Metal | tested in CI (real window, pixel tests) |
| Linux (`x86_64-unknown-linux-gnu`) | winit X11 + software renderer | tested in CI under Xvfb; GPU pixel tests on lavapipe |
| Windows (`x86_64-pc-windows-msvc`) | winit Win32 + software renderer | tested in CI (real window) |
| iOS simulator (`aarch64-apple-ios-sim`) | UIKit host + software renderer | tested in CI; physical devices need a signing identity |
| Android (`aarch64-linux-android`) | Android backend | emulator-tested, device-gated |
| OpenHarmony | N-API host + software renderer | emulator-tested, cross-built in CI |
| Web (`wasm32-unknown-unknown`) | canvas + web backend | target-gated |
| Embedded / bare metal | framebuffer + software renderer | target-gated |

Per-target authority is [docs/release-policy.md](docs/release-policy.md); per-capability evidence is [docs/gates/](docs/gates/). The headless core (no backend feature) has no OS dependency, which is what lets the workspace test suite run without a display.

### Capabilities and gaps by platform

`✓` tested, `~` partial / attached but not read back on device, `—` missing, `n/a` not applicable, `gated` target-gated.

| capability | macOS | Linux | Windows | iOS | Android | OpenHarmony | Web / TUI |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Display / rendering | ✓ vello Metal | ✓ software in CI (GPU in-window unverified) | ✓ software in CI (GPU in-window unverified) | ✓ simulator | ✓ Vulkan emulator | ✓ software blit emulator | gated |
| Pointer / touch | ✓ | ✓ | ✓ | ✓ simulator | ✓ emulator | ✓ emulator | gated |
| Keyboard / focus ring | ✓ incl. Tab/Shift+Tab | ~ dispatch headless only | ~ dispatch headless only | ✓ hardware keys | ✓ emulator | ~ touch + Back key; focus ring missing | gated |
| IME / native text input | ✓ Pinyin + CJK | ~ X11 composition bridge incomplete | ~ Win32 composition bridge incomplete | ~ Latin/CJK paste; soft-keyboard composition unverified | ✓ soft keyboard + CJK | ✓ native ArkUI field, range edits | ~ web DOM overlay / n/a TUI |
| Clipboard | ✓ NSPasteboard | ~ helper-based, bridge incomplete | ~ bridge incomplete | ✓ simulator | ✓ emulator | — | — |
| Accessibility | ✓ AX tree + AXPress | — no AT-SPI bridge | ~ UIA adapter attached, no reader verification | ~ frames/labels verified; VoiceOver press unverified | ✓ TalkBack emulator | — | — |
| File dialog (plugin) | ✓ driven in an app | ~ plugin arm exists, not driven | ~ plugin arm exists, not driven | — unsupported (plugin refuses) | ~ SAF code complete, result channel missing | — | — |
| Safe area insets | n/a | n/a | n/a | ✓ simulator | ✓ emulator | — | n/a |

Known gaps, in the words of the gate ledgers:

- **macOS**: Intel target untested; everything else in [docs/gates/macos.md](docs/gates/macos.md) passes.
- **Linux**: AT-SPI accessibility, X11 IME composition, focus bridge and file-dialog arm are unverified; the CI window uses the software renderer because the runner has no GPU adapter.
- **Windows**: UIA adapter is attached but no Narrator/UIA client has read it back; IME/focus bridge and file-dialog arm are unverified; CI window uses the software renderer.
- **iOS**: file picking is `fail` (no implementation; the file-dialog plugin refuses on iOS); IME composition and a screen-reader press on a text field are not machine-verified; physical devices need a signing identity.
- **Android**: file picking needs a `FloomNativeActivity` subclass for the SAF result channel; `AccessibilityNodeInfo.isFocused` is not mapped; device evidence is emulator-only.
- **OpenHarmony**: accessibility, clipboard, file picker, safe area and focus ring are not implemented yet; the `floom-winit-ohos` path is frozen and not built.
- **Web / TUI / embedded**: target-gated; the web backend is a canvas blit with a DOM text overlay, TUI a character grid, embedded a framebuffer + software renderer.

## Plugins

Plugins are one capability per crate under `crates/ecosystem/plugins/`, outside the root workspace and not linked into the SDK by default. Each declares its capability over a versioned C vtable (`FloomNativeProviderV1`, `ABI_VERSION = 1`), with a Rust side that dispatches by platform and a native side (`native/<platform>/`, Android gradle, `index.d.ts`). A platform without an implementation must return "unsupported" with a reason — never a silent no-op. There is no plugin registry yet; the table below is the index.

`✓` native implementation, `·` Rust-only or fallback, `—` no artifact for that platform. Numbers in brackets are the Rust `src/*.rs` file count.

| plugin | capability | Rust | Android | iOS | OHOS | Linux | Win / mac |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [camera](crates/ecosystem/plugins/floom-plugin-camera) | native camera view | 11 | ✓ | ✓ | ✓ | ✓ | ✓ |
| [webview](crates/ecosystem/plugins/floom-plugin-webview) | native web view + JS ↔ Rust messages | 9 | ✓ | ✓ | — | ✓ | ✓ |
| [secure-storage](crates/ecosystem/plugins/floom-plugin-secure-storage) | encrypted secret storage | 8 | ✓ | · | — | · | · |
| [battery](crates/ecosystem/plugins/floom-plugin-battery) | battery state | 7 | ✓ | · | — | · | · |
| [open-url](crates/ecosystem/plugins/floom-plugin-open-url) | open URL with the OS handler | 7 | · | · | — | · | · |
| [tray](crates/ecosystem/plugins/floom-plugin-tray) | tray icon + menu | 6 | — | · | · (placeholder) | ✓ | ✓ |
| [wakelock](crates/ecosystem/plugins/floom-plugin-wakelock) | keep the screen awake | 6 | ✓ | · | — | · | · |
| [connectivity](crates/ecosystem/plugins/floom-plugin-connectivity) | network connectivity | 5 | ✓ | · | — | · | · |
| [device-info](crates/ecosystem/plugins/floom-plugin-device-info) | device identity / environment | 5 | ✓ | · | — | · | · |
| [local-auth](crates/ecosystem/plugins/floom-plugin-local-auth) | biometric / owner authentication | 5 | ✓ | · | — | · | · |
| [location](crates/ecosystem/plugins/floom-plugin-location) | device location | 5 | ✓ | · | — | · | · |
| [paths](crates/ecosystem/plugins/floom-plugin-paths) | writable app directories | 5 | · | · | — | · | · |
| [prefs](crates/ecosystem/plugins/floom-plugin-prefs) | OS key-value preferences | 5 | ✓ | · | — | · | · |
| [share](crates/ecosystem/plugins/floom-plugin-share) | platform share sheet | 5 | ✓ | · | — | · | · |
| [file-dialog](crates/ecosystem/plugins/floom-plugin-file-dialog) | open / save / pick directory | 4 | — | · | — | ✓ (zenity → kdialog) | ✓ (NSOpenPanel / IFileDialog) |
| [notifications](crates/ecosystem/plugins/floom-plugin-notifications) | notification authorisation | 4 | ✓ | · | — | · | · |
| [package-info](crates/ecosystem/plugins/floom-plugin-package-info) | running app identity | 4 | · | · | — | · | · |
| [sensors](crates/ecosystem/plugins/floom-plugin-sensors) | motion / environment sensors | 4 | ✓ | · | — | · | · |
| [vibration](crates/ecosystem/plugins/floom-plugin-vibration) | haptics / vibration | 4 | ✓ | · | — | · | · |
| [background-work](crates/ecosystem/plugins/floom-plugin-background-work) | scheduled return to the app | 2 | ✓ | · | — | · | · |
| [network-info](crates/ecosystem/plugins/floom-plugin-network-info) | Wi-Fi name / local address | 3 | ✓ | · | — | · | · |
| [mdns](crates/ecosystem/plugins/floom-plugin-mdns) | mDNS / DNS-SD discovery | 1 | — | · | — | · | · |

Plugin gaps (from [docs/plugins.md](docs/plugins.md)): only camera and webview are native on every listed platform; 18 of 20 remaining plugins have no desktop-native implementation; OpenHarmony is almost entirely uncovered (camera only); there is no provider contract test suite yet and no plugin marketplace/index (post-1.0).

## Roadmap and TODO

The 1.0 required gates closed on 2026-12-18; the live ledger is [docs/roadmap.md](docs/roadmap.md) and [docs/progress.md](docs/progress.md). Remaining work:

- **1.0.x tooling**: `floom check` / `test` / `verify` do not yet chain Floom's own gate subset (`docs_parity`, snapshot, trace); `floom create --plugin` still resolves published crates, so `--floom-path` does not work for plugin scaffolds yet (G5). Hot reload is file-level restart with no state preservation (G6). DevTools exists on desktop only (G7).
- **Device gaps**: Android SAF file picking and the Java-free host accessibility; iOS file picking (`fail`) plus soft-keyboard IME composition and VoiceOver press verification; OpenHarmony accessibility, clipboard, file picker, safe area and focus ring; Linux/Windows IME, clipboard, accessibility bridges and the file-dialog arms; Windows machinery needs real-window/UIA readback verification; Intel macOS is untested.
- **Plugins**: fill desktop-native coverage (secure-storage, prefs, notifications first), OpenHarmony native arms, and add a provider contract test per plugin.
- **Performance / resources**: cross-machine GPU time thresholds and non-Metal VRAM counters; image-baseline visual regression is deliberately not in CI (adapter differences cause false reds).
- **Next**: pick the next mainline task and record the restore point in `.work/STATUS.md` / `.work/todo.md`.

## Documentation

Start at **[docs/README.md](docs/README.md)** — the map of everything plus a status dashboard with evidence.

| read this | for |
| --- | --- |
| [llms.txt](llms.txt) | the 15-minute tier and agent entry point |
| [docs/vision.md](docs/vision.md) | goal, what Floom borrows from which project, non-goals |
| [docs/architecture.md](docs/architecture.md) | layers, ABIs, rendering and threading model |
| [docs/developer-experience.md](docs/developer-experience.md) | CLI lifecycle, watch mode, devtools |
| [docs/components.md](docs/components.md) | widget inventory and component contract |
| [docs/performance.md](docs/performance.md) | size, memory, frame-time and latency budgets |
| [docs/roadmap.md](docs/roadmap.md) | the gates to 1.0, current gaps and ordering |
| [docs/ai-first.md](docs/ai-first.md) | the agent protocol and MCP server |
| [docs/plugins.md](docs/plugins.md) | provider contract and capability plugin matrix |

## Ecosystem

- **`floom-ui`** (separate workspace under `crates/ecosystem/floom-ui`) holds the design systems — `floom-material`, `floom-cupertino`, `floom-fluent` — plus `floom-core-theme` tokens, theme types and the cross-design-system composites (`floom-ui-composites`: dialogs, tabs, date pickers, sliders, text fields and more).
- **`floom-editor`** under `crates/ecosystem/floom-editor` provides the rich text / code editor.
- **Plugins** live under `crates/ecosystem/plugins`: file dialogs, paths, clipboard, and other capability providers implementing the provider vtables.
- **`floom-tsx`** and **`floom-dsl`** provide the TSX frontend and the UI IR/code generator; the TypeScript declarations live in [`crates/frontend/@types-floom`](crates/frontend/@types-floom) (editor completion only, not published to npm).
- **`floom-mcp`** exposes a running app to MCP clients.

The design systems and editor are not part of Floom's 1.0 core guarantee — see [docs/roadmap.md](docs/roadmap.md). Backend authors can experiment with the public but unstable [`floom::embedder`](docs/architecture.md) API; ordinary apps should use `floom::run(...)`.

## Contributing

[Contributions welcome!](CONTRIBUTING.md) If you'd like to improve how Floom works or fix something, open an issue or submit a PR. Run `bash scripts/gate.sh` before sending a change — it is the full local check (fmt, clippy, tests, docs, architecture, platform cross-checks, examples, size, resources, links).

## License

[MIT](LICENSE).
