//! Z52 Unicode block predicates, backed by `tables::z52_block`.

use crate::tables::z52_block::{Z52_CODES, Z52_CODE_PUNCTUATIONS};
use crate::unicode::sorted_contains;

/// True if `c` is a Z52 glyph code point (sparse set).
#[inline]
pub fn is_z52_code(c: char) -> bool {
    sorted_contains(Z52_CODES, c)
}

/// True if `c` is a Z52 punctuation code point (`U+184F..=U+1863`).
#[inline]
pub fn is_z52_code_punctuation(c: char) -> bool {
    sorted_contains(Z52_CODE_PUNCTUATIONS, c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membership() {
        assert!(is_z52_code('\u{1865}'));
        assert!(is_z52_code('\u{18aa}'));
        assert!(!is_z52_code('\u{1869}')); // a real gap in the Z52 set
        assert!(!is_z52_code('\u{184f}')); // that's a punctuation, not a code
        assert!(is_z52_code_punctuation('\u{184f}'));
        assert!(is_z52_code_punctuation('\u{1863}'));
        assert!(!is_z52_code_punctuation('\u{1864}'));
    }
}
