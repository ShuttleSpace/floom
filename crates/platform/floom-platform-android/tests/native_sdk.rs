// SPDX-License-Identifier: MIT
//! Android SDK and device probe: skips with a reason when the host cannot run it.

use std::process::Command;

use floom_platform::skip::{env_set, skip_missing, tool_on_path};

fn device_ready() -> bool {
    tool_on_path("adb")
        && Command::new("adb")
            .arg("devices")
            .output()
            .map(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .skip(1)
                    .any(|line| line.split_whitespace().nth(1) == Some("device"))
            })
            .unwrap_or(false)
}

#[test]
fn android_native_test_needs_the_sdk_and_a_device() {
    let sdk = env_set("ANDROID_HOME") || env_set("ANDROID_NDK_HOME");
    if skip_missing(&[
        ("the Android SDK (ANDROID_HOME or ANDROID_NDK_HOME)", sdk),
        ("adb on PATH", tool_on_path("adb")),
        ("a connected Android device or emulator", device_ready()),
    ]) {
        return;
    }
    let output = Command::new("adb")
        .arg("get-state")
        .output()
        .expect("adb on PATH ran");
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "device");
}
