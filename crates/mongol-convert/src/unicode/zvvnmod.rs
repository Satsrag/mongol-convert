//! ZVVNMOD (intermediate PUA hub) Unicode block predicates, backed by `tables::zvvnmod_block`.

use crate::tables::zvvnmod_block::{ZVVNMOD_CODES, ZVVNMOD_PUNCTUATIONS, ZVVNMOD_TAIL_CODES};
use crate::unicode::sorted_contains;

/// True if `c` is a ZVVNMOD shape code point.
#[inline]
pub fn is_zvvnmod_code(c: char) -> bool {
    sorted_contains(ZVVNMOD_CODES, c)
}

/// True if `c` is a ZVVNMOD tail glyph — load-bearing for `reslove_tsatslaga`.
#[inline]
pub fn is_zvvnmod_tail_code(c: char) -> bool {
    sorted_contains(ZVVNMOD_TAIL_CODES, c)
}

/// True if `c` is a ZVVNMOD punctuation or Birga code point.
#[inline]
pub fn is_zvvnmod_punctuation(c: char) -> bool {
    sorted_contains(ZVVNMOD_PUNCTUATIONS, c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membership() {
        assert!(is_zvvnmod_code('\u{e000}'));
        assert!(is_zvvnmod_code('\u{e144}'));
        assert!(is_zvvnmod_tail_code('\u{e00c}'));
        assert!(is_zvvnmod_tail_code('\u{e0d0}'));
        assert!(!is_zvvnmod_tail_code('\u{e000}')); // a code, but not a tail code
        assert!(is_zvvnmod_punctuation('\u{1800}'));
    }

    #[test]
    fn zvvnmod_birgas_use_unicode_supplement_codepoints() {
        for c in '\u{11660}'..='\u{11663}' {
            assert!(is_zvvnmod_punctuation(c));
        }
        for c in '\u{e23f}'..='\u{e242}' {
            assert!(!is_zvvnmod_punctuation(c));
        }
    }
}
