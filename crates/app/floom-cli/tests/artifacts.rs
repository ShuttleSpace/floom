// SPDX-License-Identifier: MIT
//! End-to-end checks for the one artifact directory every project command uses.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(tag: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("floom-cli-artifacts-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    dir
}

fn app(tag: &str, main_rs: &str, lib_rs: &str) -> PathBuf {
    let root = scratch(tag);
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
    )
    .unwrap();
    fs::write(root.join("src/main.rs"), main_rs).unwrap();
    if !lib_rs.is_empty() {
        fs::write(root.join("src/lib.rs"), lib_rs).unwrap();
    }
    root
}

fn floom(args: &[&str], app: &Path) -> Output {
    let target = app.join("inner-target");
    Command::new(env!("CARGO_BIN_EXE_floom"))
        .args(args)
        .arg(app)
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", target)
        .env_remove("FLOOM_ARTIFACT_DIR")
        .output()
        .expect("run floom")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const ENV_MAIN: &str = r#"fn main() {
    let value = std::env::var("FLOOM_ARTIFACT_DIR").unwrap_or_default();
    std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("env.txt"), value).unwrap();
}
"#;

const ENV_TEST: &str = r#"#[test]
fn records_the_artifact_environment() {
    let value = std::env::var("FLOOM_ARTIFACT_DIR").unwrap_or_default();
    std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("env.txt"), value).unwrap();
}
"#;

#[test]
fn test_clears_by_default_honours_override_and_supports_disabling() {
    let root = app("test", ENV_MAIN, ENV_TEST);
    let default_dir = root.join("target/floom-artifacts/demo");
    fs::create_dir_all(&default_dir).unwrap();
    fs::write(default_dir.join("stale.txt"), "old").unwrap();

    let first = floom(&["test"], &root);
    assert!(
        first.status.success(),
        "{}\n{}",
        stdout(&first),
        stderr(&first)
    );
    let seen = fs::read_to_string(root.join("env.txt")).unwrap();
    assert_eq!(PathBuf::from(seen), fs::canonicalize(&default_dir).unwrap());
    assert!(
        !default_dir.join("stale.txt").exists(),
        "the default directory was cleared"
    );
    assert_eq!(
        fs::read_dir(&default_dir).unwrap().count(),
        0,
        "a passing command leaves an empty directory"
    );

    let custom = root.join("custom-evidence");
    fs::create_dir_all(&custom).unwrap();
    fs::write(custom.join("stale.txt"), "old").unwrap();
    fs::write(default_dir.join("keep.txt"), "untouched").unwrap();
    let second = floom(&["test", "--artifact-dir", custom.to_str().unwrap()], &root);
    assert!(
        second.status.success(),
        "{}\n{}",
        stdout(&second),
        stderr(&second)
    );
    let seen = fs::read_to_string(root.join("env.txt")).unwrap();
    assert_eq!(PathBuf::from(seen), fs::canonicalize(&custom).unwrap());
    assert!(
        !custom.join("stale.txt").exists(),
        "the override directory was cleared"
    );
    assert!(
        default_dir.join("keep.txt").exists(),
        "the default directory was not touched"
    );

    let disabled = Command::new(env!("CARGO_BIN_EXE_floom"))
        .args(["test", "--no-artifacts"])
        .arg(&root)
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", root.join("inner-target"))
        .env("FLOOM_ARTIFACT_DIR", root.join("inherited"))
        .output()
        .expect("run floom");
    assert!(
        disabled.status.success(),
        "{}\n{}",
        stdout(&disabled),
        stderr(&disabled)
    );
    assert_eq!(fs::read_to_string(root.join("env.txt")).unwrap(), "");
    assert!(
        default_dir.join("keep.txt").exists(),
        "disabled clears nothing"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_failed_command_leaves_logs_in_the_artifact_directory() {
    let root = app(
        "failure",
        ENV_MAIN,
        "#[test]\nfn intentional_failure() { panic!(\"artifact failure marker\"); }\n",
    );
    let output = floom(&["test"], &root);
    assert!(
        !output.status.success(),
        "the failing test fails the command"
    );
    let dir = root.join("target/floom-artifacts/demo");
    let command = fs::read_to_string(dir.join("command.txt")).expect("command record");
    assert!(command.contains("cargo"), "{command}");
    assert!(command.contains("test"), "{command}");
    let logs = format!(
        "{}{}",
        fs::read_to_string(dir.join("stdout.log")).expect("stdout log"),
        fs::read_to_string(dir.join("stderr.log")).expect("stderr log")
    );
    assert!(logs.contains("artifact failure marker"), "{logs}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn run_uses_the_same_directory_and_no_artifacts_disables_it() {
    let root = app("run", ENV_MAIN, "");
    let default_dir = root.join("target/floom-artifacts/demo");
    fs::create_dir_all(&default_dir).unwrap();
    fs::write(default_dir.join("stale.txt"), "old").unwrap();

    let output = floom(&["run"], &root);
    assert!(
        output.status.success(),
        "{}\n{}",
        stdout(&output),
        stderr(&output)
    );
    let seen = fs::read_to_string(root.join("env.txt")).unwrap();
    assert_eq!(PathBuf::from(seen), fs::canonicalize(&default_dir).unwrap());
    assert!(
        !default_dir.join("stale.txt").exists(),
        "run clears the default directory"
    );

    fs::write(default_dir.join("keep.txt"), "untouched").unwrap();
    let disabled = Command::new(env!("CARGO_BIN_EXE_floom"))
        .args(["run", "--no-artifacts"])
        .arg(&root)
        .env("CARGO_NET_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", root.join("inner-target"))
        .env("FLOOM_ARTIFACT_DIR", root.join("inherited"))
        .output()
        .expect("run floom");
    assert!(
        disabled.status.success(),
        "{}\n{}",
        stdout(&disabled),
        stderr(&disabled)
    );
    assert_eq!(fs::read_to_string(root.join("env.txt")).unwrap(), "");
    assert!(
        default_dir.join("keep.txt").exists(),
        "disabled leaves the directory alone"
    );
    let _ = fs::remove_dir_all(&root);
}
