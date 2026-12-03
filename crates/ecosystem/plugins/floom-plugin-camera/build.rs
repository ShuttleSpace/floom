//! Build script for the `camera` plugin.
//!
//! Compiles the native half and links it into this crate. The native code is
//! compiled *into* the crate, not shipped beside it: there is no runtime plugin
//! discovery and therefore no serialization boundary — a call from the app is a
//! machine call, resolved when this crate is linked.
//!
//! Each platform directory under `native/` holds its own native half; only the
//! one matching the active target is compiled. `android/` (at the crate root)
//! is built by Gradle into an AAR and reached through JNI, `web/` is pure Rust,
//! and `tui/` is unsupported — those three need no C compilation here.

use std::path::{Path, PathBuf};

/// Compile `file` from `dir` with the given compiler flags, and link the listed
/// Apple frameworks (ignored on non-Apple targets).
/// `pkgs` are pkg-config names whose include directories the compiler needs:
/// GStreamer's headers live in `/usr/include/gstreamer-1.0`, off the default
/// search path, so `#include <gst/gst.h>` fails without them.
fn compile_native(
    manifest: &Path,
    dir: &str,
    file: &str,
    flags: &[&str],
    frameworks: &[&str],
    pkgs: &[&str],
) {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR is set by cargo"));

    // The provider ABI header comes from the crate that owns it, so the two
    // cannot drift. It is copied next to the build output and added to the
    // include path.
    let provider_header = manifest
        .join("..")
        .join("..")
        .join("..")
        .join("native")
        .join("floom-native-ffi")
        .join("include")
        .join("floom_native_provider.h");
    println!("cargo:rerun-if-changed={}", provider_header.display());
    let copied = out_dir.join("floom_native_provider.h");
    std::fs::copy(&provider_header, &copied)
        .unwrap_or_else(|e| panic!("copying {}: {e}", provider_header.display()));

    let source = manifest.join(dir).join(file);
    println!("cargo:rerun-if-changed={}", source.display());

    let mut build = cc::Build::new();
    build
        .file(&source)
        .include(manifest.join("native").join("common"))
        .include(&out_dir);
    for pkg in pkgs {
        for dir in pkg_config_includes(pkg) {
            build.include(dir);
        }
    }
    for flag in flags {
        build.flag_if_supported(flag);
    }
    build.warnings(true).compile("floom_camera");

    // Apple frameworks are reached by name; other platforms link their own SDKs
    // through the compiler/linker invoked by `cc`.
    for framework in frameworks {
        println!("cargo:rustc-link-lib=framework={framework}");
    }

    println!("cargo:rustc-cfg=floom_plugin_native");
}

fn main() {
    println!("cargo:rerun-if-changed=native");
    println!("cargo:rustc-check-cfg=cfg(floom_plugin_native)");
    // OpenHarmony is `target_os = "linux"` with `target_env = "ohos"` at the
    // Rust level, but the plugin layer names the platform by the value the
    // OpenHarmony NDK reports, so the compiler must be told about it.
    println!("cargo:rustc-check-cfg=cfg(target_os, values(\"ohos\"))");

    let manifest = PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by cargo"),
    );
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    // OHOS reports `target_os = "linux"`: `aarch64-unknown-linux-ohos` differs
    // from `aarch64-unknown-linux-gnu` in its *env*. Matching on the os alone
    // made the `"ohos"` arm below unreachable — a phone build took the Linux
    // arm, asked `pkg-config` for GStreamer, and the OHOS native half was
    // compiled by nothing in this repository.
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let host_os = std::env::var("HOST").unwrap_or_default();
    // A check-only cross build (`cargo check --target …`, what CI runs) has no
    // device SDK: the OHOS camera headers live in DevEco's proprietary NDK, not
    // in the open one the SDK action installs, and the Android half is Java.
    // The native code is compiled by the device build, not by this check — the
    // same rule the Windows arm has always followed.
    let cross_check = std::env::var_os("FLOOM_CROSS_CHECK").is_some();
    // Check-only cross builds have no Windows SDK; native code is compiled by
    // the real Windows build, not by this host's `cargo check --target`.
    let windows_cross_check = target_os == "windows" && !host_os.contains("windows");

    match target_os.as_str() {
        "macos" => compile_native(
            &manifest,
            "native/macos",
            "floom_camera.m",
            &["-fobjc-arc"],
            &["AppKit", "Foundation", "AVFoundation"],
            &[],
        ),
        "ios" => compile_native(
            &manifest,
            "native/ios",
            "floom_camera.m",
            &["-fobjc-arc"],
            &["UIKit", "Foundation", "AVFoundation"],
            &[],
        ),
        "windows" if !windows_cross_check => compile_native(
            &manifest,
            "native/windows",
            "floom_camera.cpp",
            &["/std:c++17"],
            &[],
            &[],
        ),
        "linux" if target_env != "ohos" => compile_native(
            &manifest,
            "native/linux",
            "floom_camera.c",
            &[],
            &[],
            &["gstreamer-1.0", "gstreamer-video-1.0"],
        ),
        _ if target_env == "ohos" && !cross_check => compile_native(
            &manifest,
            "native/ohos",
            "floom_camera.cpp",
            &["-std=c++17"],
            &[],
            &[],
        ),
        _ if target_env == "ohos" => {
            println!(
                "cargo:warning=floom-plugin-camera: OHOS native half not compiled in a \
                 check-only cross build (no DevEco NDK headers here); the device build \
                 compiles it"
            );
        }
        // `android` builds its Java half via Gradle; `web` is pure Rust; `tui`
        // is unsupported. None of them compile a C native half here.
        _ => {
            println!(
                "cargo:warning=floom-plugin-camera: no C native half for target_os={target_os}; \
                 the plugin compiles but enable() reports it"
            );
        }
    }
}

/// The include directories `pkg-config --cflags <pkg>` reports.
///
/// Defined on every host because `match` arms are type-checked everywhere even
/// when only one of them runs; it is only ever *called* for the Linux target. A
/// missing package panics with the apt line that fixes it, which is the most
/// useful thing a build script can say here.
fn pkg_config_includes(pkg: &str) -> Vec<String> {
    let output = std::process::Command::new("pkg-config")
        .args(["--cflags", pkg])
        .output()
        .unwrap_or_else(|e| {
            panic!("floom-plugin-camera: `pkg-config --cflags {pkg}` did not run ({e}); install pkg-config to build the Linux half")
        });
    if !output.status.success() {
        panic!(
            "floom-plugin-camera: {pkg} is not installed -- apt install libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev (the Linux half captures through GStreamer)"
        );
    }
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .filter_map(|flag| flag.strip_prefix("-I").map(str::to_string))
        .collect()
}
