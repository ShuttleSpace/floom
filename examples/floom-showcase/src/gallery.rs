// SPDX-License-Identifier: MIT
//! The component gallery, ported from the standalone `floom-demo` example.
//!
//! Every component the `floom-ui` satellite provides, in all three of its
//! design systems, shown side by side. It used to be its own crate with its own
//! window and its own rail; it is a route in here now, because two examples
//! that both answer "what does the kit look like" is one example too many.
//!
//! - [`ds`] holds the per-design-system component types, generated from the
//!   satellite by `tools/gen.py`.
//! - [`props_sources`] holds the library's own props sources, which the gallery
//!   parses at run time so a props table cannot drift from the struct it
//!   describes; [`props_src`] is the parser that turns them into tables.
//! - [`probe`] is the read-out the interactive samples write to, so a test can
//!   prove that a press reached the component.

pub mod api;
pub mod ds;
pub mod macros;
pub mod pages;
pub mod probe;
pub mod props_sources;
pub mod props_src;
pub mod registry;
pub mod shell;
#[cfg(test)]
mod tests;
pub mod widgets;

/// The type-erased widget the engine mounts.
///
/// Re-exported so a macro in this module can name it without depending on
/// which of the `floom` crates the caller has in scope.
pub use floom::floom_core::WidgetAny;
