//! A native camera preview the framework does not paint, driven through
//! [`floom_native_ffi::floom_native`] (`native/common/floom_camera.h`).
//!
//! `src/<platform>.rs` is the Rust FFI bridge; `native/<platform>/` is the
//! native half (`android/` is a Gradle module at the crate root): `android/` —
//! Java `FloomCameraView` over JNI, `native/{macos,ios,windows,linux,ohos}/` —
//! C/ObjC/C++ registering a `FloomNativeProviderV1` vtable via `extern "C"`.
//! `src/web.rs` uses `getUserMedia`; `src/tui.rs` is unsupported.

pub mod common;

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
#[cfg(feature = "tui")]
mod tui;
#[cfg(all(target_arch = "wasm32", not(feature = "tui")))]
mod web;
#[cfg(all(target_os = "windows", not(feature = "tui")))]
mod windows;

#[cfg(not(any(
    target_os = "android",
    target_os = "ios",
    target_os = "macos",
    target_os = "windows",
    target_os = "linux",
    target_env = "ohos",
    target_arch = "wasm32",
    feature = "tui",
)))]
mod unsupported;

/// The plugin's version.
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// The plugin's capability id.
pub fn capability() -> i32 {
    common::CAPABILITY
}

// A terminal backend (`feature = "tui"`) has no camera, so it overrides any
// platform half: the `tui` module is the only one re-exported when the feature
// is on, and the platform halves are not even compiled.
#[cfg(all(target_os = "android", not(feature = "tui")))]
pub use android::{disable, enable, provider, register};
#[cfg(all(target_os = "ios", not(feature = "tui")))]
pub use ios::{disable, enable, provider, register};
#[cfg(all(target_os = "linux", not(target_env = "ohos"), not(feature = "tui")))]
pub use linux::{disable, enable, provider, register};
#[cfg(all(target_os = "macos", not(feature = "tui")))]
pub use macos::{disable, enable, provider, register};
#[cfg(all(target_env = "ohos", not(feature = "tui")))]
pub use ohos::{disable, enable, provider, register};
#[cfg(feature = "tui")]
pub use tui::{disable, enable, provider, register};
#[cfg(all(target_arch = "wasm32", not(feature = "tui")))]
pub use web::{disable, enable, provider, register};
#[cfg(all(target_os = "windows", not(feature = "tui")))]
pub use windows::{disable, enable, provider, register};

#[cfg(not(any(
    target_os = "android",
    target_os = "ios",
    target_os = "macos",
    target_os = "windows",
    target_os = "linux",
    target_env = "ohos",
    target_arch = "wasm32",
    feature = "tui",
)))]
pub use unsupported::{disable, enable, provider, register};
