// SPDX-License-Identifier: MIT
//! One artifact directory per project command.
//!
//! Every command starts by clearing the directory and exporting
//! `FLOOM_ARTIFACT_DIR` to the child process, so failure logs, snapshot
//! failures and verify reports land in one place the agent can find without
//! guessing. The existing accuracy and snapshot recorders honour the same
//! variable; this module only owns clearing, logging and the CLI's own failure
//! record.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use crate::run_app::package_name;

pub const ARTIFACT_ENV: &str = "FLOOM_ARTIFACT_DIR";

pub struct Artifacts {
    dir: Option<PathBuf>,
}

impl Artifacts {
    /// Resolve and clear the directory before a command starts.
    ///
    /// `override_dir` wins over the default `<app>/target/floom-artifacts/<name>`;
    /// `disabled` skips both (and leaves any existing directory untouched).
    pub fn prepare(
        app_root: &Path,
        name: &str,
        override_dir: Option<&str>,
        disabled: bool,
    ) -> Result<Self, String> {
        if disabled {
            return Ok(Self { dir: None });
        }
        let dir = match override_dir {
            Some(path) => {
                let path = PathBuf::from(path);
                if path.is_absolute() {
                    path
                } else {
                    std::env::current_dir()
                        .map_err(|e| format!("cannot resolve artifact dir: {e}"))?
                        .join(path)
                }
            }
            None => app_root
                .join("target")
                .join("floom-artifacts")
                .join(safe_name(name)),
        };
        match fs::remove_dir_all(&dir) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("cannot clear artifact dir {}: {e}", dir.display())),
        }
        fs::create_dir_all(&dir)
            .map_err(|e| format!("cannot create artifact dir {}: {e}", dir.display()))?;
        let dir = dir
            .canonicalize()
            .map_err(|e| format!("cannot resolve artifact dir {}: {e}", dir.display()))?;
        Ok(Self { dir: Some(dir) })
    }

    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// Export `FLOOM_ARTIFACT_DIR` to a child command when artifacts are on.
    pub fn apply(&self, cmd: &mut Command) {
        match &self.dir {
            Some(dir) => {
                cmd.env(ARTIFACT_ENV, dir);
            }
            None => {
                cmd.env_remove(ARTIFACT_ENV);
            }
        }
    }

    /// Run a command, teeing its output to this terminal and, if artifacts are
    /// on, to logs kept only when the command fails.
    pub fn run_logged(&self, cmd: &mut Command) -> io::Result<ExitStatus> {
        self.apply(cmd);
        if self.dir.is_none() {
            return cmd.status();
        }
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn()?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let out_thread = std::thread::spawn(move || tee(stdout, io::stdout()));
        let err_thread = std::thread::spawn(move || tee(stderr, io::stderr()));
        let status = child.wait();
        let out = out_thread.join().unwrap_or_default();
        let err = err_thread.join().unwrap_or_default();
        let status = status?;
        if !status.success()
            && let Some(dir) = &self.dir
        {
            let _ = record_command_failure(dir, cmd, status, &out, &err);
        }
        Ok(status)
    }

    /// Leave a named text failure for phases that fail before a command log
    /// exists (for example `verify --host` failing to launch the app).
    pub fn record_error(&self, name: &str, error: &str) {
        if let Some(dir) = &self.dir {
            let _ = fs::write(dir.join(name), format!("{error}\n"));
        }
    }
}

fn tee<R: Read>(mut source: Option<R>, mut sink: impl Write) -> Vec<u8> {
    let mut kept = Vec::new();
    let mut buf = [0u8; 8192];
    let Some(source) = source.as_mut() else {
        return kept;
    };
    loop {
        match source.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                kept.extend_from_slice(&buf[..n]);
                let _ = sink.write_all(&buf[..n]);
                let _ = sink.flush();
            }
        }
    }
    kept
}

fn record_command_failure(
    dir: &Path,
    cmd: &Command,
    status: ExitStatus,
    stdout: &[u8],
    stderr: &[u8],
) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut description = format!(
        "command: {} {:?}\nstatus: {status}\n",
        cmd.get_program().to_string_lossy(),
        cmd.get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
    );
    if let Some(cwd) = cmd.get_current_dir() {
        description.push_str(&format!("cwd: {}\n", cwd.display()));
    }
    fs::write(dir.join("command.txt"), description)?;
    File::create(dir.join("stdout.log"))?.write_all(stdout)?;
    File::create(dir.join("stderr.log"))?.write_all(stderr)?;
    Ok(())
}

/// Make a project name safe as one path component.
fn safe_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "app".to_string()
    } else {
        cleaned
    }
}

/// The package name when the root has a manifest, else the folder name.
pub fn project_name(app_root: &Path) -> String {
    package_name(&app_root.join("Cargo.toml"))
        .or_else(|| {
            app_root
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .filter(|n| !n.is_empty())
        })
        .unwrap_or_else(|| "app".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("floom-artifacts-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn default_clears_the_apps_artifact_directory() {
        let root = scratch("default");
        let dir = root.join("target/floom-artifacts/demo");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("stale.txt"), "old").unwrap();
        let artifacts = Artifacts::prepare(&root, "demo", None, false).unwrap();
        assert_eq!(artifacts.dir().unwrap(), dir.canonicalize().unwrap());
        assert!(!dir.join("stale.txt").exists(), "start clears old evidence");
        assert!(dir.is_dir(), "the fresh directory exists even when empty");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn override_replaces_the_default_location() {
        let root = scratch("override");
        let default = root.join("target/floom-artifacts/demo");
        fs::create_dir_all(&default).unwrap();
        fs::write(default.join("keep.txt"), "old").unwrap();
        let custom = root.join("custom-evidence");
        let artifacts =
            Artifacts::prepare(&root, "demo", Some(custom.to_str().unwrap()), false).unwrap();
        assert_eq!(artifacts.dir().unwrap(), custom.canonicalize().unwrap());
        assert!(custom.is_dir());
        assert!(
            default.join("keep.txt").exists(),
            "the default dir is untouched"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn disabled_leaves_everything_alone_and_sets_no_environment() {
        let root = scratch("disabled");
        let default = root.join("target/floom-artifacts/demo");
        fs::create_dir_all(&default).unwrap();
        fs::write(default.join("keep.txt"), "old").unwrap();
        let artifacts = Artifacts::prepare(&root, "demo", None, true).unwrap();
        assert!(artifacts.dir().is_none());
        assert!(default.join("keep.txt").exists(), "disabled clears nothing");
        let _ = fs::remove_dir_all(&root);
    }
}
