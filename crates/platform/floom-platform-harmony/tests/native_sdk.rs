// SPDX-License-Identifier: MIT
//! OpenHarmony SDK and device probe: skips with a reason when the host cannot run it.

use std::process::Command;

use floom_platform::skip::{skip_missing, tool_on_path};

fn attached_device() -> bool {
    tool_on_path("hdc")
        && Command::new("hdc")
            .args(["list", "targets"])
            .output()
            .map(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .any(|line| !line.trim().is_empty() && !line.contains("Empty"))
            })
            .unwrap_or(false)
}

#[test]
fn harmony_native_test_needs_hdc_and_a_device() {
    if skip_missing(&[
        (
            "hdc on PATH (OpenHarmony SDK toolchains)",
            tool_on_path("hdc"),
        ),
        (
            "a connected HarmonyOS device or emulator",
            attached_device(),
        ),
    ]) {
        return;
    }
    let output = Command::new("hdc")
        .args(["list", "targets"])
        .output()
        .expect("hdc ran");
    assert!(output.status.success(), "hdc list targets failed");
    assert!(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .any(|line| !line.trim().is_empty() && !line.contains("Empty"))
    );
}
