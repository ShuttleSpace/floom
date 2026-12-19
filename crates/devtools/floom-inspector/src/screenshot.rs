// SPDX-License-Identifier: MIT
//! The framebuffer screenshot snapshot.

use serde::{Deserialize, Serialize};

use crate::{JsonSnapshot, ProtocolError, ProtocolVersion};

/// A row-major RGBA8 capture of the host's latest frame.
///
/// The bytes are deliberately uncompressed: the protocol crate has no image
/// codec, and a frontend can draw them directly into a canvas or ask the
/// browser for a PNG. A transport that wants to ship a smaller payload can
/// encode it without changing this protocol type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenshotSnapshot {
    pub version: ProtocolVersion,
    pub width: u32,
    pub height: u32,
    /// `width * height * 4` bytes, top-to-bottom, RGBA.
    pub rgba: Vec<u8>,
}

impl JsonSnapshot for ScreenshotSnapshot {}

impl ScreenshotSnapshot {
    pub fn from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Self {
            version: ProtocolVersion::current(),
            width,
            height,
            rgba,
        }
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        let current = ProtocolVersion::current();
        current
            .accepts_err(self.version)
            .map_err(|_| ProtocolError::UnsupportedVersion {
                reader: current,
                snapshot: self.version,
            })?;
        if self.width == 0 || self.height == 0 {
            return Err(ProtocolError::InvalidScreenshot {
                reason: "width and height must be non-zero".into(),
            });
        }
        let expected = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or_else(|| ProtocolError::InvalidScreenshot {
                reason: "dimensions overflow the buffer length".into(),
            })?;
        if self.rgba.len() != expected {
            return Err(ProtocolError::InvalidScreenshot {
                reason: format!(
                    "expected {expected} RGBA bytes for {}x{}, got {}",
                    self.width,
                    self.height,
                    self.rgba.len()
                ),
            });
        }
        Ok(())
    }
}
