// SPDX-License-Identifier: MIT
//! The embedded standalone devtools frontend.
//!
//! The page is deliberately dependency-free: one static HTML document with
//! vanilla JavaScript that consumes the inspector JSON from the transport.
//! It can run beside the app (docked), take the full browser window (undocked)
//! or be opened as its own window; the optional in-app panel is unchanged.

pub const WEB_APP_HTML: &str = include_str!("web/app.html");
