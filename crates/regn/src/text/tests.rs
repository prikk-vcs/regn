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

use super::quoted;

// holds: SEC-4
#[test]
fn plain_text_stands_between_quotes() {
    assert_eq!(quoted("--frob"), "\"--frob\"");
    assert_eq!(quoted(""), "\"\"");
    assert_eq!(quoted("two words"), "\"two words\"");
    assert_eq!(quoted("雨 regn"), "\"雨 regn\"");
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
fn the_neighbours_of_the_hidden_characters_are_shown() {
    let shown = [
        '\u{0020}',
        '\u{007E}',
        '\u{00A0}',
        '\u{061B}',
        '\u{061D}',
        '\u{200D}',
        '\u{2010}',
        '\u{2027}',
        '\u{202F}',
        '\u{2065}',
        '\u{206A}',
        '\u{FEFE}',
        '\u{FF00}',
        '\u{FFF8}',
        '\u{FFFC}',
        '\u{DFFFF}',
        '\u{E0080}',
    ];
    for character in shown {
        assert_eq!(
            quoted(&character.to_string()),
            format!("\"{character}\""),
            "U+{:04X}",
            u32::from(character)
        );
    }
}

// holds: SEC-4
#[test]
fn the_joiners_are_shown_as_they_are() {
    assert_eq!(quoted("a\u{200C}b\u{200D}c"), "\"a\u{200C}b\u{200D}c\"");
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
    assert_eq!(quoted(&wide), format!("\"{}\"…", "雨".repeat(80)));
    let escapes = "\u{1b}".repeat(81);
    assert_eq!(quoted(&escapes), format!("\"{}\"…", "\\u{1b}".repeat(80)));
}
