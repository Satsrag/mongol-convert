//! First-class Rust-owned lookup tables and code-point membership sets.
//!
//! Each table is directly editable; keep keys and character slices strictly ascending and
//! duplicate-free so binary searches in `code_mapper` and `unicode` stay valid (enforced by
//! `tables::tests`).

/// Strict Z52 punctuation encoding backed by font and IME evidence.
pub mod z52_punctuation;

pub mod from_delehi;
pub mod from_menk_letter;
pub mod from_menk_shape;
pub mod from_z52;
pub mod menk_shape_block;
pub mod to_delehi;
pub mod to_menk_letter;
pub mod to_menk_shape;
pub mod to_z52;
pub mod z52_block;
pub mod zvvnmod_block;

#[cfg(test)]
mod tests {
    //! Guards that every lookup table and membership set is non-empty, strictly ascending, and
    //! duplicate-free in Rust ordering, so binary searches in `code_mapper` / `unicode` are valid.

    fn map_sorted_unique(m: &[(&str, &str)]) -> bool {
        !m.is_empty() && m.windows(2).all(|w| w[0].0 < w[1].0)
    }
    fn chars_sorted_unique(s: &[char]) -> bool {
        !s.is_empty() && s.windows(2).all(|w| w[0] < w[1])
    }

    #[test]
    fn shape_mappers_sorted_unique() {
        assert!(map_sorted_unique(super::from_z52::FROM_Z52));
        assert!(map_sorted_unique(super::to_z52::TO_Z52));
        assert!(map_sorted_unique(super::from_menk_shape::FROM_MENK_SHAPE));
        assert!(map_sorted_unique(super::to_menk_shape::TO_MENK_SHAPE));
        assert_eq!(super::z52_punctuation::UNICODE_TO_Z52_PUNCTUATION.len(), 21);
        assert!(super::z52_punctuation::UNICODE_TO_Z52_PUNCTUATION
            .windows(2)
            .all(|window| window[0].0 < window[1].0));
    }

    #[test]
    fn char_sets_sorted_unique() {
        assert!(chars_sorted_unique(super::z52_block::Z52_CODES));
        assert!(chars_sorted_unique(super::z52_block::Z52_CODE_PUNCTUATIONS));
        assert!(chars_sorted_unique(super::zvvnmod_block::ZVVNMOD_CODES));
        assert!(chars_sorted_unique(super::zvvnmod_block::ZVVNMOD_TAIL_CODES));
        assert!(chars_sorted_unique(super::zvvnmod_block::ZVVNMOD_PUNCTUATIONS));
        assert!(chars_sorted_unique(super::menk_shape_block::MENK_SHAPE_NOT_SUPPORT));
    }

    #[test]
    fn letter_mappers_sorted_unique() {
        use super::*;
        for m in [
            from_delehi::FROM_DELEHI,
            from_delehi::FROM_DELEHI_CHAGH,
            from_delehi::FROM_DELEHI_HUNDII,
            from_delehi::FROM_DELEHI_SAARMAG,
            to_delehi::TO_DELEHI,
            from_menk_letter::FROM_MENK_LETTER,
            from_menk_letter::FROM_MENK_LETTER_CHAGH,
            from_menk_letter::FROM_MENK_LETTER_HUNDII,
            from_menk_letter::FROM_MENK_LETTER_SAARMAG,
            from_menk_letter::FROM_MENK_LETTER_W_WITH_EHSHIG,
            to_menk_letter::TO_MENK_LETTER,
            to_menk_letter::TO_MENK_LETTER_HUNDII,
            to_menk_letter::TO_MENK_LETTER_CHAGH,
        ] {
            assert!(map_sorted_unique(m));
        }
    }
}
