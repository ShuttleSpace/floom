// SPDX-License-Identifier: MIT
//! iOS toolchain and simulator probe: skips with a reason when the host cannot run it.

use std::process::Command;

use floom_platform::skip::{skip_missing, tool_on_path};

fn booted_simulator() -> bool {
    tool_on_path("xcrun")
        && Command::new("xcrun")
            .args(["simctl", "list", "devices", "booted"])
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).contains("(Booted)"))
            .unwrap_or(false)
}

#[test]
fn ios_native_test_needs_xcode_and_a_booted_simulator() {
    if skip_missing(&[
        (
            "Xcode command line tools (xcrun on PATH)",
            tool_on_path("xcrun"),
        ),
        ("a booted iOS simulator", booted_simulator()),
    ]) {
        return;
    }
    let output = Command::new("xcrun")
        .args(["simctl", "list", "devices", "booted"])
        .output()
        .expect("xcrun ran");
    assert!(output.status.success(), "xcrun simctl list failed");
    assert!(String::from_utf8_lossy(&output.stdout).contains("(Booted)"));
}
