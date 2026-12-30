// SPDX-License-Identifier: MIT
//! The Floom 2.0 public facade: one crate, one prelude, one place to start.
//!
//! The layers are re-exported under their own names (`floom::widgets`,
//! `floom::core`, …); the beginner-facing surface is curated into [`prelude`].
//! Everything else stays reachable but explicit: custom-widget contracts in
//! [`advanced`], the reactive graph in [`reactive`].
//!
//! # The beginner surface
//!
//! A complete hello app uses nothing but the prelude:
//!
//! ```
//! use floom::prelude::*;
//!
//! let mut host = WidgetHost::new();
//! host.set_size(Size::new(200.0, 100.0));
//!
//! let root = Stack::new(Axis::Vertical).child(Child::new(
//!     ChildKey::index(0),
//!     LayoutRequest::new(),
//!     || Box::new(Text::new("hello floom 2.0")),
//! ));
//! host.mount_root(LayoutStyle::default(), root);
//!
//! let stats = host.frame();
//! assert!(stats.painted > 0);
//! ```
//!
//! # Unsupported patterns (compile-fail)
//!
//! No raw signal constructor (it lives in `floom::reactive`), no `View` trait
//! family, and `mount_root` accepts only widgets:
//!
//! ```compile_fail
//! use floom::prelude::*;
//! let _ = create_signal(1);
//! ```
//!
//! ```compile_fail
//! use floom::prelude::*;
//! fn take_view<V: IntoView>(_: V) {}
//! take_view(|| "not a widget".to_string());
//! ```
//!
//! ```compile_fail
//! use floom::prelude::*;
//! let label = || "not a widget".to_string();
//! let mut host = WidgetHost::new();
//! host.mount_root(LayoutStyle::default(), label);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

// The layers under their own names; what the prelude leaves out stays reachable here.
pub use floom_app;
pub use floom_core;
pub use floom_layout;
pub use floom_scene;
pub use floom_types;
pub use floom_widgets;

// Short names for the whole root workspace: every library crate is reachable as
// `floom::<name>` (drop the `floom_` prefix). The full-name re-exports above and
// the curated `prelude` stay intact — these are additional aliases, so all 73
// existing `floom::floom_xxx` callers keep working unchanged. `platform` and
// `devtools` are already hand-written modules, so their crates are merged into
// those modules with a glob re-export instead (see platform.rs / devtools.rs).
pub use floom_animation as animation;
pub use floom_app as app;
pub use floom_core as core;
pub use floom_layout as layout;
pub use floom_scene as scene;
pub use floom_signal as signal;
pub use floom_types as types;
pub use floom_widgets as widgets;

pub use floom_accessibility as accessibility;
pub use floom_dsl as dsl;
#[cfg(feature = "editor")]
pub use floom_editor as editor;
pub use floom_inspector as inspector;
pub use floom_native as native;
pub use floom_native_ffi as native_ffi;
pub use floom_renderer as renderer;
pub use floom_runtime_core as runtime_core;
pub use floom_style as style;
pub use floom_text as text;
// `virtual` is a reserved keyword, so the short name is a raw identifier:
// callers write `floom::r#virtual`. The full `floom::floom_virtual` still works.
pub use floom_virtual as r#virtual;
pub use floom_widgets_data as widgets_data;

// Optional crates: aliased under the same feature that links them. An alias for
// an unlinked optional crate would not compile, so `#[cfg]` here mirrors the
// `dep:` entries in Cargo.toml. `--all-features` exposes every one.
#[cfg(feature = "tsx")]
pub use floom_tsx as tsx;
#[cfg(feature = "devtools")]
pub use floom_hot_reload as hot_reload;
#[cfg(feature = "mobile")]
pub use floom_platform_android as platform_android;
#[cfg(feature = "desktop")]
pub use floom_platform_desktop as platform_desktop;
#[cfg(feature = "embedded")]
pub use floom_platform_embedded as platform_embedded;
#[cfg(feature = "harmony")]
pub use floom_platform_harmony as platform_harmony;
#[cfg(feature = "ios")]
pub use floom_platform_ios as platform_ios;
#[cfg(feature = "tui")]
pub use floom_platform_tui as platform_tui;
#[cfg(feature = "web")]
pub use floom_platform_web as platform_web;
#[cfg(feature = "renderer-software")]
pub use floom_renderer_software as renderer_software;
#[cfg(feature = "tui")]
pub use floom_renderer_tui as renderer_tui;
#[cfg(feature = "renderer-gpu")]
pub use floom_renderer_vello as renderer_vello;
#[cfg(feature = "web")]
pub use floom_renderer_web as renderer_web;

// L8 tooling that reaches the software renderer; gated behind `full` so the
// default build stays headless (tests/feature_graph.rs asserts it).
#[cfg(feature = "full")]
pub use floom_accuracy as accuracy;
#[cfg(feature = "full")]
pub use floom_snapshot as snapshot;
#[cfg(feature = "full")]
pub use floom_testkit as testkit;
#[cfg(feature = "full")]
pub use floom_ui_events_winit as ui_events_winit;

// Feature bundles (Phase 29.3): each adds exactly its own backend.
#[cfg(feature = "devtools")]
pub mod devtools;
/// The one platform door: a single trait, a single entry, one degradation policy.
pub mod platform;
#[cfg(feature = "devtools")]
pub use floom_devtools;
#[cfg(feature = "mobile")]
pub use floom_platform_android;
#[cfg(feature = "desktop")]
pub use floom_platform_desktop;
#[cfg(feature = "tui")]
pub use floom_platform_tui::{TuiApp, TuiPlatform};
#[cfg(feature = "web")]
pub use floom_platform_web;
#[cfg(feature = "renderer-software")]
pub use floom_renderer_software;
#[cfg(feature = "tui")]
pub use floom_renderer_tui::TuiPresenter;
#[cfg(feature = "renderer-gpu")]
pub use floom_renderer_vello;
#[cfg(feature = "web")]
pub use floom_renderer_web::WebPresenter;

/// Re-exported so an app crate can reach it through `floom::` only.
#[cfg(all(feature = "harmony-winit", target_env = "ohos"))]
pub use floom_winit_ohos::export_ohos_winit_app;

/// The iOS entry point, in one line.
///
/// The app crate's `src/lib.rs` (the staticlib the Xcode host links) writes:
///
/// ```ignore
/// #[cfg(target_os = "ios")]
/// floom::ios_app!(build);
/// ```
///
/// The Swift host calls `floom_ios_app_start(width, height, scale)` from
/// `viewDidAppear`, `floom_ios_app_pump()` from a display link and
/// `floom_ios_app_touch(x, y, phase)` from the touches; the size is pixels of
/// the bound `CGBitmapContext`, `scale` is `UIScreen.main.scale`.
#[cfg(all(feature = "ios", target_os = "ios"))]
#[macro_export]
macro_rules! ios_app {
    ($build:expr) => {
        /// Build the tree and paint the first frame. Returns false when no
        /// drawable is bound yet.
        #[unsafe(no_mangle)]
        pub extern "C" fn floom_ios_app_start(width: f64, height: f64, scale: f64) -> bool {
            let size = $crate::types::Size::new(width, height);
            $crate::platform::ios_host::start(
                $crate::platform::AppRequest {
                    title: env!("CARGO_PKG_NAME").to_string(),
                    size,
                    resizable: true,
                },
                Box::new($build),
                scale,
            )
        }

        /// Paint one frame. The host calls this once per display-link tick.
        #[unsafe(no_mangle)]
        pub extern "C" fn floom_ios_app_pump() -> bool {
            $crate::platform::ios_host::pump()
        }

        /// Forward one touch in pixels: 0 down, 1 move, 2 up, 3 cancel.
        #[unsafe(no_mangle)]
        pub extern "C" fn floom_ios_app_touch(x: f64, y: f64, phase: u32) -> bool {
            $crate::platform::ios_host::touch(x, y, phase)
        }

        /// Forward one hardware key: `usage` is UIKit's `UIKeyboardHIDUsage`,
        /// `modifiers` carries the four `Modifiers` bits. Returns false when the
        /// usage has no canonical key, so the host can hand the press to UIKit.
        #[unsafe(no_mangle)]
        pub extern "C" fn floom_ios_app_key(usage: u32, pressed: bool, modifiers: u8) -> bool {
            $crate::platform::ios_host::key(usage, pressed, modifiers)
        }
    };
}

/// The Android entry point, in one line.
///
/// The app crate's `src/lib.rs` (the cdylib `floom package` builds into an APK)
/// writes:
///
/// ```ignore
/// #[cfg(target_os = "android")]
/// floom::android_app!(build);
/// ```
///
/// Expands to the `android_main` symbol `native-activity` looks up, and hands
/// winit the `AndroidApp` the OS passed in — the one thing `android_main` owes
/// the platform and no other entry point ever sees.
#[cfg(all(feature = "mobile", target_os = "android"))]
#[macro_export]
macro_rules! android_app {
    ($build:expr) => {
        /// Entry point `native-activity` calls after loading the library.
        #[unsafe(no_mangle)]
        pub fn android_main(android_app: $crate::AndroidApp) {
            $crate::platform::start_android(
                android_app,
                $crate::types::Size::new(360.0, 640.0),
                Box::new($build),
            );
        }
    };
}

/// The OpenHarmony entry point, in one line.
///
/// The app crate's `src/lib.rs` (the cdylib `floom package` builds into a HAP)
/// writes:
///
/// ```ignore
/// #[cfg(target_env = "ohos")]
/// floom::ohos_app!(build);
/// ```
///
/// The C++ bridge creates the runtime with `ohos_winit_runtime_new` and feeds it
/// the `ohos_winit_runtime_*` touch/surface/vsync symbols; the loop and the tree
/// are Rust's. The window is the surface's — ArkUI owns the XComponent geometry,
/// so the placeholder size below is only a title and a resizability.
#[cfg(all(feature = "harmony-winit", target_env = "ohos"))]
#[macro_export]
macro_rules! ohos_app {
    ($build:expr) => {
        // The whole entry surface: `ohos_winit_runtime_new` creates the runtime
        // (and with it the worker thread), the rest of the `ohos_winit_runtime_*`
        // symbols feed it touch, surface and vsync events from the XComponent
        // callback. One symbol to call from the C++ bridge.
        $crate::export_ohos_winit_app!(move || {
            $crate::platform::ohos_winit::handler(
                $crate::platform::AppRequest {
                    title: ::std::string::String::from("Floom"),
                    size: $crate::floom_types::Size::new(1.0, 1.0),
                    resizable: true,
                },
                ::std::boxed::Box::new($build),
            )
        });
    };
}

/// The handle `android_main` receives. Re-exported so an app can write the
/// entry point without depending on the winit fork Floom pins.
#[cfg(all(feature = "mobile", target_os = "android"))]
pub use floom_platform_android::AndroidApp;

/// Run a Floom app — the one unified entry point.
///
/// `build` mounts the widget tree into the host; the backend compiled in by
/// cargo features owns the event loop, window, input and frames
/// (`--features desktop,renderer-gpu` is the winit + vello window). A backend
/// that is not compiled in is a hard error here; one that cannot paint reports
/// why instead of panicking inside its event loop. Capability questions go
/// through [`platform::require`].
///
/// ```
/// use floom::prelude::*;
/// # #[cfg(all(feature = "desktop", feature = "renderer-gpu"))]
/// # fn doc() -> Result<(), String> {
/// // floom::run("my app", Size::new(480.0, 320.0), |host| {
/// //     host.mount_root(LayoutStyle::default(), Text::new("hello window"));
/// // });
/// # Ok(())
/// # }
/// ```
pub fn run<F>(title: &str, size: floom_types::Size, build: F) -> Result<(), String>
where
    F: FnOnce(&mut floom_app::WidgetHost) + 'static,
{
    platform::current().run(
        platform::AppRequest {
            title: title.to_string(),
            size,
            resizable: true,
        },
        Box::new(build),
    )
}

/// Backward-compatible alias for [`run`].
///
/// Kept so generated projects (and any caller) that still name `run_desktop`
/// keep working; new code should call [`run`].
#[cfg(all(feature = "desktop", feature = "renderer-gpu"))]
#[deprecated(note = "use `floom::run`")]
pub fn run_desktop<F>(title: &str, size: floom_types::Size, build: F) -> Result<(), String>
where
    F: FnOnce(&mut floom_app::WidgetHost) + 'static,
{
    run(title, size, build)
}

/// Run a Floom app in a window painted by the software rasteriser — same window,
/// event loop and widgets as [`run_desktop`], only the presenter differs. For
/// machines without a usable GPU adapter, and for CI.
///
/// ```no_run
/// # fn main() -> Result<(), String> {
/// floom::run_desktop_software("Hello", floom::types::Size::new(360.0, 240.0), |host| {
///     let _ = host;
/// })?;
/// # Ok(())
/// # }
/// ```
#[cfg(all(feature = "desktop", feature = "renderer-software"))]
pub fn run_desktop_software<F>(title: &str, size: floom_types::Size, build: F) -> Result<(), String>
where
    F: FnOnce(&mut floom_app::WidgetHost) + 'static,
{
    platform::desktop_software::run(
        platform::AppRequest {
            title: title.to_string(),
            size,
            resizable: true,
        },
        Box::new(build),
    )
}

/// [`run_desktop_software`], but the tree is rebuilt in place when `watch` says
/// the sources moved.
///
/// The window, presenter and per-widget state stay; only what the rebuild closure
/// produces is new. Pair it with `floom_hot_reload::watch::Watch`:
///
/// ```ignore
/// let mut watch = floom_hot_reload::watch::Watch::new("src");
/// floom::run_desktop_software_watched("Demo", floom::types::Size::new(640.0, 480.0),
///     |host| { /* mount the tree */ }, move || !watch.poll().is_empty())?;
/// ```
///
/// `ignore` rather than `no_run`: `floom-hot-reload` is behind `devtools`, so the
/// snippet cannot compile in every feature combination.
#[cfg(all(feature = "desktop", feature = "renderer-software"))]
pub fn run_desktop_software_watched<F, C>(
    title: &str,
    size: floom_types::Size,
    build: F,
    watch: C,
) -> Result<(), String>
where
    F: Fn(&mut floom_app::WidgetHost) + 'static,
    C: FnMut() -> bool + 'static,
{
    platform::desktop_software::run_watched(
        platform::AppRequest {
            title: title.to_string(),
            size,
            resizable: true,
        },
        build,
        watch,
    )
}

/// The software desktop window with an observer attached: `observe` sees every
/// pump, which is how the smoke scripts read frames and pixels from outside the
/// crate. Nothing in the framework calls it.
#[cfg(all(feature = "desktop", feature = "renderer-software"))]
pub fn run_desktop_software_observed<F, O>(
    title: &str,
    size: floom_types::Size,
    build: F,
    observe: O,
) -> Result<(), String>
where
    F: FnOnce(&mut floom_app::WidgetHost) + 'static,
    O: FnMut(&mut floom_app::AppRunner<floom_renderer_software::SoftwarePresenter>) + 'static,
{
    platform::desktop_software::run_observed(
        platform::AppRequest {
            title: title.to_string(),
            size,
            resizable: true,
        },
        Box::new(build),
        Some(Box::new(observe)),
    )
}

/// Run a Floom app in a window with the devtools panel already wired: exactly
/// [`run_desktop`], except `attach(&mut host)` runs before the runner starts, so
/// F12 opens the panel from the first frame. `readout` is the panel's content —
/// see [`devtools::attach`](crate::devtools::attach). Requires
/// `--features desktop,renderer-gpu,devtools`.
///
/// The shortcut cannot be hooked from inside the tree — a key event reaches the
/// platform loop first — so the integration is `attach` (which any embedder can
/// call on its own host) plus a `WinitApp::key` that forwards it; this entry does
/// both.
///
/// ```
/// use floom::prelude::*;
/// # #[cfg(all(feature = "desktop", feature = "renderer-gpu", feature = "devtools"))]
/// # fn doc() -> Result<(), String> {
/// // floom::run_desktop_with_devtools("my app", Size::new(480.0, 320.0), |host| {
/// //     host.mount_root(LayoutStyle::default(), Text::new("hello window"));
/// // }, |state| Vec::new());
/// # Ok(())
/// # }
/// ```
#[cfg(all(feature = "desktop", feature = "renderer-gpu", feature = "devtools"))]
pub fn run_desktop_with_devtools<F, R>(
    title: &str,
    size: floom_types::Size,
    build: F,
    readout: R,
) -> Result<(), String>
where
    F: FnOnce(&mut floom_app::WidgetHost) + 'static,
    R: Fn(&devtools::DevtoolsState) -> Vec<devtools::ReadoutRow> + Send + Sync + 'static,
{
    use floom_app::{AppRunner, WidgetHost};
    use floom_devtools::{
        ConsoleLog, HostSnapshots, HttpServer, SnapshotHost, TcpTransport, TransportStats,
    };
    use floom_platform::Platform as _;
    use floom_platform_desktop::winit_backend::{WinitApp, WinitPlatform, run};
    use floom_renderer::Presenter as _;
    use floom_renderer_vello::VelloGpuPresenter;

    struct Standalone {
        host: std::sync::Arc<SnapshotHost>,
        server: HttpServer,
        console: ConsoleLog,
        state: std::sync::Arc<std::sync::Mutex<devtools::DevtoolsState>>,
        last_frame: Option<u64>,
        last_stats: TransportStats,
    }

    fn unix_ns() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|elapsed| u64::try_from(elapsed.as_nanos()).ok())
            .unwrap_or(0)
    }

    fn scene_lines(scene: &floom_scene::Scene) -> floom_inspector::SceneLines {
        let lines = scene
            .iter()
            .map(|(id, node)| {
                let kind = match node {
                    floom_scene::SceneNode::GroupPush { .. } => "group_push",
                    floom_scene::SceneNode::GroupPop => "group_pop",
                    floom_scene::SceneNode::Rect { .. } => "rect",
                    floom_scene::SceneNode::Path { .. } => "path",
                    floom_scene::SceneNode::ClipPush { .. } => "clip_push",
                    floom_scene::SceneNode::ClipPop => "clip_pop",
                    floom_scene::SceneNode::FilterPush { .. } => "filter_push",
                    floom_scene::SceneNode::FilterPop => "filter_pop",
                    floom_scene::SceneNode::BackdropFilter { .. } => "backdrop_filter",
                    floom_scene::SceneNode::Shader { .. } => "shader",
                    floom_scene::SceneNode::Image { .. } => "image",
                    floom_scene::SceneNode::Text { .. } => "text",
                };
                format!(
                    "scene {} {} bounds={:?}",
                    id.index(),
                    kind,
                    node.bounds_hint()
                )
            })
            .collect();
        floom_inspector::SceneLines {
            version: floom_inspector::ProtocolVersion::current(),
            lines,
        }
    }

    fn standalone_bind_address() -> Option<String> {
        let value = std::env::var("FLOOM_DEVTOOLS").ok()?;
        match value.trim() {
            "" | "0" | "false" | "off" => None,
            "1" | "true" | "on" => Some("127.0.0.1:0".to_string()),
            address => Some(address.to_string()),
        }
    }

    struct DevtoolsApp<F, R> {
        build: Option<F>,
        readout: Option<R>,
        runner: Option<AppRunner<VelloGpuPresenter>>,
        devtools: Option<devtools::Devtools>,
        picker: Option<devtools::PickHandle>,
        /// The command channel, when the app was started with `FLOOM_DRIVE`.
        drive: Option<floom_app::drive::server::Server>,
        /// Everything the devtools controls from outside the tree, as of the
        /// last frame hook.
        ///
        /// Compared, not acted on: these change with no platform event, so
        /// nothing would wake the loop and the panel would change without being
        /// drawn — while an unconditional frame request would keep the redraw
        /// loop from settling (`widget_mut` marks the host dirty).
        outside_was: Option<OutsideState>,
        /// The optional standalone browser session. `None` unless
        /// `FLOOM_DEVTOOLS` asked for one: a normal app opens no socket.
        standalone: Option<Standalone>,
    }

    /// The part of the devtools state a frame has to be requested for.
    ///
    /// Everything a reader of the panel would notice: whether it is up, which
    /// tab, which element, which nodes are collapsed, and which element the
    /// highlight box is around.
    type OutsideState = (
        bool,
        devtools::DevtoolsTab,
        Option<String>,
        std::collections::BTreeSet<String>,
        Option<(Option<String>, bool)>,
    );

    impl<F, R> DevtoolsApp<F, R> {
        /// Answers whatever the command channel has received since the last frame.
        fn answer_driver(&mut self, platform: &mut WinitPlatform) {
            let Some(mut server) = self.drive.take() else {
                return;
            };
            let window = self.runner.as_ref().and_then(AppRunner::primary_window);
            if let (Some(runner), Some(window)) = (self.runner.as_mut(), window) {
                floom_app::drive::server::answer(&mut server, runner, platform, window);
            }
            self.drive = Some(server);
        }

        /// Publishes the latest presented frame to the standalone browser
        /// session, when one is running.
        ///
        /// Done after `pump` rather than before it, so tree, screenshot and
        /// frame id describe the same presented frame. Publishing once per
        /// presented frame keeps `since=` deltas meaningful; a frame that did
        /// not repaint has nothing new to show.
        fn publish_standalone(&mut self) {
            let Self {
                runner, standalone, ..
            } = self;
            let (Some(runner), Some(standalone)) = (runner.as_mut(), standalone.as_mut()) else {
                return;
            };
            let frame = runner.stats().frames;
            if standalone.last_frame == Some(frame) {
                return;
            }
            let now = unix_ns();
            let nodes = runner.host().tree_nodes();
            let live = devtools::describe(&nodes);
            let inspector = devtools::Inspector::new(&live);
            let tree = inspector.tree_snapshot();
            let styles = inspector.style_snapshot();
            let layout = inspector.layout_snapshot();
            let scene = scene_lines(runner.host().scene());
            let screenshot = runner
                .presenter_mut()
                .capture()
                .map(|(width, height, rgba)| {
                    floom_inspector::ScreenshotSnapshot::from_rgba(width, height, rgba.to_vec())
                });
            let performance = standalone
                .state
                .lock()
                .ok()
                .map(|state| state.performance().clone());

            let stats = standalone.server.stats();
            let previous = standalone.last_stats;
            if stats.connections > previous.connections {
                standalone.console.push(
                    "info",
                    format!("devtools client connected ({} total)", stats.connections),
                    None,
                    now,
                );
            }
            if stats.unauthorized > previous.unauthorized {
                standalone.console.push(
                    "warn",
                    format!(
                        "devtools rejected an unauthorized request ({} total)",
                        stats.unauthorized
                    ),
                    None,
                    now,
                );
            }
            if stats.forbidden_origins > previous.forbidden_origins {
                standalone.console.push(
                    "warn",
                    format!(
                        "devtools rejected a foreign browser origin ({} total)",
                        stats.forbidden_origins
                    ),
                    None,
                    now,
                );
            }
            if stats.rejected > previous.rejected {
                standalone.console.push(
                    "warn",
                    format!(
                        "devtools refused a client at the connection limit ({} total)",
                        stats.rejected
                    ),
                    None,
                    now,
                );
            }
            if stats.protocol_errors > previous.protocol_errors {
                standalone.console.push(
                    "warn",
                    format!(
                        "devtools saw a malformed request or protocol mismatch ({} total)",
                        stats.protocol_errors
                    ),
                    None,
                    now,
                );
            }
            if stats.io_errors > previous.io_errors {
                standalone.console.push(
                    "error",
                    format!(
                        "devtools client connection failed ({} total)",
                        stats.io_errors
                    ),
                    None,
                    now,
                );
            }
            standalone.last_stats = stats;
            standalone.last_frame = Some(frame);
            let snapshots = HostSnapshots {
                tree: Some(tree),
                styles: Some(styles),
                layout: Some(layout),
                scene: Some(scene),
                performance,
                console: Some(standalone.console.snapshot()),
                screenshot,
            };
            standalone.host.publish_frame(frame, now, snapshots);
        }

        /// Everything the devtools controls from outside the tree, as one
        /// comparable value.
        ///
        /// The panel's own state is a mutex the platform loop writes and the
        /// tree reads, so a change to it produces no platform event. Comparing
        /// this across frame hooks is what turns such a change into a frame.
        fn outside_state(
            devtools: Option<&devtools::Devtools>,
            picker: Option<&devtools::PickHandle>,
        ) -> OutsideState {
            let (visible, tab, selected, collapsed) = devtools.map_or_else(
                || {
                    (
                        false,
                        devtools::DevtoolsTab::default(),
                        None,
                        std::collections::BTreeSet::new(),
                    )
                },
                |devtools| {
                    let state = devtools.state();
                    let guard = state.lock().ok();
                    let visible = guard.as_ref().is_some_and(|s| s.visible());
                    let tab = guard.as_ref().map(|s| s.tab()).unwrap_or_default();
                    let selected = guard
                        .as_ref()
                        .and_then(|s| s.selected().map(str::to_string));
                    // The collapsed set is in here because clicking a chevron
                    // writes it from inside the tree: the row cannot mark the
                    // host dirty, so it requests a repaint of itself, and the
                    // *panel* is what has to rebuild. Comparing the set here
                    // makes that rebuild a frame this loop asks for rather than
                    // one it hopes the repaint channel will produce.
                    let collapsed = guard
                        .as_ref()
                        .map(|s| s.collapsed().clone())
                        .unwrap_or_default();
                    (visible, tab, selected, collapsed)
                },
            );
            let highlight =
                picker.map(|picker| (picker.highlight_target(), picker.highlight_is_live()));
            (visible, tab, selected, collapsed, highlight)
        }
    }

    impl<
        F: FnOnce(&mut WidgetHost),
        R: Fn(&devtools::DevtoolsState) -> Vec<devtools::ReadoutRow> + Send + Sync + 'static,
    > WinitApp for DevtoolsApp<F, R>
    {
        fn window_created(
            &mut self,
            _platform: &mut WinitPlatform,
            _window: floom_types::WindowId,
        ) {
            let Some(build) = self.build.take() else {
                return;
            };
            let Some(readout) = self.readout.take() else {
                return;
            };
            let mut host = WidgetHost::new();
            build(&mut host);
            // `attach_with_rows` mounts the Chrome panels *and* the caller's own
            // rows, and it wires the tree cell this loop refreshes below. The
            // alternative — a bare `attach` — would leave the panel showing the
            // tree as it was at startup, which is a stale answer.
            let devtools = devtools::attach_with_rows(&mut host, readout);
            let state = devtools.state().clone();
            // The picker is mounted alongside the panel: its highlight is a
            // passthrough overlay above the panel, so the box is visible over
            // everything and clickable through.
            let picker = devtools::attach_picker(&mut host, devtools.state());
            self.devtools = Some(devtools);
            self.picker = Some(picker);
            let Some(presenter) = VelloGpuPresenter::new() else {
                eprintln!(
                    "floom::run_desktop_with_devtools: no usable GPU adapter; a desktop window needs one to paint"
                );
                return;
            };
            let mut runner = AppRunner::new(host, presenter);
            let profiler = devtools::profiler::Profiler::new(16_666_667);
            let observer = profiler.clone();
            let observer_state = state.clone();
            runner.set_frame_observer(move |timing| {
                let total = u64::try_from(timing.frame.as_nanos()).unwrap_or(u64::MAX);
                let paint = u64::try_from(timing.paint.as_nanos()).unwrap_or(u64::MAX);
                let present = u64::try_from(timing.present.as_nanos()).unwrap_or(u64::MAX);
                observer.record_frame(
                    total,
                    &[
                        (devtools::profiler::Stage::Paint, paint),
                        (devtools::profiler::Stage::Present, present),
                    ],
                );
                if let Ok(mut state) = observer_state.lock() {
                    state.set_performance(observer.snapshot());
                }
            });
            self.runner = Some(runner);
            self.drive = crate::platform::bind_drive_desktop();
            self.standalone =
                standalone_bind_address().and_then(|address| {
                    match TcpTransport::bind(address.as_str()) {
                        Ok(transport) => {
                            let host = std::sync::Arc::new(SnapshotHost::new());
                            match transport.serve(host.clone()) {
                                Ok(server) => {
                                    let console = ConsoleLog::new(128);
                                    let opened = format!(
                                        "floom: devtools on {} (session {})",
                                        server.authenticated_url(),
                                        server.session_id()
                                    );
                                    println!("{opened}");
                                    console.push(
                                        "info",
                                        format!(
                                            "standalone devtools listening on {} (session {})",
                                            server.url(),
                                            server.session_id()
                                        ),
                                        None,
                                        unix_ns(),
                                    );
                                    Some(Standalone {
                                        host,
                                        server,
                                        console,
                                        state,
                                        last_frame: None,
                                        last_stats: TransportStats::default(),
                                    })
                                }
                                Err(error) => {
                                    eprintln!("floom: devtools transport failed to start: {error}");
                                    None
                                }
                            }
                        }
                        Err(error) => {
                            eprintln!(
                                "floom: devtools transport could not bind {address}: {error}"
                            );
                            None
                        }
                    }
                });
        }

        fn events(&mut self, platform: &mut WinitPlatform) {
            self.answer_driver(platform);
            // Split the borrow up front: the panel and the host are two fields
            // of the same struct, and `sync` needs one of each.
            let Self {
                build: _,
                readout: _,
                devtools,
                picker,
                runner,
                outside_was,
                drive: _,
                standalone: _,
            } = self;
            let Some(runner) = runner.as_mut() else {
                return;
            };
            // Refresh the panel's tree before the frame, so what it shows is the
            // app as it is now rather than as it was when the window opened.
            if let Some(devtools) = devtools.as_ref() {
                devtools.refresh_tree(runner.host());
            }
            // The panel's visibility reaches the overlay stack and the keyboard
            // here, not in the widget: a hidden drawer that stayed interactive
            // would eat every press down its column, and a panel that closed
            // while holding focus would strand the keyboard on a node with no
            // children. Called every frame — `sync` compares the visibility
            // itself and does nothing when it has not moved.
            if let Some(devtools) = devtools.as_mut() {
                devtools.sync(runner.host_mut());
            }
            // Everything that drives the devtools lives *outside* the tree: the
            // shortcut and the pick are answered in `key`/`pointer`, before the
            // tree, and a consumed event produces no platform event at all — so
            // nothing would wake the loop and the panel would change without
            // ever being drawn. The change is noticed here instead, and turned
            // into a frame request. Only on a change: requesting one per hook
            // would keep the redraw loop from ever settling.
            let now = Self::outside_state(devtools.as_ref(), picker.as_ref());
            if outside_was.as_ref() != Some(&now) {
                *outside_was = Some(now);
                // The highlight is retargeted before the frame so the box this
                // frame paints is around the element the pick just made, not
                // the one before it.
                if let Some(picker) = picker.as_ref() {
                    picker.sync_highlight(runner.host_mut());
                }
                runner.request_frame(platform);
            }
            runner.pump(platform);
            self.publish_standalone();
        }

        // The shortcut, before the tree: a keystroke that opens the panel should
        // not also type into whatever had focus.
        fn key(&mut self, event: &floom_types::KeyEvent) -> bool {
            if let Some(picker) = self.picker.as_ref()
                && picker.handle_key(event)
            {
                return true;
            }
            self.devtools
                .as_mut()
                .is_some_and(|devtools| devtools.handle_key(event))
        }

        // The pick, before the tree: clicking a button to inspect it must not
        // also press it. The host owns the mapping from a point to a live-tree
        // key, because it owns the tree.
        fn pointer(&mut self, event: &floom_types::PointerEvent) -> bool {
            let (Some(picker), Some(runner)) = (self.picker.as_ref(), self.runner.as_ref()) else {
                return false;
            };
            let host = runner.host();
            let consumed = picker.pointer(event, |point| {
                host.element_at(point).map(floom_app::WidgetHost::node_key)
            });
            // A committed pick selects the element the readout is about. The
            // panel only learns that in `update`, so the next frame is requested
            // from `events` — which compares the state — rather than here, where
            // there is no platform to ask.
            picker.commit_selection();
            consumed
        }

        fn poll_interval(&self) -> Option<std::time::Duration> {
            // A driven app has to notice a request that arrives while idle.
            self.drive
                .is_some()
                .then(|| std::time::Duration::from_millis(20))
        }

        fn about_to_wait(&mut self, platform: &mut WinitPlatform) {
            self.answer_driver(platform);
            if let Some(runner) = self.runner.as_mut() {
                runner.pump(platform);
            }
            if let Some(runner) = self.runner.as_ref()
                && let Some(window) = runner.primary_window()
                && runner.host().needs_frame()
            {
                platform.request_frame(window);
            }
            self.publish_standalone();
        }
    }

    let windows = vec![floom_platform::WindowConfig {
        title: title.to_string(),
        size,
        resizable: true,
    }];
    run(
        DevtoolsApp {
            build: Some(build),
            readout: Some(readout),
            runner: None,
            devtools: None,
            picker: None,
            outside_was: None,
            drive: None,
            standalone: None,
        },
        windows,
    )
}

/// Run a Floom app in a terminal — a deprecated alias for [`run`] on the TUI
/// backend, which the unified entry picks automatically under `--features tui`.
///
/// ```
/// use floom::prelude::*;
/// # #[cfg(feature = "tui")]
/// # fn doc() -> Result<(), String> {
/// let mut host = WidgetHost::new();
/// host.mount_root(LayoutStyle::default(), Text::new("hello terminal"));
/// // floom::run_tui(|host| { /* mount your tree */ });
/// # let _ = host;
/// # Ok(())
/// # }
/// ```
#[cfg(feature = "tui")]
#[deprecated(note = "use `floom::run`")]
pub fn run_tui<F>(build: F) -> Result<(), String>
where
    F: FnOnce(&mut floom_app::WidgetHost) + 'static,
{
    run("floom", floom_types::Size::new(800.0, 600.0), build)
}

/// Run a Floom app on Android — a deprecated alias for [`run`], which picks
/// this backend automatically under `--features mobile,renderer-gpu` on
/// `android`.
///
/// The `android_main` seam is unchanged: winit needs the `AndroidApp` the OS
/// passes in, so the glue calls [`floom_platform_android::set_android_app`]
/// **exactly once** before this. In a `native-activity` app:
///
/// ```ignore
/// #[no_mangle]
/// fn android_main(app: AndroidApp) -> Result<(), String> {
///     floom_platform_android::set_android_app(app);
///     floom::run_android("my app", Size::new(360.0, 640.0), |host| {
///         host.mount_root(LayoutStyle::default(), Text::new("hello android"));
///     })
/// }
/// ```
#[cfg(all(feature = "mobile", feature = "renderer-gpu", target_os = "android"))]
#[deprecated(note = "use `floom::run`")]
pub fn run_android<F>(title: &str, size: floom_types::Size, build: F) -> Result<(), String>
where
    F: FnOnce(&mut floom_app::WidgetHost) + 'static,
{
    run(title, size, build)
}

/// Run a Floom app in a web browser — a deprecated alias for [`run`], which picks
/// this backend automatically under `--features web` on `wasm32`. Pixels are
/// rasterised on the CPU by `floom-renderer-web` and blitted to a `<canvas>` (id
/// `floom-canvas`, or the first `<canvas>` found).
///
/// ```
/// use floom::prelude::*;
/// # #[cfg(feature = "web")]
/// # fn doc() -> Result<(), String> {
/// let mut host = WidgetHost::new();
/// host.mount_root(LayoutStyle::default(), Text::new("hello web"));
/// floom::run_web(|_host: &mut WidgetHost| {});
/// # let _ = host;
/// # Ok(())
/// # }
/// ```
#[cfg(feature = "web")]
#[deprecated(note = "use `floom::run`")]
pub fn run_web<F>(build: F) -> Result<(), String>
where
    F: FnOnce(&mut floom_app::WidgetHost) + 'static,
{
    run("floom", floom_types::Size::new(800.0, 600.0), build)
}

/// The beginner-facing stable surface: the semantic widgets a screen is made of
/// and the value types they take, nothing else.
///
/// Type erasure, contexts, scene, the reactive graph and the custom-widget
/// contracts stay explicit under [`crate::advanced`] and [`crate::reactive`];
/// the crate-level compile-fail examples show what that keeps out. The layout
/// [`Axis`](floom_core::Axis) wins the glob over the widgets crate's
/// `floom_widgets::Axis`, which stays at its own path.
pub mod prelude {
    // --- Semantic widgets (floom-widgets) -------------------------------
    pub use floom_widgets::NativeSurface;
    pub use floom_widgets::{
        AnimatedContent, Button, Canvas, Conditional, Container, Crossfade, Divider, Grid, Icon,
        Image, ImageFit, InteractionState, List, Opacity, Progress, ShaderBox,
        SharedTransitionLayout, Spacer, Spinner, Stack, Switch, Text,
    };

    // --- Composite controls (floom-ui-composites, one layer up) ----------
    // `Labeled`, `NavHandle`, `NavHost`, `NavDestination`, `NavigationBar`,
    // `NavigationDrawer`, `NavigationRail`, `Overlay`, `Dialog`, `Popup`,
    // `BottomSheet`, `Tabs`, `Slider`, `Radio`, `Checkbox` and `TextField` are
    // decisions about what a control *looks like*, not primitives, so they live
    // in `floom-ui-composites` -- a separate workspace the root one `exclude`s.
    // Depend on it directly for them. What stays is layout arithmetic plus the
    // controls no kit contests: `Stack`, `List`, `Grid`, `Conditional`,
    // `Crossfade`, `AnimatedContent`, `Opacity`, `Scroll`, `Progress`, `Switch`.

    // --- App shell (floom-app) -------------------------------------------
    pub use floom_app::{AppRunner, FrameStats, NodeId, RunStats, WidgetHost};

    // --- Runtime primitives (floom-core) ---------------------------------
    pub use floom_core::{
        Align, Axis, Child, ChildKey, Event, LayoutRequest, Length, Point, Rect, Size,
    };

    // --- Layout style + input value types --------------------------------
    pub use floom_layout::LayoutStyle;
    pub use floom_types::{PointerEvent, ScrollEvent};

    // --- Motion vocabulary ------------------------------------------------
    // `WidgetHost::animate` is one call, but it takes this vocabulary, and an
    // app that cannot spell `Tween` or `Easing` cannot animate anything. It
    // rides in the prelude for the same reason `LayoutStyle` does: it is a
    // value an app *writes*, not a contract it implements.
    pub use floom_animation::{AnimId, AnimKind, Tween};
    pub use floom_types::{
        CompositorProp, Easing, PresenceChannel, PresenceTransition, RepeatMode, Transition,
    };

    // --- Self-drawn value types -------------------------------------------
    // A `Canvas` painter writes `Path`s and `Stroke`s in app colors; without
    // these the canvas is unnameable from the beginner surface. Same rule as
    // the motion vocabulary: values an app writes, not contracts it implements.
    pub use floom_types::{Brush, Color, Filter, LineCap, LineJoin, Path, Shader, Shadow, Stroke};
    // `PresenceTransition` is the other half of the motion vocabulary:
    // `Transition` answers "this value changed", it answers "this subtree
    // appeared or disappeared".

    // `RwSignal` moved to `floom::reactive`: a beginner should reach for
    // `counter.value(0)` and never have to know a signal exists. Every entry here
    // is something an app writes in the widget DSL; a signal is the machinery
    // under that, not part of it.
}

/// Mutable state: signals, scopes, and the traits that read and write them.
///
/// Not in the prelude: most apps should not hold a signal, and every widget that
/// hides one (`counter.value(0)`, `text_field(initial)`, `canvas.repaint_on(..)`)
/// is the shorter route. An app that outgrows them pays one `use`.
///
/// `RwSignal`, `ReadSignal`, `WriteSignal`; the `SignalGet` / `SignalUpdate` /
/// `SignalWith` traits; `Scope` and the effect / memo / derived constructors.
/// Re-exported from [`floom_signal`], the only reactive implementation in the tree.
pub mod reactive {
    // Includes floom-signal's deprecated free functions, kept only for
    // compatibility; do not surface more of them than necessary.
    #[allow(deprecated)]
    pub use floom_signal::{
        Context, Effect, Memo, ReadSignal, RwSignal, Scope, SignalGet, SignalUpdate, SignalWith,
        Trigger, WriteSignal, batch, create_derived_rw_signal, create_effect,
        create_global_rw_signal, create_memo, create_rw_signal, create_signal, create_trigger,
        provide_context, untrack, use_context, with_scope,
    };
}

/// Everything the prelude keeps out — custom-widget contracts, type erasure,
/// semantics vocabulary — behind an explicit door.
pub mod advanced {
    // Custom-widget authoring contracts (L1).
    pub use floom_core::{
        CreateContext, ElementId, EventContext, PaintContext, ResourceId, SemanticsHint,
        SemanticsRole, UpdateContext, Widget, WidgetAny,
    };
    // Layout engine seam for custom measure logic.
    pub use floom_layout::{LayoutEngine, MeasureFn};
    // The declarative motion a widget returns from `Widget::animation`: only
    // nameable by someone implementing that contract, which is what keeps it
    // out of the prelude.
    pub use floom_types::{AnimationSpec, RepeatSpec};
    // The accessibility bridge shared by widget crates.
    pub use floom_widgets::{to_core_role, to_core_state};
}
