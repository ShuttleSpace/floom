//! Linux URL opening via `xdg-open`.
//!
//! Resolves the scheme through desktop default apps; a missing binary (minimal
//! container) is reported as such. Exit 0 means handed off, not that a handler
//! appeared — matching this crate's contract.

use std::process::Command;

pub fn open_url(url: &str) -> Result<(), String> {
    let status = Command::new("xdg-open").arg(url).status().map_err(|e| {
        format!(
            "open_url: `xdg-open` could not be run ({e}) — it is part of \
                 xdg-utils, which a minimal system may not have installed"
        )
    })?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "open_url: `xdg-open` exited with {status} — no handler for this URL's scheme, \
             or the desktop environment refused"
        ))
    }
}
