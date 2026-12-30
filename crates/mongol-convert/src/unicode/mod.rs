//! Unicode-block code-point classifiers.
//!
//! `mgl` classifies standard Mongolian Unicode ranges directly; `z52` and `zvvnmod` look up
//! sorted membership tables under `tables/` via binary search.

pub mod mgl;
pub mod z52;
pub mod zvvnmod;

/// Membership test on an ascending-sorted `char` slice. `tables::tests` guards that invariant,
/// so binary search is valid.
#[inline]
pub(crate) fn sorted_contains(slice: &[char], c: char) -> bool {
    slice.binary_search(&c).is_ok()
}
