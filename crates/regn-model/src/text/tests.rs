//! Tests of the texts, and of the characters that no string may hold.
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

use super::{About, Link, Name, TextFault, no_string_may_hold};

/// The four rows of RFC 002, section 7.3, typed here a second time: each range with its first
/// and its last character.
const ROWS: [&[(u32, u32)]; 4] = [
    &[(0x0000, 0x001F), (0x007F, 0x007F), (0x0080, 0x009F)],
    &[
        (0x061C, 0x061C),
        (0x200E, 0x200F),
        (0x202A, 0x202E),
        (0x2066, 0x2069),
    ],
    &[(0x2028, 0x2029)],
    &[(0xFEFF, 0xFEFF), (0xFFF9, 0xFFFB), (0xE0000, 0xE007F)],
];

/// Says whether the rows above hold a code point.
fn in_the_rows(code: u32) -> bool {
    ROWS.iter().any(|row| {
        row.iter()
            .any(|(first, last)| (*first..=*last).contains(&code))
    })
}

// holds: SEC-4
#[test]
fn the_list_is_the_four_rows_and_nothing_else() {
    let mut refused = 0;
    for code in 0..=0x0010_FFFF {
        let Some(character) = char::from_u32(code) else {
            continue;
        };
        assert_eq!(
            no_string_may_hold(character),
            in_the_rows(code),
            "U+{code:04X}"
        );
        refused += usize::from(no_string_may_hold(character));
    }
    // 65 control characters, 12 of direction, 2 separators, and 1 + 3 + 128 of the last row.
    assert_eq!(refused, 65 + 12 + 2 + 132);
}

// holds: SEC-4
#[test]
fn the_character_next_to_each_end_of_each_range_is_accepted() {
    for code in [
        0x0020, 0x007E, 0x00A0, 0x061B, 0x061D, 0x200D, 0x2010, 0x2027, 0x202F, 0x2065, 0x206A,
        0xFEFE, 0xFF00, 0xFFF8, 0xFFFC, 0xDFFFF, 0xE0080,
    ] {
        assert!(
            !no_string_may_hold(char::from_u32(code).unwrap()),
            "U+{code:04X}"
        );
    }
}

// holds: SEC-4
#[test]
fn the_joiners_and_the_characters_that_show_nothing_are_accepted() {
    for character in [
        '\u{200C}', '\u{200D}', '\u{200B}', '\u{00AD}', '\u{2060}', '\u{FE0F}', '\u{3164}',
    ] {
        assert!(!no_string_may_hold(character), "{character:?}");
        assert!(
            Name::new(&format!("a{character}b")).is_ok(),
            "{character:?}"
        );
    }
}

// holds: SEC-4
#[test]
fn a_name_and_an_about_refuse_one_character_of_each_row() {
    for character in [
        '\u{0000}',
        '\n',
        '\t',
        '\u{001B}',
        '\u{007F}',
        '\u{0085}',
        '\u{202E}',
        '\u{2066}',
        '\u{2028}',
        '\u{FEFF}',
        '\u{E0041}',
    ] {
        let text = format!("a{character}b");
        assert_eq!(
            Name::new(&text),
            Err(TextFault::HoldsARefusedCharacter),
            "{character:?}"
        );
        assert_eq!(
            About::new(&text),
            Err(TextFault::HoldsARefusedCharacter),
            "{character:?}"
        );
    }
    // A character that cannot be seen is named before a length.
    assert_eq!(
        Name::new("\u{202E}"),
        Err(TextFault::HoldsARefusedCharacter)
    );
    assert_eq!(
        Name::new(&format!("{}\u{202E}", "x".repeat(200))),
        Err(TextFault::HoldsARefusedCharacter)
    );
    assert_eq!(
        About::new(&format!("{}\n", "x".repeat(600))),
        Err(TextFault::HoldsARefusedCharacter)
    );
}

// holds: CAP-1
#[test]
fn a_name_has_one_to_one_hundred_and_twenty_eight_bytes() {
    assert_eq!(
        Name::new("Example project").unwrap().to_string(),
        "Example project"
    );
    assert_eq!(Name::new("x").unwrap().to_string(), "x");
    assert!(Name::new(&"x".repeat(128)).is_ok());
    assert_eq!(Name::new(""), Err(TextFault::Empty));
    assert_eq!(Name::new(&"x".repeat(129)), Err(TextFault::TooLong));
    // The bound counts bytes, not characters.
    assert_eq!("é".repeat(64).len(), 128);
    assert!(Name::new(&"é".repeat(64)).is_ok());
    assert_eq!(format!("{}x", "é".repeat(64)).len(), 129);
    assert_eq!(
        Name::new(&format!("{}x", "é".repeat(64))),
        Err(TextFault::TooLong)
    );
    assert_eq!(Name::new(&"雨".repeat(43)), Err(TextFault::TooLong));
    // A text is kept as it is: nothing is trimmed and nothing is changed.
    assert_eq!(Name::new(" 雨 é ").unwrap().to_string(), " 雨 é ");
}

// holds: CAP-1
#[test]
fn an_about_has_one_to_five_hundred_and_twelve_bytes() {
    assert_eq!(
        About::new("The storage design.").unwrap().to_string(),
        "The storage design."
    );
    assert!(About::new("x").is_ok());
    assert!(About::new(&"x".repeat(129)).is_ok());
    assert!(About::new(&"x".repeat(512)).is_ok());
    assert_eq!(About::new(""), Err(TextFault::Empty));
    assert_eq!(About::new(&"x".repeat(513)), Err(TextFault::TooLong));
    assert!(About::new(&"é".repeat(256)).is_ok());
    assert_eq!(
        About::new(&format!("{}x", "é".repeat(256))),
        Err(TextFault::TooLong)
    );
}

// holds: CAP-1
#[test]
fn a_link_begins_with_https_and_holds_printable_ascii_only() {
    for text in [
        "https://a",
        "https://example.org/a?b=c#d",
        "https://!",
        "https://~",
        "https:///",
    ] {
        assert_eq!(Link::new(text).unwrap().to_string(), text);
    }
    let longest = format!("https://{}", "a".repeat(504));
    assert_eq!(longest.len(), 512);
    assert!(Link::new(&longest).is_some());
    assert!(Link::new(&format!("{longest}a")).is_none());
    for text in [
        "https://",
        "",
        "https:/",
        "http://a",
        "HTTPS://a",
        "Https://a",
        " https://a",
        "https://a b",
        "https://a ",
        "https://a\n",
        "https://a\t",
        "https://a\u{007F}",
        "https://é",
        "https://a\u{00A0}",
        "https://a\u{200B}",
        "ftp://a",
        "javascript:alert(1)",
        "//a",
    ] {
        assert!(Link::new(text).is_none(), "{text:?}");
    }
}
