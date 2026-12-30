//! Standalone regression corpus over real Mongolian words (`tests/golden/golden.tsv`).
//!
//! The 11,492-row TSV fixture covers every `(from, to)` pair across `Zvvnmod`, `Z52`, `Menk_Shape`,
//! `Delehi`, and `Menk_Letter`, derived from `corpus_delehi.txt`. It was originally seeded from the
//! legacy `meco` baseline; `mongol-convert` is now an independent project, so expected values and
//! policy transforms here may be updated directly whenever conversion bugs are fixed or encoding
//! semantics are improved.
//!
//! Row format: `from \t to \t input \t output \t threw`, with `input`/`output` escaped so every
//! char outside printable-ASCII (and backslash) is `\uXXXX` — ASCII, diff-friendly, dependency-free.

use std::path::PathBuf;

fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' {
            assert_eq!(b.get(i + 1), Some(&b'u'), "bad escape near byte {i} in golden row");
            let cp = u32::from_str_radix(&s[i + 2..i + 6], 16).expect("bad \\u hex");
            out.push(char::from_u32(cp).expect("bad codepoint"));
            i += 6;
        } else {
            out.push(b[i] as char); // literal bytes are always printable ASCII
            i += 1;
        }
    }
    out
}

pub struct Row {
    pub from: String,
    pub to: String,
    pub input: String,
    pub output: String,
    pub threw: bool,
}

fn load() -> Vec<Row> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/golden.tsv");
    let data = std::fs::read_to_string(&path).expect("read golden.tsv");
    data.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let mut f = l.split('\t');
            let from = f.next().expect("from").to_string();
            let to = f.next().expect("to").to_string();
            let input = unescape(f.next().expect("input"));
            let output = unescape(f.next().expect("output"));
            let threw = f.next().expect("threw") == "1";
            Row { from, to, input, output, threw }
        })
        .collect()
}

#[test]
fn corpus_parses_and_is_sane() {
    let rows = load();
    assert_eq!(rows.len(), 11_492, "golden corpus size changed");
    // Clean Delehi corpus: no rows expect a throw.
    assert!(rows.iter().all(|r| !r.threw), "unexpected throw rows in clean corpus");
    // Sanity: a Delehi->Zvvnmod row has Mongolian (U+18xx) input and PUA (U+Exxx) Zvvnmod output.
    let dz = rows
        .iter()
        .find(|r| r.from == "Delehi" && r.to == "Zvvnmod")
        .expect("a Delehi->Zvvnmod row");
    assert!(dz.input.chars().any(|c| ('\u{1820}'..='\u{18AF}').contains(&c)));
    assert!(dz.output.chars().any(|c| ('\u{E000}'..='\u{F8FF}').contains(&c)));
}

fn escape(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_graphic() || c == ' ' {
                c.to_string()
            } else {
                format!("\\u{{{:04x}}}", c as u32)
            }
        })
        .collect()
}

// Encodings whose Rust port is complete — now all five, so this is the FULL matrix.
const IMPLEMENTED: [&str; 5] = ["Zvvnmod", "Z52", "Menk_Shape", "Delehi", "Menk_Letter"];

/// The hub spells the nirugu with ZVVNMOD's own code, E0E5, not Unicode's U+180A: `zvvnmod-utn57`
/// uses that code and every source agrees on it (Satsrag/mongol-convert#29). The historical
/// baseline dropped the nirugu outright in these 20 rows.
fn zvvnmod_rust_expected(row: &Row) -> Option<&'static str> {
    if row.from != "Delehi" {
        return None;
    }

    match (row.to.as_str(), row.input.as_str()) {
        ("Zvvnmod", "\u{1826}\u{180a}") => Some("\u{e000}\u{e008}\u{e006}\u{e0e5}"),
        ("Menk_Letter", "\u{1826}\u{180a}") => Some("\u{1826}\u{180a}"),
        ("Menk_Shape", "\u{1826}\u{180a}") => Some("\u{e271}\u{e291}\u{e27e}\u{e23e}"),
        ("Z52", "\u{1826}\u{180a}") => Some("\u{1865}\u{186d}\u{186c}\u{180a}"),

        ("Zvvnmod", "\u{180a}\u{1833}\u{1824}\u{182d}\u{1820}\u{1837}") =>
            Some("\u{e0e5}\u{e046}\u{e008}\u{e028}\u{e028}\u{e005}\u{e055}"),
        ("Menk_Letter", "\u{180a}\u{1833}\u{1824}\u{182d}\u{1820}\u{1837}") =>
            Some("\u{180a}\u{1833}\u{180b}\u{1823}\u{182d}\u{1820}\u{1837}"),
        ("Menk_Shape", "\u{180a}\u{1833}\u{1824}\u{182d}\u{1820}\u{1837}") =>
            Some("\u{e23e}\u{e30b}\u{e291}\u{e2d9}\u{e26c}\u{e325}"),
        ("Z52", "\u{180a}\u{1833}\u{1824}\u{182d}\u{1820}\u{1837}") =>
            Some("\u{180a}\u{1899}\u{186d}\u{1871}\u{1871}\u{186a}\u{189d}"),

        ("Zvvnmod", "\u{1832}\u{1820}\u{182a}\u{1824}\u{180a}\u{1833}\u{1824}\u{182d}\u{1820}\u{1822}") =>
            Some("\u{e042}\u{e005}\u{e083}\u{e0e5}\u{e046}\u{e008}\u{e028}\u{e028}\u{e005}\u{e00e}"),
        ("Menk_Letter", "\u{1832}\u{1820}\u{182a}\u{1824}\u{180a}\u{1833}\u{1824}\u{182d}\u{1820}\u{1822}") =>
            Some("\u{1832}\u{1820}\u{182a}\u{1823}\u{180a}\u{1833}\u{180b}\u{1823}\u{182d}\u{1820}\u{1822}"),
        ("Menk_Shape", "\u{1832}\u{1820}\u{182a}\u{1824}\u{180a}\u{1833}\u{1824}\u{182d}\u{1820}\u{1822}") =>
            Some("\u{e308}\u{e26c}\u{e2c2}\u{e28a}\u{e23e}\u{e30b}\u{e291}\u{e2d9}\u{e26c}\u{e27b}"),
        ("Z52", "\u{1832}\u{1820}\u{182a}\u{1824}\u{180a}\u{1833}\u{1824}\u{182d}\u{1820}\u{1822}") =>
            Some("\u{1898}\u{186a}\u{1874}\u{186d}\u{180a}\u{1899}\u{186d}\u{1871}\u{1871}\u{186a}\u{186b}"),

        ("Zvvnmod", "\u{1832}\u{1820}\u{182a}\u{1824}\u{180a}") =>
            Some("\u{e042}\u{e005}\u{e083}\u{e0e5}"),
        ("Menk_Letter", "\u{1832}\u{1820}\u{182a}\u{1824}\u{180a}") =>
            Some("\u{1832}\u{1820}\u{182a}\u{1823}\u{180a}"),
        ("Menk_Shape", "\u{1832}\u{1820}\u{182a}\u{1824}\u{180a}") =>
            Some("\u{e308}\u{e26c}\u{e2c2}\u{e28a}\u{e23e}"),
        ("Z52", "\u{1832}\u{1820}\u{182a}\u{1824}\u{180a}") =>
            Some("\u{1898}\u{186a}\u{1874}\u{186d}\u{180a}"),

        ("Zvvnmod", "* \u{1832}\u{1820}\u{182a}\u{1824}\u{180a}\u{180b}") =>
            Some("* \u{e042}\u{e005}\u{e083}\u{e0e5}\u{e140}"),
        ("Menk_Letter", "* \u{1832}\u{1820}\u{182a}\u{1824}\u{180a}\u{180b}") =>
            Some("* \u{1832}\u{1820}\u{182a}\u{1823}\u{180a}\u{180b}"),
        ("Menk_Shape", "* \u{1832}\u{1820}\u{182a}\u{1824}\u{180a}\u{180b}") =>
            Some("* \u{e308}\u{e26c}\u{e2c2}\u{e28a}\u{e23e}\u{180b}"),
        ("Z52", "* \u{1832}\u{1820}\u{182a}\u{1824}\u{180a}\u{180b}") =>
            Some("* \u{1898}\u{186a}\u{1874}\u{186d}\u{180a}\u{180b}"),
        _ => None,
    }
}

fn strict_z52_target_expected(row: &Row, base: &str) -> Option<String> {
    if row.to != "Z52" {
        return None;
    }

    let output: String = base
        .chars()
        .map(|character| match character {
            '\u{00b7}' => '\u{184f}',
            '\u{2048}' => '\u{1850}',
            '\u{2049}' => '\u{1851}',
            '!' => '\u{1852}',
            '?' => '\u{1853}',
            ';' => '\u{1854}',
            '(' => '\u{1855}',
            ')' => '\u{1856}',
            '\u{3008}' => '\u{1857}',
            '\u{3009}' => '\u{1858}',
            '\u{3014}' => '\u{1859}',
            '\u{3015}' => '\u{185a}',
            '\u{300a}' => '\u{185b}',
            '\u{300b}' => '\u{185c}',
            '\u{300e}' => '\u{185d}',
            '\u{300f}' => '\u{185e}',
            ',' => '\u{185f}',
            '\u{00d7}' => '\u{1860}',
            '\u{203b}' => '\u{1861}',
            '-' => '\u{1862}',
            '|' => '\u{1863}',
            _ => character,
        })
        .collect();
    (output != base).then_some(output)
}

/// Number of baseline rows where the hub's NNBSP suffix boundary replaces a flattened space.
const HUB_CONNECTOR_ROWS: usize = 125;

/// Suffix-boundary expectation transform over the historical baseline.
///
/// A detached suffix used to reach the ZVVNMOD hub as an ordinary space, indistinguishable from the
/// gap between two words. It is NNBSP now, so the distinction survives the hub and `zvvnmod-utn57`
/// can carry it to MVS and back. Rather than drop these rows, the baseline expectation is rewritten
/// for exactly that substitution: same length, and only a space in the baseline may become NNBSP.
/// It reaches letter targets too, because the historical baseline flattened the boundary on the way
/// through the hub and lost it from its own output as well. A dropped boundary, an extra one, or
/// any other character still fails, and the count of rows taking this path is pinned below.
fn hub_connector_expected(r: &Row, base: &str, got: &str) -> Option<String> {
    if !r.input.contains('\u{202f}') {
        return None;
    }
    let mut expected = String::with_capacity(base.len());
    let mut actual = got.chars();
    for b in base.chars() {
        let a = actual.next()?;
        expected.push(if b == ' ' && a == '\u{202f}' { '\u{202f}' } else { b });
    }
    if actual.next().is_some() {
        return None; // lengths differ: not this divergence
    }
    Some(expected)
}

/// The 18 Menksoft marks that take the punctuation gap before them, plus the middle dot, which
/// takes both.
const MENK_GAP_BEFORE: &[char] = &[
    '\u{e235}', '\u{e236}', '\u{e237}', '\u{e238}', '\u{e239}', '\u{e23c}', '\u{e23d}', '\u{e243}',
    '\u{e24e}', '\u{e24f}', '\u{e250}', '\u{e251}', '\u{e252}', '\u{e253}', '\u{e255}', '\u{e257}',
    '\u{e259}', '\u{e25b}', '\u{e25d}',
];

/// The 5 closing brackets that take it after them, plus `·`.
const MENK_GAP_AFTER: &[char] = &[
    '\u{e243}', '\u{e254}', '\u{e256}', '\u{e258}', '\u{e25a}', '\u{e25c}',
];

/// The 11 marks Z52 spells with its own code points that take the gap before them, plus the middle
/// dot. The 10 Mongolian marks Z52 passes through as Unicode already carry an 18.3-19.5 % em
/// bearing in `z52.otf` and are absent here.
const Z52_GAP_BEFORE: &[char] = &[
    '\u{184f}', '\u{1850}', '\u{1851}', '\u{1852}', '\u{1853}', '\u{1854}', '\u{1855}', '\u{1857}',
    '\u{1859}', '\u{185b}', '\u{185d}', '\u{185f}',
];

/// The 5 closing brackets Z52 spells with its own code points, plus the middle dot.
const Z52_GAP_AFTER: &[char] = &[
    '\u{184f}', '\u{1856}', '\u{1858}', '\u{185a}', '\u{185c}', '\u{185e}',
];

/// Baseline rows that differ only by the shape-encoding punctuation gap: every row whose target is
/// a shape encoding and whose text carries one of the marks that take it.
const PUNCTUATION_GAP_ROWS: usize = 1860;

/// Drop one gap-or-space sitting on the side a Menksoft mark takes.
///
/// Applied to both sides of the comparison, this is what "differs only by the punctuation gap"
/// means: anything else — a dropped mark, a changed letter, a space anywhere the marks do not
/// reach — survives and still has to match.
fn without_punctuation_gap(text: &str, to: &str) -> String {
    let (before, after, space) = match to {
        "Menk_Shape" => (MENK_GAP_BEFORE, MENK_GAP_AFTER, '\u{e263}'),
        "Z52" => (Z52_GAP_BEFORE, Z52_GAP_AFTER, '\u{202f}'),
        _ => return text.to_string(),
    };
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut index = 0;
    while index < chars.len() {
        let c = chars[index];
        if before.contains(&c) && out.last().is_some_and(|&p| p == space || p == ' ') {
            out.pop();
        }
        out.push(c);
        if after.contains(&c)
            && chars
                .get(index + 1)
                .is_some_and(|&n| n == space || n == ' ')
        {
            index += 1;
        }
        index += 1;
    }
    out.into_iter().collect()
}

/// Shape-punctuation gap expectation transform over the historical baseline.
///
/// Menksoft's punctuation glyphs carry no side bearing — every mark in `E234..=E261` measures
/// 0.0–0.7 % of an em on both sides in MenksoftQagan_shape.ttf — so a mark set straight after a
/// word sits on the last stroke's ink. The gap is written in with Menksoft's own `U+E263` for
/// MenkShape, and the narrow no-break space `U+202F` for Z52, whose 19.5 % em in `z52.otf` matches
/// the bearing that font gives its own Mongolian marks. The historical baseline was inconsistent
/// about this gap, writing `\u{180b}\u{e236}` for one comma and `\u{180b} \u{e236}` for the next
/// in the same line. Both readings normalize to the same text here.
fn punctuation_gap_expected(r: &Row, base: &str, got: &str) -> Option<String> {
    if !matches!(r.to.as_str(), "Menk_Shape" | "Z52") || got == base {
        return None;
    }
    (without_punctuation_gap(got, &r.to) == without_punctuation_gap(base, &r.to))
        .then(|| got.to_string())
}

#[test]
fn the_gap_normalizer_only_touches_the_gap() {
    let menk = |s: &str| without_punctuation_gap(s, "Menk_Shape");
    let z52 = |s: &str| without_punctuation_gap(s, "Z52");
    // A mark's own side is cleaned on both readings.
    assert_eq!(menk("\u{e2b5}\u{e263}\u{e236}"), "\u{e2b5}\u{e236}");
    assert_eq!(menk("\u{e2b5} \u{e236}"), "\u{e2b5}\u{e236}");
    assert_eq!(menk("\u{e254}\u{e263}\u{e2b5}"), "\u{e254}\u{e2b5}");
    assert_eq!(z52("\u{186b}\u{202f}\u{1852}"), "\u{186b}\u{1852}");
    assert_eq!(z52("\u{1856}\u{202f}\u{1867}"), "\u{1856}\u{1867}");
    // The side a mark does not take is left alone, and so is everything else.
    assert_eq!(menk("\u{e236} \u{e2b5}"), "\u{e236} \u{e2b5}");
    assert_eq!(menk("\u{e2b5} \u{e254}"), "\u{e2b5} \u{e254}");
    assert_eq!(
        menk("\u{e2b5} \u{e260} \u{e2b5}"),
        "\u{e2b5} \u{e260} \u{e2b5}"
    );
    assert_eq!(menk("a b"), "a b");
    // Z52 passes the Mongolian marks through as Unicode; they keep their spacing.
    assert_eq!(z52("\u{186b} \u{1802}"), "\u{186b} \u{1802}");
    // Neither table reaches into the other encoding's text.
    assert_eq!(z52("\u{e2b5}\u{e263}\u{e236}"), "\u{e2b5}\u{e263}\u{e236}");
    assert_eq!(menk("\u{186b}\u{202f}\u{1852}"), "\u{186b}\u{202f}\u{1852}");
}

#[test]
fn golden_regression_matrix() {
    let rows = load();
    let mut checked = 0usize;
    let mut zvvnmod_policy_rows = 0usize;
    let mut strict_z52_policy_rows = 0usize;
    let mut hub_connector_rows = 0usize;
    let mut punctuation_gap_rows = 0usize;
    for r in &rows {
        if !IMPLEMENTED.contains(&r.from.as_str()) || !IMPLEMENTED.contains(&r.to.as_str()) {
            continue;
        }
        assert!(!r.threw, "clean corpus should not throw");
        let from: mongol_convert::CodeType = r.from.parse().unwrap();
        let to: mongol_convert::CodeType = r.to.parse().unwrap();
        let got = mongol_convert::translate(from, to, &r.input).unwrap_or_else(|e| {
            panic!(
                "{} -> {} errored ({e}) on input {}",
                r.from,
                r.to,
                escape(&r.input)
            )
        });
        let base_expected = if let Some(expected) = zvvnmod_rust_expected(r) {
            zvvnmod_policy_rows += 1;
            expected
        } else {
            r.output.as_str()
        };
        let strict_z52_expected = strict_z52_target_expected(r, base_expected);
        if strict_z52_expected.is_some() {
            strict_z52_policy_rows += 1;
        }
        let expected = strict_z52_expected.as_deref().unwrap_or(base_expected);
        let gap_expected = punctuation_gap_expected(r, expected, &got);
        let expected = match &gap_expected {
            Some(e) => {
                punctuation_gap_rows += 1;
                e.as_str()
            }
            None => expected,
        };
        let connector_expected = hub_connector_expected(r, expected, &got);
        let expected = match &connector_expected {
            Some(e) if e.as_str() != expected => {
                hub_connector_rows += 1;
                e.as_str()
            }
            _ => expected,
        };
        assert_eq!(
            got,
            expected,
            "MISMATCH {} -> {}\n  input:    {}\n  expected: {}\n  got:      {}",
            r.from,
            r.to,
            escape(&r.input),
            escape(expected),
            escape(&got),
        );
        checked += 1;
    }
    // Every implemented row is checked; Rust policy rows are transformed exactly, never skipped.
    assert_eq!(checked, 11_492, "implemented-path row count changed");
    assert_eq!(zvvnmod_policy_rows, 20, "Zvvnmod policy corpus changed");
    assert_eq!(
        hub_connector_rows, HUB_CONNECTOR_ROWS,
        "the hub's NNBSP boundary spread to a different number of baseline rows"
    );
    assert_eq!(
        punctuation_gap_rows, PUNCTUATION_GAP_ROWS,
        "punctuation-gap rows changed: {punctuation_gap_rows} vs {PUNCTUATION_GAP_ROWS}"
    );
    assert_eq!(
        strict_z52_policy_rows, 729,
        "strict Z52 punctuation corpus changed"
    );
    eprintln!(
        "golden_regression_matrix: {checked} rows checked; \
         {zvvnmod_policy_rows} rows use explicit Zvvnmod nirugu expectations; \
         {strict_z52_policy_rows} rows use strict Z52 punctuation expectations"
    );
}
