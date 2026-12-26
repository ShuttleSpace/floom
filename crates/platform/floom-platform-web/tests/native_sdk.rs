// SPDX-License-Identifier: MIT
//! WebAssembly target probe: skips with a reason when wasm32-unknown-unknown is not installed.

use std::path::Path;
use std::process::Command;

use floom_platform::skip::{skip_missing, tool_on_path};

fn wasm_target_installed() -> bool {
    if !tool_on_path("rustc") {
        return false;
    }
    let Ok(sysroot) = Command::new("rustc").arg("--print").arg("sysroot").output() else {
        return false;
    };
    if !sysroot.status.success() {
        return false;
    }
    let root = String::from_utf8_lossy(&sysroot.stdout).trim().to_string();
    Path::new(&root)
        .join("lib/rustlib/wasm32-unknown-unknown/lib")
        .is_dir()
}

#[test]
fn web_native_test_needs_the_wasm32_target() {
    if skip_missing(&[
        ("rustc on PATH", tool_on_path("rustc")),
        (
            "the wasm32-unknown-unknown Rust target (rustup target add wasm32-unknown-unknown)",
            wasm_target_installed(),
        ),
    ]) {
        return;
    }
    let output = Command::new("rustc")
        .args([
            "--print",
            "target-libdir",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .output()
        .expect("rustc ran");
    assert!(
        output.status.success(),
        "rustc does not know wasm32-unknown-unknown"
    );
    let libdir = String::from_utf8_lossy(&output.stdout).trim().to_string();
    assert!(
        Path::new(&libdir).is_dir(),
        "wasm32 target library directory is missing: {libdir}"
    );
}
