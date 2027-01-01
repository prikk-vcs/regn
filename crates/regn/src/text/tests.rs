//! Tests of how a text from outside is shown.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    clippy::panic,
    clippy::unreachable,
    clippy::disallowed_methods
)]

use super::{quoted, quoted_whole};

// holds: SEC-4
#[test]
fn plain_text_stands_between_quotes() {
    assert_eq!(quoted("--frob"), "\"--frob\"");
    assert_eq!(quoted(""), "\"\"");
    assert_eq!(quoted("two words"), "\"two words\"");
    let printable: String = (' '..='~').filter(|c| !matches!(c, '"' | '\\')).collect();
    for part in printable.as_bytes().chunks(80) {
        let part = std::str::from_utf8(part).unwrap();
        assert_eq!(quoted(part), format!("\"{part}\""));
    }
}

// holds: SEC-4
#[test]
fn a_quote_and_a_backslash_are_marked() {
    assert_eq!(quoted("a\"b"), "\"a\\\"b\"");
    assert_eq!(quoted("a\\b"), "\"a\\\\b\"");
    // Six plain characters stay six plain characters, and cannot be taken for an escape.
    assert_eq!(quoted("\\u{1b}"), "\"\\\\u{1b}\"");
}

// holds: SEC-4
#[test]
fn each_hidden_character_is_written_as_an_escape() {
    let hidden = [
        ('\u{0000}', "\\u{0}"),
        ('\u{0009}', "\\u{9}"),
        ('\u{000A}', "\\u{a}"),
        ('\u{001B}', "\\u{1b}"),
        ('\u{001F}', "\\u{1f}"),
        ('\u{007F}', "\\u{7f}"),
        ('\u{0085}', "\\u{85}"),
        ('\u{009F}', "\\u{9f}"),
        ('\u{061C}', "\\u{61c}"),
        ('\u{200E}', "\\u{200e}"),
        ('\u{200F}', "\\u{200f}"),
        ('\u{202A}', "\\u{202a}"),
        ('\u{202E}', "\\u{202e}"),
        ('\u{2066}', "\\u{2066}"),
        ('\u{2069}', "\\u{2069}"),
        ('\u{2028}', "\\u{2028}"),
        ('\u{2029}', "\\u{2029}"),
        ('\u{FEFF}', "\\u{feff}"),
        ('\u{FFF9}', "\\u{fff9}"),
        ('\u{FFFB}', "\\u{fffb}"),
        ('\u{E0000}', "\\u{e0000}"),
        ('\u{E007F}', "\\u{e007f}"),
    ];
    for (character, escape) in hidden {
        assert_eq!(
            quoted(&format!("a{character}b")),
            format!("\"a{escape}b\""),
            "U+{:04X}",
            u32::from(character)
        );
    }
}

// holds: SEC-4
#[test]
fn every_character_outside_printable_ascii_is_written_as_an_escape() {
    // A zero width space, a soft hyphen, the joiners, letters of other scripts, and the
    // neighbours of what RFC 001 hid.
    let escaped = [
        ('\u{00A0}', "\\u{a0}"),
        ('\u{00AD}', "\\u{ad}"),
        ('\u{00E5}', "\\u{e5}"),
        ('\u{044F}', "\\u{44f}"),
        ('\u{061B}', "\\u{61b}"),
        ('\u{200B}', "\\u{200b}"),
        ('\u{200C}', "\\u{200c}"),
        ('\u{200D}', "\\u{200d}"),
        ('\u{2010}', "\\u{2010}"),
        ('\u{2065}', "\\u{2065}"),
        ('\u{96E8}', "\\u{96e8}"),
        ('\u{FF00}', "\\u{ff00}"),
        ('\u{E0080}', "\\u{e0080}"),
    ];
    for (character, escape) in escaped {
        assert_eq!(
            quoted(&format!("a{character}b")),
            format!("\"a{escape}b\""),
            "U+{:04X}",
            u32::from(character)
        );
    }
}

// holds: SEC-4
#[test]
fn a_path_is_shown_whole() {
    let long = "x".repeat(200);
    assert_eq!(quoted_whole(&long), format!("\"{long}\""));
    assert_eq!(
        quoted_whole("a\"\u{1b}\u{96e8}"),
        "\"a\\\"\\u{1b}\\u{96e8}\""
    );
}

// holds: SEC-4
#[test]
fn a_long_text_is_cut_after_eighty_characters() {
    let eighty = "x".repeat(80);
    assert_eq!(quoted(&eighty), format!("\"{eighty}\""));

    let eighty_one = "x".repeat(81);
    assert_eq!(quoted(&eighty_one), format!("\"{eighty}\"…"));

    // The count is of characters of the text, before any escape and whatever their size.
    let wide = "雨".repeat(81);
    assert_eq!(quoted(&wide), format!("\"{}\"…", "\\u{96e8}".repeat(80)));
    let escapes = "\u{1b}".repeat(81);
    assert_eq!(quoted(&escapes), format!("\"{}\"…", "\\u{1b}".repeat(80)));
}
