// SPDX-License-Identifier: MIT
//! Unified skip reporting for platform tests that need an SDK, device or emulator.
//!
//! A test whose prerequisites are absent prints one `SKIP: ...` line naming what
//! is needed and missing, then returns success. `scripts/gate.sh` treats a line
//! starting `SKIP: ` as a skip, never as a pass.

use std::env;
use std::path::Path;

/// Whether `tool` is an executable file in a directory of `PATH`.
pub fn tool_on_path(tool: &str) -> bool {
    let Some(paths) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&paths).any(|dir| {
        executable(&dir.join(tool))
            || (cfg!(windows) && executable(&dir.join(format!("{tool}.exe"))))
    })
}

fn executable(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Whether the environment variable `name` is set and non-empty.
pub fn env_set(name: &str) -> bool {
    env::var_os(name).is_some_and(|value| !value.is_empty())
}

/// Prints `SKIP: needs ...; missing ...` and returns `true` when any
/// requirement in `needs` is not met.
pub fn skip_missing(needs: &[(&str, bool)]) -> bool {
    let missing: Vec<&str> = needs
        .iter()
        .filter(|(_, met)| !met)
        .map(|(what, _)| *what)
        .collect();
    if missing.is_empty() {
        return false;
    }
    let all: Vec<&str> = needs.iter().map(|(what, _)| *what).collect();
    eprintln!(
        "SKIP: needs {}; missing {}",
        all.join(", "),
        missing.join(", ")
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unmet_requirement_skips_and_a_met_one_does_not() {
        assert!(!skip_missing(&[("a", true)]));
        assert!(skip_missing(&[("a", true), ("b", false)]));
    }

    #[test]
    fn the_empty_tool_name_is_not_on_path() {
        assert!(!tool_on_path(""));
    }
}
