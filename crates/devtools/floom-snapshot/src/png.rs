// SPDX-License-Identifier: MIT
//! A dependency-free RGBA8 PNG encoder.
//!
//! A visual-regression dump has to be readable by any image viewer and by the
//! accuracy loop, without pulling an image codec into the snapshot crate: the
//! crate is deliberately std-only (see Cargo.toml), and its install size is a
//! release gate. PNG is a container we can write correctly in ~150 lines:
//!
//! * one `IHDR` chunk (8-bit RGBA, no interlace),
//! * `IDAT` holding a zlib stream whose DEFLATE blocks are **stored** (type
//!   `00`, i.e. uncompressed) — compression is not the goal, portability is,
//! * one `IEND` chunk,
//! * each chunk length-prefixed and CRC-32'd, each scanline prefixed with a
//!   filter-type-0 byte, and the zlib stream trailed by an Adler-32 of the raw
//!   scanline bytes.
//!
//! Stored blocks keep the encoder honest: there is no compressor to drift, and
//! every byte of the raw stream is verifiable against the source buffer. The
//! cost is file size; these are CI artifacts, not shipped assets.
//!
//! [`encode_png`] returns the bytes so callers can hash or ship them;
//! [`write_png`] is the convenience that writes them to a path.

use std::path::Path;

/// Why an encoding could not be produced.
#[derive(Debug)]
pub enum PngError {
    /// Width or height was zero.
    ZeroDimension,
    /// The dimensions are too large to address as a byte buffer.
    TooLarge,
    /// The buffer is not `width * height * 4` bytes.
    LengthMismatch { expected: usize, got: usize },
    /// The bytes are not a PNG in the stored-block RGBA8 form [`encode_png`] writes.
    Malformed(String),
    /// Writing to a path failed.
    Io(std::io::Error),
}

impl std::fmt::Display for PngError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PngError::ZeroDimension => write!(f, "PNG dimensions must be non-zero"),
            PngError::TooLarge => write!(f, "PNG dimensions overflow the byte buffer"),
            PngError::LengthMismatch { expected, got } => {
                write!(f, "expected {expected} RGBA bytes, got {got}")
            }
            PngError::Malformed(reason) => {
                write!(f, "not a stored-block RGBA8 PNG: {reason}")
            }
            PngError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for PngError {}

impl From<std::io::Error> for PngError {
    fn from(e: std::io::Error) -> Self {
        PngError::Io(e)
    }
}

/// Encode `rgba` (row-major, 4 bytes per pixel, top-to-bottom) as a PNG.
pub fn encode_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, PngError> {
    if width == 0 || height == 0 {
        return Err(PngError::ZeroDimension);
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or(PngError::TooLarge)?;
    if rgba.len() != expected {
        return Err(PngError::LengthMismatch {
            expected,
            got: rgba.len(),
        });
    }

    // Raw scanlines: each row is one filter byte (0 = None) + its RGBA bytes.
    let row_bytes = width as usize * 4;
    let mut raw = Vec::with_capacity((row_bytes + 1) * height as usize);
    for row in rgba.chunks_exact(row_bytes) {
        raw.push(0);
        raw.extend_from_slice(row);
    }

    let mut out = Vec::with_capacity(raw.len() + 64);
    out.extend_from_slice(&[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n']);

    // IHDR: width, height, bit depth 8, colour type 6 (RGBA), compression 0,
    // filter method 0, interlace 0.
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);

    chunk(&mut out, b"IDAT", &zlib_stored(&raw));
    chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

/// Decode a PNG in the exact form [`encode_png`] writes: 8-bit RGBA, filter
/// type 0 on every scanline, and a zlib stream of stored DEFLATE blocks. That
/// is what every golden this repository records is, and a tolerance
/// comparison needs the golden's pixels back; a PNG from another encoder (a
/// compressed stream, another colour type) is refused rather than guessed at.
///
/// Returns the row-major RGBA8 bytes, width and height.
pub fn decode_png(bytes: &[u8]) -> Result<(Vec<u8>, u32, u32), PngError> {
    const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
    let bad = |reason: &str| PngError::Malformed(reason.to_string());
    if bytes.len() < 8 || bytes[..8] != SIGNATURE {
        return Err(bad("not a PNG signature"));
    }

    let mut at = 8;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut header = false;
    let mut ended = false;
    let mut idat = Vec::new();
    while at + 12 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        let data_end = at + 8 + len;
        if data_end + 4 > bytes.len() {
            return Err(bad("truncated chunk"));
        }
        let kind = &bytes[at + 4..at + 8];
        let data = &bytes[at + 8..data_end];
        let stored = u32::from_be_bytes(bytes[data_end..data_end + 4].try_into().unwrap());
        let mut crc_input = Vec::with_capacity(4 + len);
        crc_input.extend_from_slice(kind);
        crc_input.extend_from_slice(data);
        if crc32(&crc_input) != stored {
            return Err(bad("chunk CRC mismatch"));
        }
        match kind {
            b"IHDR" => {
                if data.len() != 13 {
                    return Err(bad("IHDR is not 13 bytes"));
                }
                width = u32::from_be_bytes(data[0..4].try_into().unwrap());
                height = u32::from_be_bytes(data[4..8].try_into().unwrap());
                if width == 0 || height == 0 {
                    return Err(PngError::ZeroDimension);
                }
                if data[8..13] != [8, 6, 0, 0, 0] {
                    return Err(bad("only 8-bit RGBA non-interlaced images"));
                }
                header = true;
            }
            b"IDAT" => idat.extend_from_slice(data),
            b"IEND" => {
                ended = true;
                break;
            }
            _ => {}
        }
        at = data_end + 4;
    }
    if !header {
        return Err(bad("missing IHDR"));
    }
    if !ended {
        return Err(bad("missing IEND"));
    }

    // zlib header: CM=8 (DEFLATE), a valid FCHECK, and no preset dictionary.
    if idat.len() < 6 {
        return Err(bad("zlib stream too short"));
    }
    let (cmf, flg) = (idat[0], idat[1]);
    if cmf & 0x0f != 8 || (u16::from(cmf) * 256 + u16::from(flg)) % 31 != 0 || flg & 0x20 != 0 {
        return Err(bad("unsupported zlib header"));
    }
    let mut pos = 2;
    let mut raw = Vec::new();
    loop {
        if pos + 5 > idat.len() {
            return Err(bad("truncated DEFLATE block"));
        }
        let block = idat[pos];
        if block & 0b110 != 0 {
            return Err(bad("only stored DEFLATE blocks"));
        }
        let len = u16::from_le_bytes([idat[pos + 1], idat[pos + 2]]);
        let nlen = u16::from_le_bytes([idat[pos + 3], idat[pos + 4]]);
        if nlen != !len {
            return Err(bad("stored block lengths do not complement"));
        }
        pos += 5;
        let len = usize::from(len);
        if pos + len > idat.len() {
            return Err(bad("truncated stored block"));
        }
        raw.extend_from_slice(&idat[pos..pos + len]);
        pos += len;
        if block & 1 != 0 {
            break;
        }
    }
    if pos + 4 > idat.len() {
        return Err(bad("missing Adler-32"));
    }
    let checksum = u32::from_be_bytes(idat[pos..pos + 4].try_into().unwrap());
    if checksum != adler32(&raw) {
        return Err(bad("Adler-32 mismatch"));
    }

    let stride = (width as usize)
        .checked_mul(4)
        .and_then(|n| n.checked_add(1))
        .and_then(|n| n.checked_mul(height as usize))
        .ok_or(PngError::TooLarge)?;
    if raw.len() != stride {
        return Err(bad("scanline data is not the declared size"));
    }
    let mut rgba = Vec::with_capacity(stride - height as usize);
    for row in raw.chunks_exact(width as usize * 4 + 1) {
        if row[0] != 0 {
            return Err(bad("only filter type 0"));
        }
        rgba.extend_from_slice(&row[1..]);
    }
    Ok((rgba, width, height))
}

/// Write an RGBA PNG to `path`. See [`encode_png`] for the buffer layout.
pub fn write_png(
    path: impl AsRef<Path>,
    rgba: &[u8],
    width: u32,
    height: u32,
) -> Result<(), PngError> {
    let bytes = encode_png(rgba, width, height)?;
    std::fs::write(path, bytes)?;
    Ok(())
}

/// Append one PNG chunk: big-endian length, type, data, CRC-32(type + data).
fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc_input = Vec::with_capacity(4 + data.len());
    crc_input.extend_from_slice(kind);
    crc_input.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_input).to_be_bytes());
}

/// A zlib stream (RFC 1950) whose DEFLATE payload is stored blocks (RFC 1951
/// §3.2.3). `0x78 0x01` is CM=8/CINFO=7 with a valid FCHECK and no dictionary.
fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + raw.len() / 65535 * 5 + 6);
    out.extend_from_slice(&[0x78, 0x01]);

    // DEFLATE stored blocks cap their length at 65535 bytes (a u16).
    let mut offset = 0;
    loop {
        let remaining = raw.len() - offset;
        let len = remaining.min(65535);
        let final_block = len == remaining;
        out.push(u8::from(final_block)); // BFINAL in bit 0, BTYPE=00
        let n = len as u16;
        out.extend_from_slice(&n.to_le_bytes());
        out.extend_from_slice(&(!n).to_le_bytes());
        out.extend_from_slice(&raw[offset..offset + len]);
        offset += len;
        if final_block {
            break;
        }
    }

    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

/// CRC-32/IEEE (polynomial 0xEDB88320), the checksum PNG chunks use.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Adler-32 of the uncompressed stream, as zlib requires. Modulo is taken
/// every `NMAX` bytes so `a`/`b` stay within `u32` for arbitrarily large input.
fn adler32(bytes: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    const NMAX: usize = 5552;
    let (mut a, mut b) = (1u32, 0u32);
    for group in bytes.chunks(NMAX) {
        for &byte in group {
            a += byte as u32;
            b += a;
        }
        a %= MOD;
        b %= MOD;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_the_known_check_value() {
        // CRC-32("123456789") = 0xCBF43926 (the classic check value).
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn adler32_matches_the_known_check_value() {
        // Adler-32("Wikipedia") = 0x11E60398.
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
    }

    #[test]
    fn a_png_has_the_expected_chunk_structure() {
        let rgba = [10, 20, 30, 255, 40, 50, 60, 128]; // 2x1
        let png = encode_png(&rgba, 2, 1).unwrap();
        assert_eq!(
            &png[..8],
            &[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n']
        );

        // Walk the chunks and verify each CRC; collect the types in order.
        let mut at = 8;
        let mut kinds = Vec::new();
        let mut idat = Vec::new();
        while at + 12 <= png.len() {
            let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            let kind = &png[at + 4..at + 8];
            let data_end = at + 8 + len;
            let mut crc_input = Vec::with_capacity(4 + len);
            crc_input.extend_from_slice(kind);
            crc_input.extend_from_slice(&png[at + 8..data_end]);
            let stored = u32::from_be_bytes(png[data_end..data_end + 4].try_into().unwrap());
            assert_eq!(stored, crc32(&crc_input), "CRC of {:?}", kind);
            if kind == b"IDAT" {
                idat.extend_from_slice(&png[at + 8..data_end]);
            }
            kinds.push(String::from_utf8_lossy(kind).to_string());
            at = data_end + 4;
        }
        assert_eq!(at, png.len(), "no trailing bytes after IEND");
        assert_eq!(kinds, ["IHDR", "IDAT", "IEND"]);

        // IHDR carries the dimensions and the RGBA8 signature.
        let ihdr_at = 8 + 8;
        assert_eq!(
            u32::from_be_bytes(png[ihdr_at..ihdr_at + 4].try_into().unwrap()),
            2
        );
        assert_eq!(
            u32::from_be_bytes(png[ihdr_at + 4..ihdr_at + 8].try_into().unwrap()),
            1
        );
        assert_eq!(&png[ihdr_at + 8..ihdr_at + 13], &[8, 6, 0, 0, 0]);

        // zlib header, one final stored block, then Adler-32 of the raw stream.
        assert_eq!(&idat[..2], &[0x78, 0x01]);
        assert_eq!(idat[2], 0x01, "a single final stored block");
        let expected_raw = vec![0, 10, 20, 30, 255, 40, 50, 60, 128];
        assert_eq!(
            u32::from_be_bytes(idat[idat.len() - 4..].try_into().unwrap()),
            adler32(&expected_raw)
        );
    }

    #[test]
    fn encoded_pngs_decode_back_to_their_pixels() {
        let rgba = [
            1, 2, 3, 255, 200, 100, 50, 128, 0, 0, 0, 0, //
            255, 255, 255, 255, 7, 8, 9, 64, 90, 180, 220, 255,
        ];
        let png = encode_png(&rgba, 3, 2).unwrap();
        let (decoded, width, height) = decode_png(&png).unwrap();
        assert_eq!((width, height), (3, 2));
        assert_eq!(decoded, rgba);
        // A flipped bit fails the chunk CRC rather than decoding to wrong pixels.
        let mut corrupt = png.clone();
        corrupt[40] ^= 0xff;
        assert!(matches!(decode_png(&corrupt), Err(PngError::Malformed(_))));
        // Only this encoder's form is decoded.
        assert!(matches!(
            decode_png(b"not a png"),
            Err(PngError::Malformed(_))
        ));
    }

    #[test]
    fn pixels_round_trip_through_a_real_decoder() {
        // 3x2 with distinct, non-grey pixels including a transparent one.
        let rgba = [
            1, 2, 3, 255, 200, 100, 50, 128, 0, 0, 0, 0, //
            255, 255, 255, 255, 7, 8, 9, 64, 90, 180, 220, 255,
        ];
        let png = encode_png(&rgba, 3, 2).unwrap();
        let decoded = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!((decoded.width(), decoded.height()), (3, 2));
        assert_eq!(decoded.as_raw(), &rgba);
    }

    #[test]
    fn large_images_split_into_multiple_deflate_blocks() {
        // Width 30000 forces a row of 120000 bytes -> more than one 65535 block.
        let width = 30_000u32;
        let rgba = vec![0x2a; width as usize * 4];
        let png = encode_png(&rgba, width, 1).unwrap();
        assert!(png.len() > 65535);
        let decoded = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(decoded.width(), width);
        assert_eq!(decoded.as_raw(), &rgba);
    }

    #[test]
    fn bad_buffers_are_rejected() {
        assert!(matches!(
            encode_png(&[], 0, 1),
            Err(PngError::ZeroDimension)
        ));
        assert!(matches!(
            encode_png(&[], 1, 0),
            Err(PngError::ZeroDimension)
        ));
        assert!(matches!(
            encode_png(&[0u8; 3], 1, 1),
            Err(PngError::LengthMismatch {
                expected: 4,
                got: 3
            })
        ));
    }
}
