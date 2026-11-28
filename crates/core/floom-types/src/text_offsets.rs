// SPDX-License-Identifier: MIT
//! Offset arithmetic shared by the native text-field providers.
//!
//! Two unit systems meet here. Floom counts **UTF-8 bytes** and never splits a
//! character; Android's `EditText` and iOS's `UITextField` both count **UTF-16
//! units**, so an emoji is two of them and one caret index differs from one
//! byte offset. Both conversions live here, away from the platform bindings, so
//! they run (and are tested) on the host.

use std::ops::Range;

/// The one range that turns `old` into `new`: shared prefix and suffix trimmed.
///
/// `old` is the text the field had when its state was last pushed, `new` is
/// what it holds now. The result never splits a character on either side.
pub fn diff_range(old: &str, new: &str) -> (Range<usize>, String) {
    if old == new {
        return (0..0, String::new());
    }
    let old_b = old.as_bytes();
    let new_b = new.as_bytes();
    let mut start = 0;
    while start < old_b.len() && start < new_b.len() && old_b[start] == new_b[start] {
        start += 1;
    }
    // Never split a UTF-8 character: back off to the previous boundary.
    while start > 0 && !old.is_char_boundary(start) {
        start -= 1;
    }
    let mut old_end = old.len();
    let mut new_end = new.len();
    while old_end > start && new_end > start && old_b[old_end - 1] == new_b[new_end - 1] {
        old_end -= 1;
        new_end -= 1;
    }
    while new_end < new.len() && !new.is_char_boundary(new_end) {
        new_end += 1;
    }
    (start..old_end, new[start..new_end].to_string())
}

/// UTF-16 unit index of `byte_offset` — what `setSelection` and
/// `offsetFromPosition:toPosition:` count. A non-BMP character is two units,
/// not one.
pub fn utf16_index(text: &str, byte_offset: usize) -> usize {
    let clamped = byte_offset.min(text.len());
    let mut boundary = clamped;
    while boundary > 0 && !text.is_char_boundary(boundary) {
        boundary -= 1;
    }
    text[..boundary].encode_utf16().count()
}

/// Byte offset of a UTF-16 unit index. `getSelectionStart` answers `-1` when
/// the field has no selection; that is reported as the end of the text.
pub fn byte_offset(text: &str, utf16_units: i32) -> usize {
    if utf16_units < 0 {
        return text.len();
    }
    let mut left = utf16_units as usize;
    for (byte, ch) in text.char_indices() {
        if left == 0 {
            return byte;
        }
        left = left.saturating_sub(ch.len_utf16());
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_keeps_the_untouched_prefix_and_suffix() {
        assert_eq!(diff_range("abc", "abc"), (0..0, String::new()));
        assert_eq!(diff_range("abc", "abcd"), (3..3, "d".to_string()));
        assert_eq!(diff_range("abcd", "abc"), (3..4, String::new()));
        assert_eq!(diff_range("abc", "axc"), (1..2, "x".to_string()));
    }

    #[test]
    fn diff_never_splits_a_character() {
        // "汉字" is 3 bytes each; replacing the second char must not start at
        // byte 4 (inside the first char).
        assert_eq!(diff_range("汉字", "汉"), (3..6, String::new()));
        assert_eq!(diff_range("汉", "汉字"), (3..3, "字".to_string()));
    }

    #[test]
    fn utf16_index_counts_units_not_bytes() {
        assert_eq!(utf16_index("abc", 2), 2);
        assert_eq!(utf16_index("汉字", 3), 1);
        // An emoji is 4 bytes (UTF-8) but 2 units (UTF-16).
        assert_eq!(utf16_index("\u{1F600}", 4), 2);
        assert_eq!(utf16_index("\u{1F600}a", 5), 3);
    }

    #[test]
    fn byte_offset_inverts_utf16_index() {
        for text in ["", "abc", "汉字", "\u{1F600}a", "a\u{1F600}\u{1F600}"] {
            for byte in 0..=text.len() {
                if !text.is_char_boundary(byte) {
                    continue;
                }
                let units = utf16_index(text, byte) as i32;
                assert_eq!(byte_offset(text, units), byte, "round trip for {text:?}");
            }
        }
        assert_eq!(byte_offset("abc", -1), 3);
    }
}
