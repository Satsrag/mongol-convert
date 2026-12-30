//! String helpers for top-level short-circuiting and boundary checks.
//!
//! `is_blank` checks only ASCII control/space characters (`<= U+0020`), intentionally NOT treating
//! Unicode whitespace such as NBSP (`U+00A0`) or NNBSP (`U+202F`) as blank.

/// True if `s` is empty or every character is `<= U+0020`. (NBSP `U+00A0` is **not** blank.)
pub fn is_blank(s: &str) -> bool {
    s.chars().all(|c| (c as u32) <= 0x20)
}

/// True if `s` has length zero.
pub fn is_empty(s: &str) -> bool {
    s.is_empty()
}

/// True if `s` is non-blank and its last character equals `c`.
pub fn end_of_char(s: &str, c: char) -> bool {
    if is_blank(s) {
        return false;
    }
    s.chars().next_back() == Some(c)
}

/// True if both strings are non-blank and `s0` ends with `s1`.
pub fn end_of_str(s0: &str, s1: &str) -> bool {
    if is_blank(s0) || is_blank(s1) {
        return false;
    }
    s0.ends_with(s1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_only_strips_ascii_control_and_space() {
        assert!(is_blank(""));
        assert!(is_blank("   "));
        assert!(is_blank("\t\n\r "));
        assert!(!is_blank(" a "));
        assert!(!is_blank("x"));
        // Unlike str::trim(), NBSP (U+00A0 > U+0020) and EM SPACE are NOT treated as blank.
        assert!(!is_blank("\u{00A0}"));
        assert!(!is_blank("\u{2003}"));
    }

    #[test]
    fn end_of_helpers() {
        assert!(end_of_char("abc", 'c'));
        assert!(!end_of_char("abc", 'b'));
        assert!(!end_of_char("   ", ' '));
        assert!(end_of_str("hello", "lo"));
        assert!(!end_of_str("hello", "he"));
        assert!(!end_of_str("hi", "")); // blank s1 -> false
    }
}
