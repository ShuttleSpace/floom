// SPDX-License-Identifier: MIT
//! The gallery's own tests, moved with it out of `examples/floom-demo`.
//!
//! They are unit tests of the binary rather than integration tests of a crate,
//! because the gallery is a module of the showcase now: `cargo test -p
//! floom-showcase` is the single command that checks both.

mod categories;
mod compare;
mod generated;
mod interaction;
mod pages;
mod props;
mod registry;
mod shell;
