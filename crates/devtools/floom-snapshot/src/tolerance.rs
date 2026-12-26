// SPDX-License-Identifier: MIT
//! Pixel tolerance and per-platform pixel goldens.
//!
//! [`crate::assert_pixels`] compares byte for byte. Where a host's own font
//! rasterisation substitutes for the bundled deterministic font, [`Tolerance`]
//! allows a bounded channel drift and share of drifted pixels, and a
//! `snapshots/<name>.<platform>.png` baseline overrides the shared
//! `snapshots/<name>.png` for that platform alone.

use std::fmt;
use std::path::{Path, PathBuf};

use floom_renderer::PixelSnapshot;

use crate::png::{decode_png, encode_png};

/// Pixel comparison tolerance: `channel` is the largest absolute difference a
/// single colour channel may move; `permille` is the share of pixels (in
/// thousandths) allowed to differ by more than `channel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tolerance {
    pub channel: u8,
    pub permille: u16,
}

impl Tolerance {
    /// Every byte of every channel must match.
    pub const EXACT: Self = Self {
        channel: 0,
        permille: 0,
    };
}

/// Why a picture is outside a tolerance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PixelDiff {
    /// The picture and the golden are not the same size.
    Size {
        actual: (u32, u32),
        golden: (u32, u32),
    },
    /// A buffer's length does not match its declared dimensions.
    Length {
        actual: usize,
        golden: usize,
        expected: usize,
    },
    /// More pixels than the tolerance allows differ by more than its channel.
    Drift {
        pixels: usize,
        total: usize,
        worst: u8,
    },
}

impl fmt::Display for PixelDiff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size { actual, golden } => write!(
                f,
                "the picture is {}x{} but the golden is {}x{}",
                actual.0, actual.1, golden.0, golden.1
            ),
            Self::Length {
                actual,
                golden,
                expected,
            } => write!(
                f,
                "a picture buffer is {actual} bytes and the golden {golden}, expected {expected}"
            ),
            Self::Drift {
                pixels,
                total,
                worst,
            } => write!(
                f,
                "{pixels} of {total} pixels differ by more than the channel tolerance (worst by {worst})"
            ),
        }
    }
}

/// The golden a platform compares against: `snapshots/<name>.<platform>.png`
/// when that file exists, else the shared `snapshots/<name>.png`.
pub fn pixels_golden_path_for(manifest_dir: &str, name: &str, platform: &str) -> PathBuf {
    let snapshots = Path::new(manifest_dir).join("snapshots");
    let for_platform = snapshots.join(format!("{name}.{platform}.png"));
    if for_platform.exists() {
        for_platform
    } else {
        snapshots.join(format!("{name}.png"))
    }
}

/// [`pixels_golden_path_for`] for [`std::env::consts::OS`].
pub fn pixels_golden_path(manifest_dir: &str, name: &str) -> PathBuf {
    pixels_golden_path_for(manifest_dir, name, std::env::consts::OS)
}

/// Compare two pictures under `tolerance`. Byte-identical buffers pass
/// whatever the tolerance; mismatched dimensions never do.
pub fn compare_pixels(
    actual: &PixelSnapshot,
    golden: &PixelSnapshot,
    tolerance: Tolerance,
) -> Result<(), PixelDiff> {
    if (actual.width, actual.height) != (golden.width, golden.height) {
        return Err(PixelDiff::Size {
            actual: (actual.width, actual.height),
            golden: (golden.width, golden.height),
        });
    }
    if actual.rgba == golden.rgba {
        return Ok(());
    }
    let total = actual.width as usize * actual.height as usize;
    let expected = total * 4;
    if actual.rgba.len() != expected || golden.rgba.len() != expected {
        return Err(PixelDiff::Length {
            actual: actual.rgba.len(),
            golden: golden.rgba.len(),
            expected,
        });
    }
    let mut pixels = 0usize;
    let mut worst = 0u8;
    let (actual_pixels, _) = actual.rgba.as_chunks::<4>();
    let (golden_pixels, _) = golden.rgba.as_chunks::<4>();
    for (a, g) in actual_pixels.iter().zip(golden_pixels) {
        let delta = a
            .iter()
            .zip(g)
            .map(|(&x, &y)| x.abs_diff(y))
            .max()
            .unwrap_or(0);
        if delta > tolerance.channel {
            pixels += 1;
            worst = worst.max(delta);
        }
    }
    if pixels * 1000 <= usize::from(tolerance.permille) * total {
        Ok(())
    } else {
        Err(PixelDiff::Drift {
            pixels,
            total,
            worst,
        })
    }
}

/// Compare a picture against a PNG golden within `tolerance`, and leave the
/// picture behind when it is outside.
///
/// The golden used is [`pixels_golden_path`], and `UPDATE_SNAPSHOTS=1` writes
/// to that same path: a platform baseline that exists is updated in place,
/// otherwise the shared golden is. An ordinary run never writes a golden; a
/// picture that fails is written to `FLOOM_ARTIFACT_DIR/<name>-actual.png`
/// when that is set, else beside the golden as `<name>-actual.png`.
///
/// With a non-exact tolerance the golden PNG is decoded with [`decode_png`],
/// which reads the stored-block RGBA8 form this crate writes.
pub fn assert_pixels_within(
    snapshot: &PixelSnapshot,
    manifest_dir: &str,
    name: &str,
    tolerance: Tolerance,
) {
    let golden = pixels_golden_path(manifest_dir, name);
    let png = encode_png(&snapshot.rgba, snapshot.width, snapshot.height)
        .expect("a rendered picture encodes as PNG");
    if std::env::var("UPDATE_SNAPSHOTS")
        .map(|value| value == "1")
        .unwrap_or(false)
    {
        if let Some(parent) = golden.parent() {
            std::fs::create_dir_all(parent).expect("create snapshots dir");
        }
        std::fs::write(&golden, &png).expect("write pixel golden");
        return;
    }
    let Ok(expected) = std::fs::read(&golden) else {
        panic!(
            "pixel golden `{name}` missing at {}; run with UPDATE_SNAPSHOTS=1 to create it",
            golden.display()
        );
    };
    let difference = if expected == png {
        None
    } else if tolerance == Tolerance::EXACT {
        Some("the picture differs from the golden byte for byte".to_string())
    } else {
        match decode_png(&expected) {
            Ok((rgba, width, height)) => {
                let golden_pixels = PixelSnapshot::of_buffer(&rgba, width, height);
                compare_pixels(snapshot, &golden_pixels, tolerance)
                    .err()
                    .map(|diff| {
                        format!(
                            "{diff} (allowed: channel {} / permille {})",
                            tolerance.channel, tolerance.permille
                        )
                    })
            }
            Err(error) => Some(format!(
                "the golden could not be decoded for a tolerance comparison: {error}"
            )),
        }
    };
    let Some(detail) = difference else {
        return;
    };
    let actual = match std::env::var_os("FLOOM_ARTIFACT_DIR").filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir).join(format!("{name}-actual.png")),
        None => golden.with_file_name(format!("{name}-actual.png")),
    };
    if let Some(parent) = actual.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let written = std::fs::write(&actual, &png);
    let where_it_is = match written {
        Ok(()) => format!("the picture that failed is at {}", actual.display()),
        Err(error) => format!("the picture that failed could not be written: {error}"),
    };
    panic!(
        "pixel golden `{name}` changed ({}x{}, hash {}): {detail}; the golden is at {}, {where_it_is}",
        snapshot.width,
        snapshot.height,
        snapshot.hash,
        golden.display()
    );
}
