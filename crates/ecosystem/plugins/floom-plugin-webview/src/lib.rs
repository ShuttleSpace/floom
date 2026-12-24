//! The `webview` plugin — a **native view** the framework does not paint
//! (`WKWebView`, Android/Linux `WebView`, Windows WebView2). [`enable`],
//! [`provider`], [`load_url`], [`post_message`], [`set_message_callback`],
//! [`diagnostics`], [`register`] are the unified API; each native half under
//! `native/<platform>/` is reached via FFI (Apple → ObjC `WKWebView`, Linux →
//! GTK/WebKitGTK, Windows → C++ WebView2, Android → Java `WebView`); the web,
//! tui and ohos arms refuse. Two contracts: `floom_webview.h` and the versioned
//! `floom-native-ffi` vtable, driven by the host via [`NativeViewProvider`].

#[cfg(all(target_os = "android", not(feature = "tui")))]
mod android;
#[cfg(all(target_os = "ios", not(feature = "tui")))]
mod ios;
#[cfg(all(target_os = "linux", not(target_env = "ohos"), not(feature = "tui")))]
mod linux;
#[cfg(all(target_os = "macos", not(feature = "tui")))]
mod macos;
#[cfg(all(target_env = "ohos", not(feature = "tui")))]
mod ohos;
#[cfg(all(target_os = "windows", not(feature = "tui")))]
mod windows;
// `web` and `tui` have no native-view capability to contribute; they are
// honest refusals that resolve the same unified names.
#[cfg(feature = "tui")]
mod tui;
#[cfg(all(
    any(target_arch = "wasm32", target_os = "unknown"),
    not(feature = "tui")
))]
mod web;

#[cfg(all(target_os = "android", not(feature = "tui")))]
pub use android::*;
#[cfg(all(target_os = "ios", not(feature = "tui")))]
pub use ios::*;
#[cfg(all(target_os = "linux", not(target_env = "ohos"), not(feature = "tui")))]
pub use linux::*;
#[cfg(all(target_os = "macos", not(feature = "tui")))]
pub use macos::*;
#[cfg(all(target_env = "ohos", not(feature = "tui")))]
pub use ohos::*;
#[cfg(feature = "tui")]
pub use tui::*;
#[cfg(all(
    any(target_arch = "wasm32", target_os = "unknown"),
    not(feature = "tui")
))]
pub use web::*;
#[cfg(all(target_os = "windows", not(feature = "tui")))]
pub use windows::*;

/// Registers this plugin with the process-wide table, using the active
/// platform's `enable`. The name is stable across platforms; what `enable` does
/// is the binding's business.
pub fn register() {
    #[cfg(all(target_os = "macos", not(feature = "tui")))]
    floom_platform::register_plugin("webview", macos::enable);
    #[cfg(all(target_os = "linux", not(target_env = "ohos"), not(feature = "tui")))]
    floom_platform::register_plugin("webview", linux::enable);
    #[cfg(all(target_os = "windows", not(feature = "tui")))]
    floom_platform::register_plugin("webview", windows::enable);
    #[cfg(all(target_os = "ios", not(feature = "tui")))]
    floom_platform::register_plugin("webview", ios::enable);
    #[cfg(all(target_os = "android", not(feature = "tui")))]
    floom_platform::register_plugin("webview", android::enable);
    #[cfg(all(target_env = "ohos", not(feature = "tui")))]
    floom_platform::register_plugin("webview", ohos::enable);
    #[cfg(all(
        any(target_arch = "wasm32", target_os = "unknown"),
        not(feature = "tui")
    ))]
    floom_platform::register_plugin("webview", web::enable);
    #[cfg(feature = "tui")]
    floom_platform::register_plugin("webview", tui::enable);
}
