//! Regression tests for MenkShape tail Galik letters `U+E34B..=U+E34F` (`ᡀ` LHA, `ᡁ` ZHI,
//! `ᡂ` CHI) and formal ZVVNMOD `ZR_INIT` (`U+E0E7`), including Satsrag/mongol-convert#61.

use mongol_convert::{translate, translate_with_warnings, CodeType};

/// Exact input from Satsrag/mongol-convert#61 (`menk_shape` -> `zvvnmod` -> `utn57`).
const ISSUE_61_INPUT: &str =
    "\u{E2CE}\u{0020}\u{E243}\u{0020}\u{E34B}\u{E2D8}\u{E26C}\u{E2C5}\u{E26D}\u{E302}\u{E2A9}\u{E328}\u{E2AB}\u{E2BB}";

const ISSUE_61_HUB: &str = "\u{E02F}\u{0020}\u{00B7}\u{0020}\u{E039}\u{E066}\u{E005}\u{E005}\u{E005}\u{E07D}\u{E03D}\u{E008}\u{E006}\u{E054}\u{E008}\u{E005}\u{E006}\u{E00D}";

const ISSUE_61_UTN57: &str = "\u{182C}\u{0020}\u{00B7}\u{0020}\u{182F}\u{183E}\u{1820}\u{1820}\u{1820}\u{182A}\u{1820}\u{1830}\u{1823}\u{1822}\u{180D}\u{1837}\u{1823}\u{1820}\u{182D}\u{180C}";

#[test]
fn issue_61_menk_shape_converts_cleanly_to_zvvnmod_and_utn57() {
    let hub = translate_with_warnings(CodeType::MenkShape, CodeType::Zvvnmod, ISSUE_61_INPUT)
        .unwrap();
    assert_eq!(hub.text, ISSUE_61_HUB);
    assert!(hub.warnings.is_empty(), "{:?}", hub.warnings);
    assert!(
        !hub.text.contains('\u{E34B}'),
        "unmapped MenkShape U+E34B leaked into hub: {:?}",
        hub.text
    );

    let utn57 = translate_with_warnings(CodeType::MenkShape, CodeType::Utn57, ISSUE_61_INPUT)
        .unwrap();
    assert_eq!(utn57.text, ISSUE_61_UTN57);
    assert!(
        utn57.warnings.is_empty(),
        "expected no invented-ZWJ warning, got: {:?}",
        utn57.warnings
    );
    assert!(
        utn57
            .text
            .chars()
            .all(|c| !('\u{E000}'..='\u{F8FF}').contains(&c)),
        "PUA scalar leaked into UTN #57 output: {:?}",
        utn57.text
    );
    assert!(
        !utn57.text.contains('\u{200D}'),
        "invented ZWJ leaked into UTN #57 output: {:?}",
        utn57.text
    );

    // Round-trip back from UTN #57 lands on the exact same hub and keeps U+E34B in MenkShape.
    assert_eq!(
        translate(CodeType::Utn57, CodeType::Zvvnmod, &utn57.text).unwrap(),
        ISSUE_61_HUB
    );
    let back_menk = translate(CodeType::Utn57, CodeType::MenkShape, &utn57.text).unwrap();
    assert!(
        back_menk.contains('\u{E34B}'),
        "expected U+E34B ligature in reverse MenkShape output: {back_menk:?}"
    );

    // Downstream non-UTN57 targets must also convert ISSUE_61_INPUT without leaking PUA scalars.
    let expected_letter = "\u{182C}\u{0020}\u{00B7}\u{0020}\u{182F}\u{183E}\u{1820}\u{1820}\u{1820}\u{182A}\u{1820}\u{1830}\u{1823}\u{180D}\u{1822}\u{1837}\u{1823}\u{1829}";
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::Delehi, ISSUE_61_INPUT).unwrap(),
        expected_letter
    );
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::MenkLetter, ISSUE_61_INPUT).unwrap(),
        expected_letter
    );
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::Z52, ISSUE_61_INPUT).unwrap(),
        "\u{1878}\u{202F}\u{184F}\u{202F}\u{188F}\u{18A8}\u{186A}\u{186A}\u{186A}\u{1873}\u{186A}\u{1894}\u{186D}\u{186C}\u{189E}\u{186D}\u{186A}\u{186C}\u{1868}"
    );
}

#[test]
fn lha_initial_and_medial_forms_convert_without_warnings() {
    let cases = [
        // Isolated and initial U+E34B (L_INIT + Hr)
        ("\u{E34B}", "\u{E039}\u{E067}", "\u{182F}\u{183E}"),
        (
            "\u{E34B}\u{E268}",
            "\u{E039}\u{E066}\u{E00C}",
            "\u{182F}\u{183E}\u{1820}\u{180C}",
        ),
        // Medial and final U+E34C (L_MEDI + Hr)
        (
            "\u{E271}\u{E34C}\u{E268}",
            "\u{E000}\u{E03A}\u{E066}\u{E00C}",
            "\u{1820}\u{180B}\u{182F}\u{183E}\u{1820}\u{180C}",
        ),
        (
            "\u{E271}\u{E34C}",
            "\u{E000}\u{E03A}\u{E067}",
            "\u{1820}\u{180B}\u{182F}\u{183E}",
        ),
        // Medial and final U+E34D (L_MEDI + Hr after bowed consonant)
        (
            "\u{E2C1}\u{E34D}\u{E268}",
            "\u{E029}\u{E03A}\u{E066}\u{E00C}",
            "\u{182A}\u{182F}\u{183E}\u{1820}\u{180C}",
        ),
        (
            "\u{E2C1}\u{E34D}",
            "\u{E029}\u{E03A}\u{E067}",
            "\u{182A}\u{182F}\u{183E}",
        ),
    ];

    for (menk, expected_hub, expected_utn57) in cases {
        assert_eq!(
            translate(CodeType::MenkShape, CodeType::Zvvnmod, menk).unwrap(),
            expected_hub,
            "menk={menk:?}"
        );
        let utn57 = translate_with_warnings(CodeType::MenkShape, CodeType::Utn57, menk).unwrap();
        assert_eq!(utn57.text, expected_utn57, "menk={menk:?}");
        assert!(utn57.warnings.is_empty(), "menk={menk:?}: {:?}", utn57.warnings);
        assert_eq!(
            translate(CodeType::Utn57, CodeType::Zvvnmod, &utn57.text).unwrap(),
            expected_hub,
            "round-trip hub for menk={menk:?}"
        );
    }

    // Reverse ZVVNMOD -> MenkShape emits the ligatures U+E34B / U+E34C for L + Hr_medi.
    assert_eq!(
        translate(CodeType::Zvvnmod, CodeType::MenkShape, "\u{E039}\u{E066}\u{E00C}").unwrap(),
        "\u{E34B}\u{E2B5}"
    );
    assert_eq!(
        translate(
            CodeType::Zvvnmod,
            CodeType::MenkShape,
            "\u{E000}\u{E03A}\u{E066}\u{E00C}"
        )
        .unwrap(),
        "\u{E271}\u{E34C}\u{E2B5}"
    );
    // UTN #57 U+1840 (ᡀ) agrees with MenkShape on the hub and encodes back to U+E34B / U+E34C.
    assert_eq!(
        translate(CodeType::Utn57, CodeType::MenkShape, "\u{1840}\u{1820}").unwrap(),
        "\u{E34B}\u{E2B5}"
    );
    assert_eq!(
        translate(
            CodeType::Utn57,
            CodeType::MenkShape,
            "\u{1820}\u{1840}\u{1820}"
        )
        .unwrap(),
        "\u{E271}\u{E26C}\u{E34C}\u{E2B5}"
    );
}

#[test]
fn zhi_e34e_converts_cleanly_across_all_positions_and_targets() {
    let cases = [
        ("\u{E34E}", "\u{E0E7}", "\u{1841}"),
        (
            "\u{E34E}\u{E268}",
            "\u{E0E7}\u{E00C}",
            "\u{1841}\u{1820}\u{180C}",
        ),
        (
            "\u{E271}\u{E34E}\u{E268}",
            "\u{E000}\u{E066}\u{E00C}",
            "\u{1820}\u{180B}\u{183E}\u{1820}\u{180C}",
        ),
        (
            "\u{E271}\u{E34E}",
            "\u{E000}\u{E067}",
            "\u{1820}\u{180B}\u{183E}",
        ),
    ];

    for (menk, expected_hub, expected_utn57) in cases {
        assert_eq!(
            translate(CodeType::MenkShape, CodeType::Zvvnmod, menk).unwrap(),
            expected_hub,
            "menk={menk:?}"
        );
        let utn57 = translate_with_warnings(CodeType::MenkShape, CodeType::Utn57, menk).unwrap();
        assert_eq!(utn57.text, expected_utn57, "menk={menk:?}");
        assert!(utn57.warnings.is_empty(), "menk={menk:?}: {:?}", utn57.warnings);
        assert_eq!(
            translate(CodeType::Utn57, CodeType::Zvvnmod, &utn57.text).unwrap(),
            expected_hub,
            "round-trip hub for menk={menk:?}"
        );
    }

    // ZR_INIT (U+E0E7) must not leak into any downstream target.
    assert_eq!(
        translate(CodeType::Utn57, CodeType::MenkShape, "\u{1841}").unwrap(),
        "\u{E34E}"
    );
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::Delehi, "\u{E34E}").unwrap(),
        "\u{1841}"
    );
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::MenkLetter, "\u{E34E}").unwrap(),
        "\u{1841}"
    );
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::Z52, "\u{E34E}").unwrap(),
        "\u{18A8}"
    );

    // Multi-char words starting with U+E34E (hub U+E0E7) must not leak or break segmentation
    // in Delehi, MenkLetter (both chagh and hundii word natures), or Z52.
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::Delehi, "\u{E34E}\u{E268}").unwrap(),
        "\u{1841}\u{1820}"
    );
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::MenkLetter, "\u{E34E}\u{E268}").unwrap(),
        "\u{1841}\u{1820}"
    );
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::Z52, "\u{E34E}\u{E268}").unwrap(),
        "\u{18A8}\u{1867}"
    );
    // Hundii nature triggered by U+E031 (from U+E2DF) verifies T_MAP fallback in MenkLetterTo.
    assert_eq!(
        translate(
            CodeType::MenkShape,
            CodeType::MenkLetter,
            "\u{E34E}\u{E2DF}\u{E268}"
        )
        .unwrap(),
        "\u{1841}\u{182D}\u{1821}"
    );
}

#[test]
fn chi_e34f_converts_cleanly_in_all_four_positions() {
    let cases = [
        ("\u{E34F}", "\u{E001}\u{E00F}", "\u{1824}\u{180B}\u{1823}\u{180B}"),
        (
            "\u{E34F}\u{E268}",
            "\u{E001}\u{E008}\u{E00C}",
            "\u{1824}\u{180B}\u{1823}\u{1820}\u{180C}",
        ),
        (
            "\u{E271}\u{E34F}\u{E268}",
            "\u{E000}\u{E008}\u{E008}\u{E00C}",
            "\u{1820}\u{180B}\u{1823}\u{1823}\u{1820}\u{180C}",
        ),
        (
            "\u{E271}\u{E34F}",
            "\u{E000}\u{E008}\u{E00F}",
            "\u{1820}\u{180B}\u{1823}\u{1823}\u{180B}",
        ),
    ];

    for (menk, expected_hub, expected_utn57) in cases {
        assert_eq!(
            translate(CodeType::MenkShape, CodeType::Zvvnmod, menk).unwrap(),
            expected_hub,
            "menk={menk:?}"
        );
        let utn57 = translate_with_warnings(CodeType::MenkShape, CodeType::Utn57, menk).unwrap();
        assert_eq!(utn57.text, expected_utn57, "menk={menk:?}");
        assert!(utn57.warnings.is_empty(), "menk={menk:?}: {:?}", utn57.warnings);
        assert_eq!(
            translate(CodeType::Utn57, CodeType::Zvvnmod, &utn57.text).unwrap(),
            expected_hub,
            "round-trip hub for menk={menk:?}"
        );
    }

    // MenkShape U+E34F agrees with UTN #57 U+1842 (ᡂ) on the hub.
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::Zvvnmod, "\u{E34F}").unwrap(),
        translate(CodeType::Utn57, CodeType::Zvvnmod, "\u{1842}").unwrap()
    );
    assert_eq!(
        translate(CodeType::MenkShape, CodeType::Zvvnmod, "\u{E34F}\u{E268}").unwrap(),
        translate(CodeType::Utn57, CodeType::Zvvnmod, "\u{1842}\u{1820}").unwrap()
    );
}
