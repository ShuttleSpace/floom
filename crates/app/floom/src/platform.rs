// SPDX-License-Identifier: MIT
//! The one platform door.
//!
//! An app calls [`run`](crate::run) and, when it needs to know what the
//! compiled-in platform can do, [`require`](crate::platform::require). It never names a backend, never
//! chooses between `run_desktop` / `run_android` / `run_web`, and never links a
//! backend crate directly.
//!
//! # Why a trait
//!
//! Every backend (`winit` desktop, Android, web, terminal, embedded) already
//! implements [`floom_platform::Platform`], but that trait is the *backend*
//! contract: it creates surfaces and polls events, and a caller that held one
//! would be writing the app loop itself. [`PlatformBackend`](crate::platform::PlatformBackend) is the *app*
//! contract — a name, a capability set, and one `run` that owns the loop — so
//! the facade can swap backends behind a single call.
//!
//! # What happens when a platform cannot do something
//!
//! A capability that is missing is a policy decision, not an error the caller
//! invents each time. [`require`](crate::platform::require) takes the policy:
//!
//! | Policy | Missing capability means |
//! |---|---|
//! | [`OnUnsupported::Warn`](crate::platform::OnUnsupported::Warn) | log and carry on without the feature |
//! | [`OnUnsupported::Fail`](crate::platform::OnUnsupported::Fail) | return [`PlatformError`](crate::platform::PlatformError) to the caller |
//! | [`OnUnsupported::Exit`](crate::platform::OnUnsupported::Exit) | log and `exit(1)` — the app cannot work at all |
//!
//! The default for [`run`](crate::run) is [`OnUnsupported::Fail`](crate::platform::OnUnsupported::Fail): a window that
//! can never paint is not a degraded app, it is a broken one.

use std::fmt;

use floom_app::WidgetHost;
pub use floom_platform::{Capability, PlatformCapabilities};
// The whole `floom-platform` ABI is also reachable as `floom::platform::…`:
// `platform` is a hand-written module (`require`, `current`, the backends), so
// the crate is merged in rather than aliased over it. Local items shadow the
// glob's same-named ones (e.g. our `embedded` backend module), keeping every
// existing path intact.
pub use floom_platform::*;

/// What to do when the compiled-in backend lacks a capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnUnsupported {
    /// Log on stderr and continue without the feature.
    Warn,
    /// Return an error so the caller can adapt.
    Fail,
    /// Log on stderr and terminate: without this capability the app cannot run.
    Exit,
}

/// A capability the backend does not have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlatformError {
    /// Name of the backend that lacks the capability.
    pub backend: &'static str,
    /// The capability it cannot provide.
    pub capability: Capability,
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "platform backend `{}` does not support `{:?}`",
            self.backend, self.capability
        )
    }
}

impl std::error::Error for PlatformError {}

/// The app loop's request: one window, described without a backend in sight.
#[derive(Debug, Clone)]
pub struct AppRequest {
    /// Window title shown by the backend.
    pub title: String,
    /// Initial window size.
    pub size: floom_types::Size,
    /// Whether the user may resize the window.
    pub resizable: bool,
}

/// The mount closure handed to a backend, type-erased so the trait stays
/// object-safe. `Box<dyn FnOnce(..)>` is callable, so backends just call it.
pub type BuildFn = Box<dyn FnOnce(&mut WidgetHost) + 'static>;

/// The app-facing platform contract: every backend implements this.
pub trait PlatformBackend: Send + Sync {
    /// A human-readable backend name, used in diagnostics.
    fn name(&self) -> &'static str;

    /// What this backend can do.
    fn capabilities(&self) -> PlatformCapabilities;

    /// Run the app loop until the app quits.
    ///
    /// The backend owns window creation, event dispatch and the frame loop;
    /// `build` is called once, when the window exists, to mount the tree.
    fn run(&self, request: AppRequest, build: BuildFn) -> Result<(), String>;

    /// Whether `cap` is available.
    fn supports(&self, cap: Capability) -> bool {
        self.capabilities().supports(cap)
    }

    /// Check `cap`, applying `policy` when the backend lacks it.
    fn require(&self, cap: Capability, policy: OnUnsupported) -> Result<(), PlatformError> {
        if self.supports(cap) {
            return Ok(());
        }
        let error = PlatformError {
            backend: self.name(),
            capability: cap,
        };
        match policy {
            OnUnsupported::Warn => {
                eprintln!("warning: {error}; continuing without it");
                Ok(())
            }
            OnUnsupported::Fail => Err(error),
            OnUnsupported::Exit => {
                eprintln!("error: {error}");
                std::process::exit(1);
            }
        }
    }
}

/// Check a capability on the compiled-in backend.
pub fn require(cap: Capability, policy: OnUnsupported) -> Result<(), PlatformError> {
    current().require(cap, policy)
}

/// The backend compiled into this binary.
///
/// Selection is compile-time (`#[cfg]`), which is the whole point: one call site
/// works on every target the binary was built for, and a target the binary was
/// *not* built for fails loudly at [`run`](crate::run) instead of silently
/// doing nothing.
///
/// The cascade mirrors the targets the backends target: a browser tab (wasm +
/// `web`), an Android surface (`mobile` + target `android`), a desktop GPU
/// window (`desktop` + `renderer-gpu`), a terminal (`tui`), an embedded board
/// (`embedded`), and the two full mobile/desktop OSes — iOS (`ios` + target
/// `ios`) and HarmonyOS (`harmony` + target_env `ohos`) — which are first-class
/// OS backends, not embedded boards. Each of the last two runs the software
/// renderer and presents into the native window its OS host hands it.
pub fn current() -> &'static dyn PlatformBackend {
    #[cfg(all(feature = "web", target_arch = "wasm32"))]
    {
        return &web::WebBackend;
    }
    #[cfg(all(feature = "mobile", feature = "renderer-gpu", target_os = "android"))]
    {
        return &android::AndroidBackend;
    }
    #[cfg(all(
        feature = "desktop",
        feature = "renderer-gpu",
        not(target_arch = "wasm32"),
        not(target_os = "android")
    ))]
    {
        return &desktop::DesktopBackend;
    }
    // The desktop this build has when it has no GPU bundle: same window, same
    // loop, the software rasteriser instead.
    #[cfg(all(
        feature = "desktop",
        feature = "renderer-software",
        not(feature = "renderer-gpu"),
        not(target_arch = "wasm32"),
        not(target_os = "android")
    ))]
    #[allow(unreachable_code)]
    {
        return &desktop_software::DesktopSoftwareBackend;
    }
    #[cfg(all(
        feature = "tui",
        not(target_arch = "wasm32"),
        not(target_os = "android")
    ))]
    #[allow(unreachable_code)]
    {
        return &tui::TuiBackend;
    }
    // An embedded board: a framebuffer and the software rasteriser. It runs
    // anywhere with no window manager and no GPU, but iOS and HarmonyOS are
    // *not* embedded boards — they have real window systems and their own
    // backends above — so this fallback explicitly excludes them.
    #[cfg(all(
        feature = "embedded",
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios"),
        not(target_env = "ohos")
    ))]
    #[allow(unreachable_code)]
    {
        return &embedded::EmbeddedBackend;
    }
    // iOS and HarmonyOS are full OSes with their own feature bundles and
    // siblings, ahead of the generic embedded fallback (which must not swallow
    // them: it is gated on `not ios/ohos` below).
    #[cfg(all(feature = "ios", target_os = "ios"))]
    #[allow(unreachable_code)]
    {
        return &ios::IosBackend;
    }
    // `harmony-winit` puts the event loop in Rust; plain `harmony` leaves the
    // frame clock with the ArkTS host. Both are real builds, so the newer one
    // wins only when it was asked for.
    #[cfg(all(feature = "harmony-winit", target_env = "ohos"))]
    #[allow(unreachable_code)]
    {
        return &ohos_winit::OhosWinitBackend;
    }
    #[cfg(all(feature = "harmony", target_env = "ohos"))]
    #[allow(unreachable_code)]
    {
        return &harmony::HarmonyBackend;
    }
    // No backend matches this build: the right feature bundle is off.
    #[allow(unreachable_code)]
    {
        &NO_BACKEND
    }
}

/// The stand-in when no backend feature is enabled.
///
/// Compiled even when a real backend is selected so the capability tests can
/// exercise the policy against a backend that has nothing.
#[cfg_attr(all(feature = "desktop", feature = "renderer-gpu"), allow(dead_code))]
struct NoBackend;

impl PlatformBackend for NoBackend {
    fn name(&self) -> &'static str {
        "none"
    }

    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::default()
    }

    fn run(&self, _request: AppRequest, _build: BuildFn) -> Result<(), String> {
        Err(
            "no platform backend compiled in: rebuild with a backend bundle, \
             e.g. `--features desktop,renderer-gpu`"
                .to_string(),
        )
    }
}

#[cfg_attr(all(feature = "desktop", feature = "renderer-gpu"), allow(dead_code))]
static NO_BACKEND: NoBackend = NoBackend;

/// One winit window driven by an `AppRunner`, with the presenter chosen by
/// `make`.
///
/// The GPU and software desktop backends share this: the loop, the redraw
/// draining and the "no presenter" report are the same code, and only the
/// presenter differs. `missing` is that report, worded for whichever entry the
/// caller came through.
/// What a caller can watch after every pump — a test hook, not a UI feature.
/// Named because spelling it inline twice is what `clippy::type_complexity`
/// objects to, and because the name is the explanation.
#[cfg(all(
    feature = "desktop",
    any(feature = "renderer-gpu", feature = "renderer-software"),
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
type Observer<P> = Box<dyn FnMut(&mut floom_app::AppRunner<P>)>;

/// How a caller rebuilds the tree in place for in-process reload.
#[cfg(all(
    feature = "desktop",
    any(feature = "renderer-gpu", feature = "renderer-software"),
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
type Rebuilder = Box<dyn Fn(&mut floom_app::WidgetHost)>;

#[cfg(all(
    feature = "desktop",
    any(feature = "renderer-gpu", feature = "renderer-software"),
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
struct WinitClosureApp<P: floom_renderer::Presenter + 'static> {
    build: Option<BuildFn>,
    runner: Option<floom_app::AppRunner<P>>,
    make: fn() -> Option<P>,
    missing: &'static str,
    /// Called after every pump. The seam the smoke tests use to watch frames
    /// from a public entry; `None` costs nothing.
    observe: Option<Observer<P>>,
    /// How to rebuild the tree in place. Present only for callers that asked for
    /// in-process reload; `floom::run` keeps its `FnOnce` build.
    rebuild: Option<Rebuilder>,
    /// Asked once per idle turn: "are the sources newer than the tree?"
    changed: Option<Box<dyn FnMut() -> bool>>,
    /// The command channel, when the app was started with `FLOOM_DRIVE`.
    drive: Option<floom_app::drive::server::Server>,
}

#[cfg(all(
    feature = "desktop",
    any(feature = "renderer-gpu", feature = "renderer-software"),
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
impl<P: floom_renderer::Presenter + 'static> floom_platform_desktop::winit_backend::WinitApp
    for WinitClosureApp<P>
{
    fn window_created(
        &mut self,
        platform: &mut floom_platform_desktop::winit_backend::WinitPlatform,
        window: floom_types::WindowId,
    ) {
        let mut host = floom_app::WidgetHost::new();
        // The menu bar is the shell's, not the app's: without an Edit menu
        // Cocoa turns `Cmd+V` into a menu action that has no item to land on,
        // so paste reaches nothing — including the native text field below.
        #[cfg(target_os = "macos")]
        floom_platform_desktop::install_edit_menu();
        // The SDK owns the AppKit seam, so an app that asks for a `TextInput`
        // gets the platform field without wiring a provider: the same rule the
        // iOS host follows. A window without a handle yet is not an error —
        // the painted fallback still works.
        #[cfg(target_os = "macos")]
        {
            match platform.native_view_parent(window) {
                Ok(parent) => {
                    let provider = floom_platform_desktop::MacTextProvider::new(parent);
                    if let Err(err) = host.register_native_provider(
                        Box::new(provider),
                        &[floom_native::NativeViewKind::TextInput],
                    ) {
                        eprintln!("floom: native text provider not registered: {err:?}");
                    }
                }
                Err(err) => eprintln!("floom: no native text provider: {err}"),
            }
        }
        // A driven app answers on a socket the driver names. Binding here
        // rather than in `floom::run` keeps every backend that reaches this
        // loop drivable with the same one call.
        self.drive = bind_drive_desktop();
        let _ = (platform, window);
        match self.build.take() {
            Some(build) => build(&mut host),
            // A reloading app has no `FnOnce` to spend: the first tree is just
            // the first rebuild.
            None => match self.rebuild.as_ref() {
                Some(rebuild) => rebuild(&mut host),
                None => return,
            },
        }
        // `WinitApp` has no error channel, so a machine that cannot make a
        // presenter is reported on stderr rather than panicking in the loop.
        let Some(presenter) = (self.make)() else {
            eprintln!("{}", self.missing);
            return;
        };
        self.runner = Some(floom_app::AppRunner::new(host, presenter));
    }

    fn events(&mut self, platform: &mut floom_platform_desktop::winit_backend::WinitPlatform) {
        if let Some(runner) = self.runner.as_mut() {
            runner.pump(platform);
            if let Some(observe) = self.observe.as_mut() {
                observe(runner);
            }
        }
    }

    fn poll_interval(&self) -> Option<std::time::Duration> {
        // A driven app has to answer a request that arrives while nothing else
        // is happening, so it wakes on its own schedule rather than on an event.
        if self.drive.is_some() {
            return Some(std::time::Duration::from_millis(20));
        }
        // A native text field changes on AppKit's thread without raising a winit
        // event, so the loop has to wake up on its own while one is mounted. The
        // interval is short enough to look immediate and only costs anything
        // while a field exists.
        #[cfg(target_os = "macos")]
        if floom_platform_desktop::text::live_fields() > 0 {
            return Some(std::time::Duration::from_millis(50));
        }
        // 200 ms: fast enough that a reload feels immediate, slow enough that an
        // idle reloading app still costs a quarter of nothing.
        self.changed
            .as_ref()
            .map(|_| std::time::Duration::from_millis(200))
    }

    fn about_to_wait(
        &mut self,
        platform: &mut floom_platform_desktop::winit_backend::WinitPlatform,
    ) {
        // Sources are checked here rather than on a timer thread: the loop is
        // already idle, and a rebuild has to happen on the thread that owns the
        // tree.
        if self.changed.as_mut().is_some_and(|changed| changed())
            && let (Some(rebuild), Some(runner)) = (self.rebuild.as_ref(), self.runner.as_mut())
        {
            runner.host_mut().remount(|host| rebuild(host));
        }
        // Drain once more so redraws requested during `events` are picked up
        // before the loop blocks.
        if let Some(runner) = self.runner.as_mut() {
            runner.pump(platform);
        }
        self.answer_driver(platform);
        // Nothing in the window said "repaint me": a driver wrote a field's
        // text, or a host-side call marked the content dirty. The runner knows
        // it wants a frame; the host is the only thing that can ask for one, so
        // ask here rather than leaving the app showing the frame before.
        if let Some(runner) = self.runner.as_ref()
            && let Some(window) = runner.primary_window()
            && runner.host().needs_frame()
        {
            floom_platform::Platform::request_frame(platform, window);
        }
    }
}

#[cfg(all(feature = "desktop", feature = "renderer-gpu"))]
mod desktop {
    use floom_platform::WindowConfig;
    use floom_platform_desktop::winit_backend::run as winit_run;
    use floom_renderer_vello::VelloGpuPresenter;

    use super::{AppRequest, BuildFn, PlatformBackend, PlatformCapabilities};

    pub struct DesktopBackend;

    impl PlatformBackend for DesktopBackend {
        fn name(&self) -> &'static str {
            "desktop (winit + vello)"
        }

        fn capabilities(&self) -> PlatformCapabilities {
            PlatformCapabilities::desktop_default()
        }

        fn run(&self, request: AppRequest, build: BuildFn) -> Result<(), String> {
            winit_run(
                super::WinitClosureApp {
                    build: Some(build),
                    runner: None,
                    make: VelloGpuPresenter::new,
                    observe: None,
                    rebuild: None,
                    changed: None,
                    drive: None,
                    missing: "floom::run: no usable GPU adapter; a desktop window \
                              needs one to paint. `floom::run_desktop_software` \
                              paints without one.",
                },
                vec![WindowConfig {
                    title: request.title,
                    size: request.size,
                    resizable: request.resizable,
                }],
            )
        }
    }
}

#[cfg(all(
    feature = "desktop",
    any(feature = "renderer-gpu", feature = "renderer-software"),
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
impl<P: floom_renderer::Presenter + 'static> WinitClosureApp<P> {
    /// Answers whatever the command channel has received since the last frame.
    ///
    /// The server is taken out of `self` for the duration so the runner can be
    /// borrowed mutably beside it; a request that arrives mid-frame waits one
    /// frame, which is what keeps a driven run equal to a hand-driven one.
    fn answer_driver(
        &mut self,
        platform: &mut floom_platform_desktop::winit_backend::WinitPlatform,
    ) {
        let Some(mut server) = self.drive.take() else {
            return;
        };
        let window = self
            .runner
            .as_ref()
            .and_then(floom_app::AppRunner::primary_window);
        if let (Some(runner), Some(window)) = (self.runner.as_mut(), window) {
            floom_app::drive::server::answer(&mut server, runner, platform, window);
        }
        self.drive = Some(server);
    }
}

/// Desktop backend for machines without a GPU: the same winit window driven by
/// the software rasteriser.
///
/// A separate module rather than a branch inside `desktop`, because the two
/// bundles are separate features: a build with only `renderer-software` must not
/// mention vello at all, and a build with both picks vello for `floom::run` while
/// keeping this reachable through `floom::run_desktop_software`.
#[cfg(all(
    feature = "desktop",
    feature = "renderer-software",
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
pub mod desktop_software {
    use floom_platform::WindowConfig;
    use floom_platform_desktop::winit_backend::run as winit_run;
    use floom_renderer_software::SoftwarePresenter;

    use super::{
        AppRequest, BuildFn, Observer, PlatformBackend, PlatformCapabilities, WinitClosureApp,
    };

    /// The portable desktop backend: a winit window painting through the CPU
    /// renderer. `floom::run` picks the GPU one when both features are on.
    pub struct DesktopSoftwareBackend;

    impl PlatformBackend for DesktopSoftwareBackend {
        fn name(&self) -> &'static str {
            "desktop (winit + software)"
        }

        fn capabilities(&self) -> PlatformCapabilities {
            PlatformCapabilities::desktop_default()
        }

        fn run(&self, request: AppRequest, build: BuildFn) -> Result<(), String> {
            run_observed(request, build, None)
        }
    }

    /// Run a window with the software rasteriser, on any machine.
    pub fn run(request: AppRequest, build: BuildFn) -> Result<(), String> {
        run_observed(request, build, None)
    }

    /// The same window, with a hook that sees every pump.
    ///
    /// This is what the smoke scripts watch: the frame count, the pixels, and
    /// the moment there is ink to look at. A public entry that CI never runs is
    /// a public entry nobody knows works.
    pub fn run_observed(
        request: AppRequest,
        build: BuildFn,
        observe: Option<Observer<SoftwarePresenter>>,
    ) -> Result<(), String> {
        winit_run(
            WinitClosureApp {
                build: Some(build),
                runner: None,
                make: || Some(SoftwarePresenter::new()),
                missing: "floom::run_desktop_software: the software presenter did not start",
                observe,
                rebuild: None,
                changed: None,
                drive: None,
            },
            vec![WindowConfig {
                title: request.title,
                size: request.size,
                resizable: request.resizable,
            }],
        )
    }
    /// A window that rebuilds its tree when `changed` says the sources moved.
    ///
    /// The tree is rebuilt in place: same window, same presenter, and whatever
    /// each widget carried across (`Widget::carry_state`). `changed` is the
    /// caller's watcher — this module does not know what a source file is, which
    /// is what keeps `floom` free of a hot-reload dependency.
    #[allow(clippy::too_many_arguments)]
    pub fn run_watched<F, C>(request: AppRequest, build: F, changed: C) -> Result<(), String>
    where
        F: Fn(&mut floom_app::WidgetHost) + 'static,
        C: FnMut() -> bool + 'static,
    {
        // Swap in an owned closure so the loop can call it more than once.
        let build: Box<dyn Fn(&mut floom_app::WidgetHost)> = Box::new(build);
        winit_run(
            WinitClosureApp::<SoftwarePresenter> {
                build: None,
                runner: None,
                make: || Some(SoftwarePresenter::new()),
                missing: "floom::run_desktop_software: the software presenter did not start",
                observe: None,
                rebuild: Some(build),
                changed: Some(Box::new(changed)),
                drive: None,
            },
            vec![WindowConfig {
                title: request.title,
                size: request.size,
                resizable: request.resizable,
            }],
        )
    }
}

/// Terminal backend: the `floom-platform-tui` run loop behind the same door.
#[cfg(all(
    feature = "tui",
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
mod tui {
    use std::io::Stdout;

    use floom_app::{AppRunner, WidgetHost};
    use floom_platform_tui::{TuiApp, TuiPlatform};
    use floom_renderer_tui::{TerminalSize, TuiPresenter};

    use super::{AppRequest, BuildFn, PlatformBackend, PlatformCapabilities};

    pub struct TuiBackend;

    impl PlatformBackend for TuiBackend {
        fn name(&self) -> &'static str {
            "tui (terminal)"
        }

        fn capabilities(&self) -> PlatformCapabilities {
            PlatformCapabilities::tui_default()
        }

        fn run(&self, _request: AppRequest, build: BuildFn) -> Result<(), String> {
            struct ClosureApp {
                build: Option<BuildFn>,
                runner: Option<AppRunner<TuiPresenter<Stdout>>>,
            }

            impl TuiApp for ClosureApp {
                fn events(&mut self, platform: &mut TuiPlatform) {
                    if let Some(build) = self.build.take() {
                        let mut host = WidgetHost::new();
                        build(&mut host);
                        let size = platform.size();
                        let presenter = TuiPresenter::new(
                            TerminalSize::new(size.cols, size.rows),
                            std::io::stdout(),
                        );
                        self.runner = Some(AppRunner::new(host, presenter));
                    }
                    if let Some(runner) = self.runner.as_mut() {
                        runner.pump(platform);
                    }
                }
            }

            floom_platform_tui::run(ClosureApp {
                build: Some(build),
                runner: None,
            })
        }
    }
}

/// Embedded backend: a framebuffer and the software rasteriser.
///
/// The board has no window manager and no GPU: it has a rectangle of memory
/// and a way to receive input. The platform half owns the memory, the
/// software presenter draws into it, and the frame is copied across — which
/// is the embedded equivalent of a swap-chain present.
///
/// Unlike the other backends this one is not driven by an operating system
/// event source, so the loop ends when the board asks it to: the platform
/// counts frames, and the board stops it by closing the window or by asking
/// for an exit.
#[cfg(feature = "embedded")]
pub mod embedded {
    use floom_app::{AppRunner, WidgetHost};
    use floom_platform::{Platform, WindowConfig};
    use floom_platform_embedded::EmbeddedPlatform;
    use floom_renderer_software::SoftwarePresenter;

    use super::{AppRequest, BuildFn, PlatformBackend, PlatformCapabilities};

    /// The embedded backend: a framebuffer and the software rasteriser.
    pub struct EmbeddedBackend;

    impl PlatformBackend for EmbeddedBackend {
        fn name(&self) -> &'static str {
            "embedded (framebuffer)"
        }

        fn capabilities(&self) -> PlatformCapabilities {
            PlatformCapabilities::embedded_default()
        }

        fn run(&self, request: AppRequest, build: BuildFn) -> Result<(), String> {
            let mut platform = EmbeddedPlatform::new();
            platform.create_window(WindowConfig {
                title: request.title,
                size: request.size,
                resizable: request.resizable,
            });
            run_frames(&mut platform, build);
            Ok(())
        }
    }

    /// Run the embedded loop against `platform`, and report the frames served.
    ///
    /// The loop ends when the platform says so: the board closes the window,
    /// asks for an exit, or the frame limit it was given is reached. A board
    /// that has nothing left to show says so with
    /// [`EmbeddedPlatform::request_exit`].
    ///
    /// The frame is copied into the platform's framebuffer after every frame,
    /// which is the embedded equivalent of a swap-chain present: the software
    /// presenter owns a CPU buffer, and this is the step that puts it on the
    /// "screen".
    pub fn run_frames(platform: &mut EmbeddedPlatform, build: BuildFn) -> u64 {
        let mut host = WidgetHost::new();
        build(&mut host);
        // The presenter sizes its buffer when it attaches to the window,
        // which the runner does on the first pump.
        let mut runner = AppRunner::new(host, SoftwarePresenter::new());

        let mut frames = 0u64;
        while platform.count_frame() {
            runner.pump(platform);
            let frame = runner.presenter().pixels();
            if let Some(surface) = platform.framebuffer_mut() {
                surface.present(frame);
            }
            frames += 1;
        }
        frames
    }
}

/// iOS and HarmonyOS backends: full OS platforms, each behind its own feature.
///
/// Both follow the `ohos-rs`/UIKit model: the OS host owns the window and the
/// loop, and hands Rust a native surface (a `UIView` drawable or an ArkUI
/// `XComponent` `OHNativeWindow`). Rust's job is the pixels. The software
/// renderer runs into an in-memory staging platform — the same CPU framebuffer
/// the embedded board uses, which is a rendering detail, not a claim that
/// these OSes are embedded — and every frame is presented into the native
/// surface by the sibling crate's C ABI seam
/// ([`floom_platform_ios::present`] / [`floom_platform_harmony::present`]).
///
/// The loop is bounded by the stage's `count_frame()` the same way the embedded
/// backend is: the OS host stops it by releasing the surface. A build without
/// a bound native surface simply presents nowhere, which is exactly what a
/// headless cross-compile does.
#[cfg(all(feature = "ios", target_os = "ios"))]
mod ios {
    use super::{AppRequest, BuildFn, PlatformBackend, PlatformCapabilities};

    /// The iOS backend: UIKit window + software renderer + native present.
    pub struct IosBackend;

    impl PlatformBackend for IosBackend {
        fn name(&self) -> &'static str {
            "ios (UIKit + software)"
        }

        fn capabilities(&self) -> PlatformCapabilities {
            floom_platform_ios::capabilities()
        }

        fn run(&self, request: AppRequest, build: BuildFn) -> Result<(), String> {
            super::run_os_frames(
                request,
                build,
                floom_platform_ios::IOS_PLATFORM_ID,
                floom_platform_ios::capabilities(),
                floom_platform_ios::display_scale(),
                floom_platform_ios::present,
            )
        }
    }
}

/// The `android_main` body: hand the `AndroidApp` to the platform, then run.
///
/// Split out of the [`android_app!`](crate::android_app) macro so the hand-over
/// happens in one auditable place. winit refuses to build the event loop without
/// the handle, and `android_main` is the only frame that ever sees it.
#[cfg(all(feature = "mobile", target_os = "android"))]
pub fn start_android(
    android_app: floom_platform_android::AndroidApp,
    size: floom_types::Size,
    build: BuildFn,
) {
    floom_platform_android::set_android_app(android_app);
    if let Err(err) = crate::run(env!("CARGO_PKG_NAME"), size, build) {
        eprintln!("floom: {err}");
    }
}

/// The iOS host-driven path: UIKit owns the run loop and asks for each frame,
/// the way the ArkTS shell does on HarmonyOS. The blocking [`crate::run`] is
/// the wrong door here — a `UIApplicationMain` that never returns cannot be
/// pumped from inside itself.
#[cfg(all(feature = "ios", target_os = "ios"))]
pub mod ios_host {
    /// Shape a Han line and leave the `.notdef` count where `simctl` can read it.
    ///
    /// A screenshot cannot answer "did the face resolve": a tofu box and a stroke
    /// carry about the same ink at 14px. Glyph id 0 can. Opt-in through the
    /// environment because this is a diagnostic, not something a shipped app does --
    /// `simctl launch` forwards `SIMCTL_CHILD_FLOOM_GLYPH_REPORT` to the app.
    fn write_glyph_report() {
        use floom_text::{TextLayoutOptions, TextShaper};

        if std::env::var_os("FLOOM_GLYPH_REPORT").is_none() {
            return;
        }
        let mut shaper = TextShaper::new();
        let shaped = shaper.shape(
            "\u{4f60}\u{597d}\u{4e16}\u{754c}",
            &TextLayoutOptions::default(),
        );
        let notdef = shaped
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter())
            .filter(|glyph| glyph.id == 0)
            .count();
        let path = std::env::temp_dir().join("floom-glyphs.txt");
        let _ = std::fs::write(&path, format!("notdef={notdef}\n"));
        println!("floom: glyph report notdef={notdef} at {}", path.display());
    }

    use std::cell::RefCell;

    use floom_app::{AppRunner, WidgetHost};
    use floom_platform::{
        HostPlatform, Modifiers, Platform, PlatformEvent, PointerButton, WindowConfig, WindowId,
    };
    use floom_renderer_software::SoftwarePresenter;
    use floom_types::Point;

    use super::{AppRequest, BuildFn};

    /// The live app. Thread-local because UIKit calls every export from its own
    /// thread and none of this is `Send`.
    struct Hosted {
        platform: HostPlatform,
        runner: AppRunner<SoftwarePresenter>,
        window: WindowId,
        /// Device pixels per logical point, as UIKit reported it.
        scale: f64,
        /// The safe area the host last pushed into layout.
        insets: floom_types::Insets,
        /// The drive channel, when `FLOOM_DRIVE` asked for one.
        drive: Option<floom_app::drive::server::Server>,
    }

    thread_local! {
        static APP: RefCell<Option<Hosted>> = const { RefCell::new(None) };
    }

    /// Build the tree and paint the first frame. `scale` is
    /// `UIScreen.main.scale`: UIKit hands out points, the host wants pixels.
    pub fn start(request: AppRequest, build: BuildFn, scale: f64) -> bool {
        write_glyph_report();
        let built = build;
        let mut platform = HostPlatform::new()
            .with_id(floom_platform_ios::IOS_PLATFORM_ID)
            .with_capabilities(floom_platform_ios::capabilities())
            .with_scale_factor(if scale > 0.0 { scale } else { 1.0 })
            // The Swift host installs the sink in `viewDidMoveToWindow`; until
            // then the adapter keeps the tree and publishes nothing.
            .with_accessibility(Box::new(
                floom_platform_ios::accessibility::IosAccessibility::new(),
            ));
        let window = platform.create_window(WindowConfig {
            title: request.title,
            size: request.size,
            resizable: request.resizable,
        });
        let mut host = WidgetHost::new();
        // iOS apps get the platform's text fields without registering anything:
        // the host is what reaches UIKit, so the SDK is the only place that can
        // hand it over.
        if let Err(err) = host.register_native_provider(
            Box::new(floom_platform_ios::IosTextProvider::new()),
            &[floom_native::NativeViewKind::TextInput],
        ) {
            eprintln!("floom-ios: native text provider not registered: {err:?}");
        }
        built(&mut host);
        let runner = AppRunner::new(host, SoftwarePresenter::new());
        platform.request_frame(window);
        APP.with(|slot| {
            let mut hosted = Hosted {
                platform,
                runner,
                window,
                scale: if scale > 0.0 { scale } else { 1.0 },
                insets: floom_types::Insets::ZERO,
                drive: bind_drive(),
            };
            apply_safe_area(&mut hosted);
            *slot.borrow_mut() = Some(hosted)
        });
        // UIKit reaches the widget tree only through here: the adapter knows the
        // node's id, and the id is resolved by the host that owns it.
        floom_platform_ios::accessibility::set_activate_sink(Box::new(|id| {
            APP.with(|slot| match slot.try_borrow_mut() {
                Ok(mut live) => live
                    .as_mut()
                    .is_some_and(|hosted| hosted.runner.host_mut().activate(id)),
                // A frame is on the stack right now; the activation is dropped
                // rather than queued, because UIKit's caller expects an answer.
                Err(_) => false,
            })
        }));
        pump()
    }

    /// Binds the drive channel when `FLOOM_DRIVE` names an address.
    ///
    /// A simulator shares the host's loopback, so the same `floom drive` client
    /// reaches an app inside it; a device needs `iproxy` or a LAN address.
    fn bind_drive() -> Option<floom_app::drive::server::Server> {
        super::drive_server()
    }

    /// Run one frame: dispatch whatever the host queued, paint, blit.
    /// The insets UIKit reports are a floor on the root's padding, so content
    /// clears the status bar and the home indicator while backgrounds still
    /// paint edge to edge.
    fn apply_safe_area(hosted: &mut Hosted) {
        let insets = floom_platform_ios::packages::safe_area::safe_area_insets();
        if insets == hosted.insets {
            return;
        }
        hosted.insets = insets;
        let host = hosted.runner.host_mut();
        host.set_content_insets(insets);
        // Everything moved at once, so the published frames are now wrong and
        // no widget is going to report dirty for it.
        host.refresh_semantics();
    }

    pub fn pump() -> bool {
        APP.with(|slot| {
            let mut slot = slot.borrow_mut();
            let Some(app) = slot.as_mut() else {
                return false;
            };
            apply_safe_area(app);
            super::answer_drive(
                &mut app.drive,
                &mut app.runner,
                &mut app.platform,
                app.window,
            );
            app.runner.pump(&mut app.platform);
            let presenter = app.runner.presenter();
            let (width, height) = (presenter.width(), presenter.height());
            let painted = floom_platform_ios::present(presenter.pixels(), width, height);
            app.platform.request_frame(app.window);
            painted
        })
    }

    /// Forward one UIKit touch. `phase` is 0 down, 1 move, 2 up, 3 cancel;
    /// coordinates are pixels, so the caller multiplies points by the scale.
    pub fn touch(x: f64, y: f64, phase: u32) -> bool {
        APP.with(|slot| {
            let mut slot = slot.borrow_mut();
            let Some(app) = slot.as_mut() else {
                return false;
            };
            // UIKit hands us device pixels; layout and hit testing are in
            // logical points, so the platform's own scale is divided out here.
            let scale = if app.scale > 0.0 { app.scale } else { 1.0 };
            let position = Point::new(x / scale, y / scale);
            let window = app.window;
            app.platform.push_event(PlatformEvent::PointerMoved {
                window,
                position,
                modifiers: Modifiers::empty(),
            });
            if phase == 0 || phase == 2 {
                app.platform.push_event(PlatformEvent::PointerButton {
                    window,
                    position,
                    button: PointerButton::Primary,
                    pressed: phase == 0,
                    modifiers: Modifiers::empty(),
                });
            }
            app.platform.request_frame(window);
            true
        })
    }

    /// Forward one hardware key: `usage` is UIKit's `UIKeyboardHIDUsage` raw
    /// value, `pressed` is down/up, and `modifiers` carries the four
    /// [`Modifiers`] bits the host translated `UIKeyModifierFlags` into.
    ///
    /// Returns false when the usage has no canonical key, so the host knows the
    /// framework ignored it and can pass the press on to UIKit.
    pub fn key(usage: u32, pressed: bool, modifiers: u8) -> bool {
        let code = floom_platform_ios::key_code_from_hid(usage);
        if code == floom_platform::KeyCode::NONE {
            return false;
        }
        APP.with(|slot| {
            let mut slot = slot.borrow_mut();
            let Some(app) = slot.as_mut() else {
                return false;
            };
            let window = app.window;
            app.platform.push_event(PlatformEvent::Key {
                window,
                code,
                pressed,
                repeat: false,
                modifiers: Modifiers::from_bits(modifiers),
            });
            app.platform.request_frame(window);
            true
        })
    }
}

/// The OHOS driver that owns the event loop in Rust (see the module docs).
#[cfg(all(feature = "harmony-winit", target_env = "ohos"))]
pub mod ohos_winit;

#[cfg(all(feature = "harmony", target_env = "ohos"))]
mod harmony {
    use super::{AppRequest, BuildFn, PlatformBackend, PlatformCapabilities};

    /// The HarmonyOS backend: ArkUI XComponent + software renderer + native present.
    pub struct HarmonyBackend;

    impl PlatformBackend for HarmonyBackend {
        fn name(&self) -> &'static str {
            "harmony (ArkUI + software)"
        }

        fn capabilities(&self) -> PlatformCapabilities {
            floom_platform_harmony::capabilities()
        }

        fn run(&self, request: AppRequest, build: BuildFn) -> Result<(), String> {
            // Not `run_os_frames`: the shell pushes touches into a queue and this
            // loop is the only thing that can hand them to the platform, because
            // it owns the `HostPlatform` the widgets are driven through.
            #[cfg(target_env = "ohos")]
            super::run_os_frames_with_input(
                request,
                build,
                floom_platform_harmony::HARMONY_PLATFORM_ID,
                floom_platform_harmony::capabilities(),
                floom_platform_harmony::display_scale(),
                floom_platform_harmony::present,
                |platform, window| {
                    for text in floom_platform_harmony::take_ime_commits() {
                        floom_platform_harmony::log(&format!("ime commit {text:?}"));
                        platform
                            .push_event(floom_platform::PlatformEvent::ImeCommit { window, text });
                    }
                    if floom_platform_harmony::take_back_requests() {
                        floom_platform_harmony::log("back");
                        platform.push_event(floom_platform::PlatformEvent::Back { window });
                    }
                    let scale = floom_platform_harmony::display_scale() as f64;
                    for touch in floom_platform_harmony::take_touches() {
                        // The shell reports device pixels; layout is in points.
                        let position = floom_types::Point::new(touch.x / scale, touch.y / scale);
                        platform.push_event(floom_platform::PlatformEvent::PointerMoved {
                            window,
                            position,
                            modifiers: floom_platform::Modifiers::NONE,
                        });
                        if touch.phase == 0 || touch.phase == 2 {
                            platform.push_event(floom_platform::PlatformEvent::PointerButton {
                                window,
                                position,
                                button: floom_platform::PointerButton::Primary,
                                pressed: touch.phase == 0,
                                modifiers: floom_platform::Modifiers::NONE,
                            });
                        }
                    }
                },
            )
        }
    }
}

/// The frame pump shared by the two OS backends.
///
/// The OS host owns the window and the loop; Rust owns the pixels. The staging
/// platform is the OS-neutral [`HostPlatform`] from `floom-platform` — an event
/// queue and a sized surface, with **no** embedded/frameboard dependency —
/// because the real surface lives in ArkUI/UIKit, not in Rust. Each rendered
/// frame is presented into that native surface through `present`. The loop is
/// driven by `request_frame`/`poll_events` and stops when the host releases the
/// surface (a failed present) rather than spinning.
#[cfg(any(
    all(feature = "ios", target_os = "ios"),
    all(feature = "harmony", target_env = "ohos")
))]
/// `run_os_frames` plus a hook that runs before every pump.
///
/// Kept separate rather than as a parameter on the common path: only a backend
/// whose input arrives out of band needs it, and every other caller would pass a
/// closure that does nothing.
#[cfg(any(feature = "harmony", feature = "ios"))]
#[allow(clippy::too_many_arguments)]
fn run_os_frames_with_input(
    request: AppRequest,
    build: BuildFn,
    id: floom_types::PlatformId,
    caps: PlatformCapabilities,
    scale: f32,
    present: fn(&[u8], u32, u32) -> bool,
    mut before_pump: impl FnMut(&mut floom_platform::HostPlatform, floom_types::WindowId),
) -> Result<(), String> {
    use floom_app::{AppRunner, WidgetHost};
    use floom_platform::{HostPlatform, Platform, WindowConfig};
    use floom_renderer_software::SoftwarePresenter;

    let mut platform = HostPlatform::new()
        .with_id(id)
        .with_capabilities(caps)
        .with_scale_factor(scale as f64);
    let window = platform.create_window(WindowConfig {
        title: request.title,
        size: request.size,
        resizable: request.resizable,
    });
    let mut host = WidgetHost::new();
    build(&mut host);
    let mut runner = AppRunner::new(host, SoftwarePresenter::new());
    let mut drive = drive_server();
    platform.request_frame(window);
    loop {
        before_pump(&mut platform, window);
        answer_drive(&mut drive, &mut runner, &mut platform, window);
        runner.pump(&mut platform);
        let presenter = runner.presenter();
        let (width, height) = (presenter.width(), presenter.height());
        if !present(presenter.pixels(), width, height) {
            break;
        }
        platform.request_frame(window);
    }
    Ok(())
}

// Only `IosBackend::run` calls this. The `any(feature = "harmony", ...)` it used
// to carry compiled it on a macOS host whenever the features were on, where
// nothing could reach it — `-D warnings` said so, and was right: HarmonyOS went
// to `run_os_frames_with_input` because its touches arrive from ArkTS.
#[cfg(all(feature = "ios", target_os = "ios"))]
fn run_os_frames(
    request: AppRequest,
    build: BuildFn,
    id: floom_types::PlatformId,
    caps: PlatformCapabilities,
    scale: f32,
    present: fn(&[u8], u32, u32) -> bool,
) -> Result<(), String> {
    use floom_app::{AppRunner, WidgetHost};
    use floom_platform::{HostPlatform, Platform, WindowConfig};
    use floom_renderer_software::SoftwarePresenter;

    // The presenter allocates `size * scale` pixels, so this has to be the
    // surface's scale: presenting a logical-sized frame into a surface-sized
    // buffer paints one corner and leaves the rest black.
    let mut platform = HostPlatform::new()
        .with_id(id)
        .with_capabilities(caps)
        .with_scale_factor(scale as f64);
    let window = platform.create_window(WindowConfig {
        title: request.title,
        size: request.size,
        resizable: request.resizable,
    });
    let mut host = WidgetHost::new();
    build(&mut host);
    let mut runner = AppRunner::new(host, SoftwarePresenter::new());

    // The OS host drives the cadence on a real device via the sibling crate's
    // C ABI (vsync → `floom_*_present_frame`); `floom::run` here is the
    // standalone/testing entry. Queue the first redraw, then render-and-present
    // until the native present fails (surface released, or none bound in a
    // headless cross-build) so it terminates instead of spinning.
    let mut drive = drive_server();
    platform.request_frame(window);
    loop {
        answer_drive(&mut drive, &mut runner, &mut platform, window);
        runner.pump(&mut platform);
        let p = runner.presenter();
        let (w, h) = (p.width(), p.height());
        if !present(p.pixels(), w, h) {
            break;
        }
        platform.request_frame(window);
    }
    Ok(())
}

/// Web backend: the `floom-platform-web` run loop behind the same door.
///
/// Only meaningful on `wasm32` — the backend's own `run` refuses any other target,
/// and the crate's `web` feature also pulls in `floom-renderer-web`.
#[cfg(all(feature = "web", target_arch = "wasm32"))]
mod web {
    use floom_app::{AppRunner, WidgetHost};
    use floom_platform_web::{WebApp, WebPlatform};
    use floom_renderer_web::WebPresenter;

    use super::{AppRequest, BuildFn, PlatformBackend, PlatformCapabilities};

    pub struct WebBackend;

    impl PlatformBackend for WebBackend {
        fn name(&self) -> &'static str {
            "web (wasm + canvas)"
        }

        fn capabilities(&self) -> PlatformCapabilities {
            // The browser's `navigator.gpu` probe decides the WebGPU bit; vello
            // negotiates it at presenter creation, so claim it optimistically.
            PlatformCapabilities::web_default(true)
        }

        fn run(&self, _request: AppRequest, build: BuildFn) -> Result<(), String> {
            struct ClosureApp {
                build: Option<BuildFn>,
                runner: Option<AppRunner<WebPresenter>>,
            }

            impl WebApp for ClosureApp {
                fn events(&mut self, platform: &mut WebPlatform) {
                    if let Some(build) = self.build.take() {
                        let mut host = WidgetHost::new();
                        if let Err(err) = host.register_native_provider(
                            Box::new(floom_platform_web::WebTextProvider::new()),
                            &[floom_native::NativeViewKind::TextInput],
                        ) {
                            // Not fatal: without a provider the field paints
                            // itself, exactly as it did before the DOM one
                            // existed.
                            floom_platform_web::log(&format!(
                                "floom-web: native text provider not registered: {err:?}"
                            ));
                        }
                        build(&mut host);
                        let presenter = WebPresenter::new();
                        self.runner = Some(AppRunner::new(host, presenter));
                    }
                    if let Some(runner) = self.runner.as_mut() {
                        runner.pump(platform);
                    }
                }
            }

            // The presenter finds the canvas by id (`floom-canvas`, falling
            // back to the page's first `<canvas>`), so the run loop and the
            // presenter agree on the same element.
            floom_platform_web::run(
                ClosureApp {
                    build: Some(build),
                    runner: None,
                },
                "floom-canvas",
            )
        }
    }
}

/// Android backend: the `floom-platform-android` run loop behind the same door.
///
/// The `android_main` seam — [`floom_platform_android::set_android_app`] called
/// exactly once before this — is unchanged: the caller still owns it, because the
/// `AndroidApp` arrives before any Rust entry point and winit needs it while
/// building the loop.
#[cfg(all(feature = "mobile", feature = "renderer-gpu", target_os = "android"))]
mod android {
    use floom_app::{AppRunner, WidgetHost};
    use floom_platform::WindowConfig;
    use floom_platform_android::{AndroidPlatform, AndroidRunner};
    use floom_renderer_vello::VelloGpuPresenter;

    use super::{AppRequest, BuildFn, PlatformBackend, PlatformCapabilities};

    pub struct AndroidBackend;

    impl PlatformBackend for AndroidBackend {
        fn name(&self) -> &'static str {
            "android (winit + vello)"
        }

        fn capabilities(&self) -> PlatformCapabilities {
            PlatformCapabilities::android_default()
        }

        fn run(&self, request: AppRequest, build: BuildFn) -> Result<(), String> {
            struct ClosureApp {
                build: Option<BuildFn>,
                runner: Option<AppRunner<VelloGpuPresenter>>,
                /// The window size the insets were read at, so rotation and the
                /// navigation bar switching mode re-read them exactly once.
                insets_for: Option<floom_types::Size>,
                /// Frames spent asking. `getRootWindowInsets` returns null until
                /// the window is attached, which is a frame or two after the
                /// first event, so the first few frames always re-read.
                insets_probes: u8,
            }

            /// Move the content clear of the status and navigation bars.
            ///
            /// Android reports the reserved region per window, in device
            /// pixels, so it has to be read after the window exists and
            /// re-read whenever the window changes shape (rotation, the
            /// navigation bar switching between gesture and three-button).
            fn apply_safe_area(
                insets_for: &mut Option<floom_types::Size>,
                insets_probes: &mut u8,
                runner: &mut AppRunner<VelloGpuPresenter>,
            ) {
                let size = runner.host().size();
                if *insets_probes >= 3 && *insets_for == Some(size) {
                    return;
                }
                *insets_probes = insets_probes.saturating_add(1);
                *insets_for = Some(size);
                runner.host_mut().set_content_insets(
                    floom_platform_android::packages::safe_area::safe_area_insets(),
                );
            }

            impl AndroidRunner for ClosureApp {
                fn events(&mut self, platform: &mut AndroidPlatform) {
                    if let Some(build) = self.build.take() {
                        let mut host = WidgetHost::new();
                        build(&mut host);
                        let Some(presenter) = VelloGpuPresenter::new() else {
                            eprintln!(
                                "floom::run: no usable GPU adapter; an Android surface needs one to paint"
                            );
                            return;
                        };
                        self.runner = Some(AppRunner::new(host, presenter));
                    }
                    if self.drive.is_none() {
                        self.drive = super::drive_server();
                    }
                    if let Some(runner) = self.runner.as_mut() {
                        apply_safe_area(&mut self.insets_for, &mut self.insets_probes, runner);
                        if let Some(window) = runner.primary_window() {
                            super::answer_drive(&mut self.drive, runner, platform, window);
                        }
                        runner.pump(platform);
                    }
                }

                fn about_to_wait(&mut self, platform: &mut AndroidPlatform) {
                    if let Some(runner) = self.runner.as_mut() {
                        apply_safe_area(&mut self.insets_for, &mut self.insets_probes, runner);
                        if let Some(window) = runner.primary_window() {
                            super::answer_drive(&mut self.drive, runner, platform, window);
                        }
                        runner.pump(platform);
                    }
                }
            }

            let windows = vec![WindowConfig {
                title: request.title,
                size: request.size,
                resizable: request.resizable,
            }];
            floom_platform_android::run(
                ClosureApp {
                    build: Some(build),
                    runner: None,
                    insets_for: None,
                    insets_probes: 0,
                    drive: None,
                },
                windows,
            )
        }
    }
}
/// Binds the desktop drive channel when `FLOOM_DRIVE` names an address.
///
/// One helper for every desktop entry: the plain closure loop and the devtools
/// loop are the same host and must expose the same drive vocabulary.
#[cfg(all(
    feature = "desktop",
    any(feature = "renderer-gpu", feature = "renderer-software"),
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
pub(crate) fn bind_drive_desktop() -> Option<floom_app::drive::server::Server> {
    let at = std::env::var("FLOOM_DRIVE").ok()?;
    match floom_app::drive::server::Server::bind(&at) {
        Ok(server) => {
            eprintln!("floom: driving on {}", server.at());
            Some(server)
        }
        Err(err) => {
            eprintln!("floom: cannot drive on {at}: {err}");
            None
        }
    }
}

/// Binds the drive channel when `FLOOM_DRIVE` names an address.
///
/// One helper for every host that runs its own loop: the desktop binds inside
/// its winit callback, but the OS-hosted platforms each get here with their own
/// runner, and three copies of "read the variable, bind, print" is how the
/// four vocabularies this channel exists to replace come back.
#[cfg(any(
    all(feature = "mobile", target_os = "android"),
    all(feature = "ios", target_os = "ios"),
    all(feature = "harmony", target_env = "ohos")
))]
fn drive_server() -> Option<floom_app::drive::server::Server> {
    // An app the shell forked cannot be given an environment, so Android names
    // the address with a system property instead (`debug.floom.drive`).
    #[cfg(all(feature = "mobile", target_os = "android"))]
    let at = std::env::var("FLOOM_DRIVE")
        .ok()
        .or_else(floom_platform_android::drive::drive_property)?;
    // OpenHarmony has neither: the ability reads the launch parameters and
    // forwards the address through the C ABI (`--ps floom_drive <addr>`).
    #[cfg(all(feature = "harmony", target_env = "ohos"))]
    let at = std::env::var("FLOOM_DRIVE")
        .ok()
        .or_else(crate::platform_harmony::drive_address)?;
    #[cfg(not(any(
        all(feature = "mobile", target_os = "android"),
        all(feature = "harmony", target_env = "ohos")
    )))]
    let at = std::env::var("FLOOM_DRIVE").ok()?;
    match floom_app::drive::server::Server::bind(&at) {
        Ok(server) => {
            eprintln!("floom: driving on {}", server.at());
            Some(server)
        }
        Err(err) => {
            eprintln!("floom: cannot drive on {at}: {err}");
            None
        }
    }
}

/// Answers every request waiting on `server`, if any.
#[cfg(any(
    all(feature = "mobile", target_os = "android"),
    all(feature = "ios", target_os = "ios"),
    all(feature = "harmony", target_env = "ohos")
))]
fn answer_drive<P>(
    server: &mut Option<floom_app::drive::server::Server>,
    runner: &mut floom_app::AppRunner<P>,
    platform: &mut impl floom_platform::Platform,
    window: floom_types::WindowId,
) where
    P: floom_renderer::Presenter,
{
    let Some(mut bound) = server.take() else {
        return;
    };
    floom_app::drive::server::answer(&mut bound, runner, platform, window);
    *server = Some(bound);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warn_policy_reports_and_continues() {
        let backend = NoBackend;
        assert!(
            backend
                .require(Capability::CLIPBOARD, OnUnsupported::Warn)
                .is_ok()
        );
    }

    #[test]
    fn fail_policy_returns_the_missing_capability() {
        let backend = NoBackend;
        let error = backend
            .require(Capability::CLIPBOARD, OnUnsupported::Fail)
            .expect_err("no backend has a clipboard");
        assert_eq!(error.capability, Capability::CLIPBOARD);
        assert_eq!(error.backend, "none");
        assert!(error.to_string().contains("does not support"));
    }

    #[test]
    fn a_run_without_a_backend_explains_what_to_enable() {
        let error = NoBackend
            .run(
                AppRequest {
                    title: "t".into(),
                    size: floom_types::Size::new(1.0, 1.0),
                    resizable: false,
                },
                Box::new(|_| {}),
            )
            .expect_err("no backend");
        assert!(error.contains("--features"), "{error}");
    }

    #[test]
    fn every_available_backend_has_a_name() {
        assert!(!current().name().is_empty());
    }
}
