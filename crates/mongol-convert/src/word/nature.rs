//! Vowel-harmony nature of a Mongolian letter (`Chagh`, `Hundii`, or neutral `Saarmag`).

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Nature {
    /// 阳性 (masculine)
    Chagh,
    /// 阴性 (feminine)
    Hundii,
    /// 中性 (neutral) — the default that latches to the first non-neutral nature seen.
    Saarmag,
}
