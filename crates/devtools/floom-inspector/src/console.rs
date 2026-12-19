// SPDX-License-Identifier: MIT
//! The captured console log snapshot.

use serde::{Deserialize, Serialize};

use crate::{JsonSnapshot, ProtocolVersion, SourceLocation};

/// One entry from the host's console capture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsoleEntry {
    /// `"log"`, `"info"`, `"warn"` or `"error"`.
    pub level: String,
    pub message: String,
    pub source: Option<SourceLocation>,
    /// Monotonic host timestamp in nanoseconds. The protocol does not interpret it.
    pub time_ns: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsoleSnapshot {
    pub version: ProtocolVersion,
    pub entries: Vec<ConsoleEntry>,
}

impl JsonSnapshot for ConsoleSnapshot {}
