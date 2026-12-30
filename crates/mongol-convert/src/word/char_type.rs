//! Classifies a code point as Mongolian or non-Mongolian; drives space-padding in
//! `ShapeWordFragment::get_locate_key` and `LetterWordFragment::get_key` (head/tail context).

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum CharType {
    Mongolian,
    Other,
}
