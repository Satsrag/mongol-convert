//! Regression tests for Z52 `U+1866` (odoi suul / short tail) after `U+186D` (`O`),
//! mapping to ZVVNMOD `UE_FINA` (`U+E010`), including Satsrag/mongol-convert#65.

use mongol_convert::{translate, translate_with_warnings, CodeType};

/// Exact Z52 sentence from Satsrag/mongol-convert#65 (3rd word is `ᢔᡭᡦ` = `U+1894 U+186D U+1866`).
const ISSUE_65_Z52: &str = "\u{1865}\u{188A}\u{186A}\u{1868} \u{186C}\u{186C}\u{1867} \u{1894}\u{186D}\u{1866} \u{1894}\u{186C}\u{186C}\u{1868} \u{1894}\u{186A}\u{1871}\u{186A}\u{186A}\u{186A}\u{1873} \u{186F}\u{186D}\u{1899}\u{186D}\u{1887} \u{1865}\u{1868}";

/// Expected UTN #57 text written by the reporter (using `ᠰᠦ` = `U+1830 U+1826`, which shapes
/// identically to canonical `mng-canonical/6` `ᠰᠥ᠋` = `U+1830 U+1825 U+180B`).
const ISSUE_65_REPORTED_UTN57: &str = "\u{1820}\u{180B}\u{182D}\u{180C}\u{1821}\u{180B} \u{1822}\u{180B}\u{1822}\u{180D}\u{1820}\u{180C} \u{1830}\u{1826} \u{1830}\u{1822}\u{180D}\u{182D}\u{180C} \u{1830}\u{1820}\u{1828}\u{180B}\u{1820}\u{1820}\u{1820}\u{1823}\u{180C} \u{1828}\u{1823}\u{1832}\u{180C}\u{1823}\u{182C} \u{1820}\u{180B}";

/// Canonical UTN #57 (`mng-canonical/6`) output produced by `zvvnmod-utn57` / `mongol-norm`.
const ISSUE_65_CANONICAL_UTN57: &str = "\u{1820}\u{180B}\u{182D}\u{180C}\u{1821}\u{180B} \u{1822}\u{180B}\u{1822}\u{180D}\u{1820}\u{180C} \u{1830}\u{1825}\u{180B} \u{1830}\u{1822}\u{180D}\u{182D}\u{180C} \u{1830}\u{1820}\u{1828}\u{180B}\u{1820}\u{1820}\u{1820}\u{1823}\u{180C} \u{1828}\u{1823}\u{1832}\u{180C}\u{1823}\u{182C} \u{1820}\u{180B}";

#[test]
fn issue_65_su_word_converts_cleanly_across_all_targets_and_round_trips() {
    let z52_su = "\u{1894}\u{186D}\u{1866}";
    let hub_su = "\u{E03C}\u{E010}";

    let hub = translate_with_warnings(CodeType::Z52, CodeType::Zvvnmod, z52_su).unwrap();
    assert_eq!(hub.text, hub_su);
    assert!(hub.warnings.is_empty(), "{:?}", hub.warnings);
    assert!(
        !hub.text.contains('\u{1866}'),
        "raw Z52 U+1866 leaked into hub: {:?}",
        hub.text
    );

    // UTN #57 canonical output (`ᠰᠥ᠋`) has the exact same written-unit shape (`SUe`) as `ᠰᠦ`
    // (`U+1830 U+1826`), with zero warnings and no leaked Z52/PUA/ZWJ scalars.
    let utn57 = translate_with_warnings(CodeType::Z52, CodeType::Utn57, z52_su).unwrap();
    assert_eq!(utn57.text, "\u{1830}\u{1825}\u{180B}");
    assert!(
        utn57.warnings.is_empty(),
        "expected no UTN #57 warnings, got: {:?}",
        utn57.warnings
    );
    assert!(!utn57.text.contains('\u{1866}'));
    assert!(!utn57.text.contains('\u{200D}'));
    assert!(utn57
        .text
        .chars()
        .all(|c| !('\u{E000}'..='\u{F8FF}').contains(&c)));

    assert_eq!(
        translate(CodeType::Z52, CodeType::Utn57Shape, z52_su).unwrap(),
        "SUe"
    );
    assert_eq!(
        translate(CodeType::Utn57, CodeType::Utn57Shape, "\u{1830}\u{1826}").unwrap(),
        "SUe"
    );
    assert_eq!(
        translate(CodeType::Utn57, CodeType::Utn57Shape, &utn57.text).unwrap(),
        "SUe"
    );

    // Reverse conversions from both `ᠰᠦ` and canonical `ᠰᠥ᠋` land on the exact hub and Z52 word.
    for utn57_spelling in ["\u{1830}\u{1826}", "\u{1830}\u{1825}\u{180B}"] {
        assert_eq!(
            translate(CodeType::Utn57, CodeType::Zvvnmod, utn57_spelling).unwrap(),
            hub_su
        );
        assert_eq!(
            translate(CodeType::Utn57, CodeType::Z52, utn57_spelling).unwrap(),
            z52_su
        );
    }

    // Other downstream targets and reverse round-trips.
    assert_eq!(
        translate(CodeType::Z52, CodeType::MenkLetter, z52_su).unwrap(),
        "\u{1830}\u{1826}"
    );
    assert_eq!(
        translate(CodeType::Z52, CodeType::Delehi, z52_su).unwrap(),
        "\u{1830}\u{1826}\u{180B}"
    );
    assert_eq!(
        translate(CodeType::Z52, CodeType::MenkShape, z52_su).unwrap(),
        "\u{E2FD}\u{E297}"
    );
    assert_eq!(
        translate(CodeType::MenkLetter, CodeType::Z52, "\u{1830}\u{1826}").unwrap(),
        z52_su
    );
    assert_eq!(
        translate(CodeType::Delehi, CodeType::Z52, "\u{1830}\u{1826}\u{180B}").unwrap(),
        z52_su
    );
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::Z52, "\u{E2FD}\u{E297}").unwrap(),
        z52_su
    );
}

#[test]
fn issue_65_full_sentence_converts_cleanly_to_utn57_and_matches_expected_shape() {
    let hub = translate_with_warnings(CodeType::Z52, CodeType::Zvvnmod, ISSUE_65_Z52).unwrap();
    assert!(hub.warnings.is_empty(), "{:?}", hub.warnings);
    assert!(
        !hub.text.contains('\u{1866}'),
        "raw Z52 U+1866 leaked into hub: {:?}",
        hub.text
    );
    assert_eq!(hub.text.split(' ').nth(2), Some("\u{E03C}\u{E010}"));

    let utn57 = translate_with_warnings(CodeType::Z52, CodeType::Utn57, ISSUE_65_Z52).unwrap();
    assert_eq!(utn57.text, ISSUE_65_CANONICAL_UTN57);
    assert!(
        utn57.warnings.is_empty(),
        "expected no UTN #57 warnings, got: {:?}",
        utn57.warnings
    );

    // Written-unit shape matches the reporter's expected sentence word-for-word.
    let expected_shape = translate(
        CodeType::Utn57,
        CodeType::Utn57Shape,
        ISSUE_65_REPORTED_UTN57,
    )
    .unwrap();
    assert_eq!(
        translate(CodeType::Z52, CodeType::Utn57Shape, ISSUE_65_Z52).unwrap(),
        expected_shape
    );
    assert_eq!(
        translate(CodeType::Utn57, CodeType::Zvvnmod, ISSUE_65_REPORTED_UTN57).unwrap(),
        hub.text
    );
    assert_eq!(
        translate(CodeType::Utn57, CodeType::Zvvnmod, ISSUE_65_CANONICAL_UTN57).unwrap(),
        hub.text
    );
}

#[test]
fn o_odoi_suul_handles_all_four_locate_key_contexts() {
    // Word-final after consonant or initial A (key `"\u{186d}\u{1866} "`).
    let word_final_cases = [
        (
            "\u{1865}\u{186D}\u{1866}",
            "\u{E000}\u{E010}",
            "\u{1820}\u{180B}\u{1825}\u{180B}",
            "AUe",
        ),
        (
            "\u{186F}\u{186D}\u{1866}",
            "\u{E027}\u{E010}",
            "\u{1828}\u{1825}\u{180B}",
            "NUe",
        ),
        (
            "\u{188F}\u{186D}\u{1866}",
            "\u{E039}\u{E010}",
            "\u{182F}\u{1825}\u{180B}",
            "LUe",
        ),
        (
            "\u{1898}\u{186D}\u{1866}",
            "\u{E042}\u{E010}",
            "\u{1832}\u{1825}\u{180B}",
            "TUe",
        ),
    ];
    for (z52, expected_hub, expected_utn57, expected_shape) in word_final_cases {
        assert_eq!(
            translate(CodeType::Z52, CodeType::Zvvnmod, z52).unwrap(),
            expected_hub,
            "z52={z52:?}"
        );
        let utn57 = translate_with_warnings(CodeType::Z52, CodeType::Utn57, z52).unwrap();
        assert_eq!(utn57.text, expected_utn57, "z52={z52:?}");
        assert!(
            utn57.warnings.is_empty(),
            "z52={z52:?}: {:?}",
            utn57.warnings
        );
        assert_eq!(
            translate(CodeType::Z52, CodeType::Utn57Shape, z52).unwrap(),
            expected_shape,
            "shape z52={z52:?}"
        );
        assert_eq!(
            translate(CodeType::Utn57, CodeType::Z52, &utn57.text).unwrap(),
            z52,
            "round-trip z52={z52:?}"
        );
    }
    // Isolated UTN #57 `ᠥ` (U+1825) and `ᠦ` (U+1826) both shape to `AUe` and encode to `ᡥᡭᡦ`.
    for isol_ue in ["\u{1825}", "\u{1826}"] {
        assert_eq!(
            translate(CodeType::Utn57, CodeType::Utn57Shape, isol_ue).unwrap(),
            "AUe"
        );
        assert_eq!(
            translate(CodeType::Utn57, CodeType::Z52, isol_ue).unwrap(),
            "\u{1865}\u{186D}\u{1866}"
        );
    }

    // Medial before another Z52 glyph such as chachlag U+1868 (key `"\u{186d}\u{1866}"`).
    assert_eq!(
        translate(
            CodeType::Z52,
            CodeType::Zvvnmod,
            "\u{1894}\u{186D}\u{1866}\u{1868}"
        )
        .unwrap(),
        "\u{E03C}\u{E010}\u{E00D}"
    );

    // Isolated (key `" \u{186d}\u{1866} "`) and word-initial before another Z52 glyph
    // (key `" \u{186d}\u{1866}"`).
    assert_eq!(
        translate(CodeType::Z52, CodeType::Zvvnmod, "\u{186D}\u{1866}").unwrap(),
        "\u{E010}"
    );
    assert_eq!(
        translate(CodeType::Z52, CodeType::Zvvnmod, "\u{186D}\u{1866}\u{1868}").unwrap(),
        "\u{E010}\u{E00D}"
    );
}

#[test]
fn sibling_odoi_suul_and_bowed_ligatures_preserve_longest_match_and_round_trip() {
    // All 5 bowed consonants + O + odoi suul (word-initial and medial) must still resolve to
    // their dedicated 3-char bowed ligatures rather than splitting off `U+186D U+1866`.
    let bowed_cases = [
        // (Z52 word-initial, expected isol hub, Z52 after A_INIT, expected medial hub)
        (
            "\u{1874}\u{186D}\u{1866}",
            "\u{E07B}",
            "\u{1865}\u{1874}\u{186D}\u{1866}",
            "\u{E000}\u{E0CD}",
        ),
        (
            "\u{1877}\u{186D}\u{1866}",
            "\u{E088}",
            "\u{1865}\u{1877}\u{186D}\u{1866}",
            "\u{E000}\u{E0CE}",
        ),
        (
            "\u{188B}\u{186D}\u{1866}",
            "\u{E093}",
            "\u{1865}\u{188B}\u{186D}\u{1866}",
            "\u{E000}\u{E0CF}",
        ),
        (
            "\u{18A2}\u{186D}\u{1866}",
            "\u{E0A1}",
            "\u{1865}\u{18A2}\u{186D}\u{1866}",
            "\u{E000}\u{E0D0}",
        ),
        (
            "\u{18A5}\u{186D}\u{1866}",
            "\u{E0AF}",
            "\u{1865}\u{18A5}\u{186D}\u{1866}",
            "\u{E000}\u{E0BC}",
        ),
    ];
    for (isol_z52, isol_hub, fina_z52, fina_hub) in bowed_cases {
        assert_eq!(
            translate(CodeType::Z52, CodeType::Zvvnmod, isol_z52).unwrap(),
            isol_hub
        );
        assert_eq!(
            translate(CodeType::Zvvnmod, CodeType::Z52, isol_hub).unwrap(),
            isol_z52
        );
        assert_eq!(
            translate(CodeType::Z52, CodeType::Zvvnmod, fina_z52).unwrap(),
            fina_hub
        );
        assert_eq!(
            translate(CodeType::Zvvnmod, CodeType::Z52, fina_hub).unwrap(),
            fina_z52
        );
    }

    // All 9 single-consonant + odoi suul final forms round-trip cleanly.
    let consonant_cases = [
        ("\u{1898}\u{1866}", "\u{E044}"),
        ("\u{1899}\u{1866}", "\u{E049}"),
        ("\u{189A}\u{1866}", "\u{E04C}"),
        ("\u{189B}\u{1866}", "\u{E04F}"),
        ("\u{189F}\u{1866}", "\u{E058}"),
        ("\u{18A6}\u{1866}", "\u{E061}"),
        ("\u{18A7}\u{1866}", "\u{E064}"),
        ("\u{18A8}\u{1866}", "\u{E067}"),
        ("\u{18AA}\u{1866}", "\u{E06A}"),
    ];
    for (z52, hub) in consonant_cases {
        assert_eq!(
            translate(CodeType::Z52, CodeType::Zvvnmod, z52).unwrap(),
            hub
        );
        assert_eq!(
            translate(CodeType::Zvvnmod, CodeType::Z52, hub).unwrap(),
            z52
        );
    }
}
