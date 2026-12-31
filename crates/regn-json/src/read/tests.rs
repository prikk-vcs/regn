//! Tests of the reader.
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

use super::{Fault, KindOfFault, Options, read};
use crate::{Node, Place, Value};

/// Refuses no character.
fn none(_: char) -> bool {
    false
}

/// A caller's list for these tests: the control characters, and one character that changes
/// the direction of text.
fn listed(character: char) -> bool {
    matches!(character, '\u{0000}'..='\u{001F}' | '\u{202E}')
}

/// Ordinary JSON, within the bounds of a statement file.
const ORDINARY: Options = Options {
    whole_text_is_an_object: false,
    only_text_values: false,
    only_the_two_escapes: false,
    keys_of_regns_shape: false,
    refused: none,
    deepest_level: 8,
    most_members_of_an_array: 64,
    most_bytes_of_a_string: 1024,
};

/// Everything narrowed, as a statement file is read.
const STRICT: Options = Options {
    whole_text_is_an_object: true,
    only_text_values: true,
    only_the_two_escapes: true,
    keys_of_regns_shape: true,
    refused: listed,
    deepest_level: 8,
    most_members_of_an_array: 64,
    most_bytes_of_a_string: 1024,
};

/// The fault of a text, as its kind, line, column and offset.
fn fault(text: &str, options: &Options) -> (KindOfFault, usize, usize, usize) {
    let Fault { kind, place } = read(text, options).unwrap_err();
    (kind, place.line, place.column, place.offset)
}

/// The string that a text of ordinary JSON is.
fn string(text: &str) -> String {
    match read(text, &ORDINARY).unwrap().value {
        Value::String(string) => string,
        other => panic!("not a string: {other:?}"),
    }
}

/// An object in an object, `levels` deep, with an empty object innermost.
fn nested_objects(levels: usize) -> String {
    format!(
        "{}{{}}{}",
        "{\"a\":".repeat(levels - 1),
        "}".repeat(levels - 1)
    )
}

/// An object with one array of `members` strings.
fn an_array_of(members: usize) -> String {
    format!("{{\"a\":[{}]}}", vec!["\"x\""; members].join(","))
}

// holds: SEC-4
#[test]
fn a_text_that_is_not_an_object_is_named_at_its_first_character() {
    assert_eq!(fault("[]", &STRICT), (KindOfFault::NotAnObject, 1, 1, 0));
    assert_eq!(fault("\"a\"", &STRICT), (KindOfFault::NotAnObject, 1, 1, 0));
    assert_eq!(fault(" \n x", &STRICT), (KindOfFault::NotAnObject, 2, 2, 3));
    // A number at the start breaks two rules at one byte: the higher one is named.
    assert_eq!(fault("1", &STRICT), (KindOfFault::NotAnObject, 1, 1, 0));
}

// holds: SEC-4
#[test]
fn text_after_the_end_is_named_at_its_first_character() {
    assert_eq!(
        fault("{} x", &STRICT),
        (KindOfFault::TextAfterTheEnd, 1, 4, 3)
    );
    assert_eq!(
        fault("{}{}", &STRICT),
        (KindOfFault::TextAfterTheEnd, 1, 3, 2)
    );
    assert_eq!(
        fault("{}\n\n,", &STRICT),
        (KindOfFault::TextAfterTheEnd, 3, 1, 4)
    );
    assert_eq!(
        fault("1 2", &ORDINARY),
        (KindOfFault::TextAfterTheEnd, 1, 3, 2)
    );
    assert!(read("{} \t\r\n", &STRICT).is_ok());
}

// holds: SEC-4
#[test]
fn a_value_that_is_not_allowed_is_named_at_its_first_byte() {
    for text in [
        "{\"a\":1}",
        "{\"a\":-}",
        "{\"a\":true}",
        "{\"a\":tru}",
        "{\"a\":false}",
        "{\"a\":null}",
        "{\"a\":nul",
        "{\"a\":0x",
    ] {
        assert_eq!(
            fault(text, &STRICT),
            (KindOfFault::ValueNotAllowed, 1, 6, 5),
            "{text}"
        );
    }
    assert_eq!(
        fault("{\"a\":[\"x\",7]}", &STRICT),
        (KindOfFault::ValueNotAllowed, 1, 11, 10)
    );
}

// holds: SEC-4
#[test]
fn a_key_twice_is_named_at_the_closing_quote_of_the_second() {
    assert_eq!(
        fault("{\"a\":\"b\",\"a\":\"c\"}", &STRICT),
        (KindOfFault::KeyTwice, 1, 12, 11)
    );
    assert_eq!(
        fault("{\"b\":{\"a\":\"x\",\"a\":\"y\"}}", &STRICT),
        (KindOfFault::KeyTwice, 1, 17, 16)
    );
    assert_eq!(
        fault("{\"a\":1,\"a\":2}", &ORDINARY),
        (KindOfFault::KeyTwice, 1, 10, 9)
    );
    // Keys are compared as the texts that they stand for.
    assert_eq!(
        fault("{\"a\":1,\"\\u0061\":2}", &ORDINARY),
        (KindOfFault::KeyTwice, 1, 15, 14)
    );
    assert_eq!(
        fault("{\"a/\":1,\"a\\/\":2}", &ORDINARY),
        (KindOfFault::KeyTwice, 1, 13, 12)
    );
}

// holds: SEC-4
#[test]
fn the_same_key_in_two_objects_is_no_fault() {
    assert!(read("{\"a\":{\"a\":\"x\"},\"b\":{\"a\":\"y\"}}", &STRICT).is_ok());
    assert!(read("[{\"a\":1},{\"a\":2}]", &ORDINARY).is_ok());
    // In ordinary JSON, keys that differ in their case or by a space are two keys.
    assert!(read("{\"a\":1,\"A\":2,\"a \":3}", &ORDINARY).is_ok());
}

// holds: SEC-4
#[test]
fn a_key_of_another_shape_is_named_where_the_shape_breaks() {
    assert_eq!(
        fault("{\"A\":\"b\"}", &STRICT),
        (KindOfFault::KeyShape, 1, 3, 2)
    );
    assert_eq!(
        fault("{\"1a\":\"b\"}", &STRICT),
        (KindOfFault::KeyShape, 1, 3, 2)
    );
    assert_eq!(
        fault("{\"_a\":\"b\"}", &STRICT),
        (KindOfFault::KeyShape, 1, 3, 2)
    );
    assert_eq!(
        fault("{\"a-b\":\"c\"}", &STRICT),
        (KindOfFault::KeyShape, 1, 4, 3)
    );
    assert_eq!(
        fault("{\"a b\":\"c\"}", &STRICT),
        (KindOfFault::KeyShape, 1, 4, 3)
    );
    assert_eq!(
        fault("{\"aé\":\"c\"}", &STRICT),
        (KindOfFault::KeyShape, 1, 4, 3)
    );
    // An empty key is known at its closing quote.
    assert_eq!(
        fault("{\"\":\"b\"}", &STRICT),
        (KindOfFault::KeyShape, 1, 3, 2)
    );
    assert!(read("{\"a\":\"b\",\"public_key\":\"c\",\"a1_\":\"d\"}", &STRICT).is_ok());
    assert!(read("{\"A b\":1,\"\":2}", &ORDINARY).is_ok());
}

// holds: SEC-4
#[test]
fn an_escape_that_is_not_allowed_is_named_after_its_backslash() {
    for escape in ["n", "t", "/", "b", "f", "r", "u0041", "x"] {
        let text = format!("{{\"a\":\"\\{escape}\"}}");
        assert_eq!(
            fault(&text, &STRICT),
            (KindOfFault::EscapeNotAllowed, 1, 8, 7),
            "{text}"
        );
    }
    assert_eq!(string("\"\\\"\\\\\""), "\"\\");
    match read("{\"a\":\"\\\"\\\\\"}", &STRICT).unwrap().value {
        Value::Object(members) => {
            assert!(
                members[0]
                    .value
                    .value
                    .holds_the_same_as(&Value::String("\"\\".to_owned()))
            )
        }
        other => panic!("not an object: {other:?}"),
    }
}

// holds: SEC-4
#[test]
fn a_character_that_the_caller_refuses_is_named_where_it_stands() {
    assert_eq!(
        fault("{\"a\":\"x\u{202E}\"}", &STRICT),
        (KindOfFault::RefusedCharacter, 1, 8, 7)
    );
    assert_eq!(
        fault("{\"a\":\"x\ty\"}", &STRICT),
        (KindOfFault::RefusedCharacter, 1, 8, 7)
    );
    assert_eq!(
        fault("{\"a\":\"é\n\"}", &STRICT),
        (KindOfFault::RefusedCharacter, 1, 9, 8)
    );
    // Through an escape, a string holds the character as well: the place is the escape's end.
    let ordinary_with_a_list = Options {
        refused: listed,
        ..ORDINARY
    };
    assert_eq!(
        fault("\"\\u202e\"", &ordinary_with_a_list),
        (KindOfFault::RefusedCharacter, 1, 7, 6)
    );
    assert_eq!(
        fault("\"\\n\"", &ordinary_with_a_list),
        (KindOfFault::RefusedCharacter, 1, 3, 2)
    );
    // Where the caller does not name a raw control character, it is a fault of the syntax.
    assert_eq!(fault("\"x\ty\"", &ORDINARY), (KindOfFault::Syntax, 1, 3, 2));
    assert_eq!(string("\"x\u{202E}y\""), "x\u{202E}y");
}

// holds: SEC-4
#[test]
fn a_character_that_the_caller_refuses_is_refused_in_a_key() {
    // A caller that does not ask for keys of regn's shape and has a list of its own: the list
    // holds for a key as for a string, as the character itself and through an escape.
    let ordinary_with_a_list = Options {
        refused: listed,
        ..ORDINARY
    };
    assert_eq!(
        fault("{\"x\u{202E}\":\"a\"}", &ordinary_with_a_list),
        (KindOfFault::RefusedCharacter, 1, 4, 3)
    );
    assert_eq!(
        fault("{\"\\u202e\":\"a\"}", &ordinary_with_a_list),
        (KindOfFault::RefusedCharacter, 1, 8, 7)
    );
    // Without the list, the same key is read.
    assert!(read("{\"x\u{202E}\":\"a\"}", &ORDINARY).is_ok());
}

// holds: SEC-4
#[test]
fn the_ninth_level_is_named_where_it_opens() {
    assert!(read(&nested_objects(8), &STRICT).is_ok());
    let nine = nested_objects(9);
    assert_eq!(fault(&nine, &STRICT), (KindOfFault::TooDeep, 1, 41, 40));
    assert_eq!(nine.as_bytes()[40], b'{');
    // An array is a level as an object is.
    assert!(read("{\"a\":[[[[[[[\"x\"]]]]]]]}", &STRICT).is_ok());
    assert_eq!(
        fault("{\"a\":[[[[[[[[\"x\"]]]]]]]]}", &STRICT),
        (KindOfFault::TooDeep, 1, 13, 12)
    );
    // A string is no level: it may stand at the deepest one.
    assert!(read("[[[[[[[[\"x\"]]]]]]]]", &ORDINARY).is_ok());
    assert_eq!(
        fault("[[[[[[[[[\"x\"]]]]]]]]]", &ORDINARY),
        (KindOfFault::TooDeep, 1, 9, 8)
    );
}

// holds: SEC-4
#[test]
fn a_text_of_ten_thousand_openings_ends_at_the_bound() {
    assert_eq!(
        fault(&"[".repeat(10_000), &ORDINARY),
        (KindOfFault::TooDeep, 1, 9, 8)
    );
    assert_eq!(
        fault(&"{\"a\":".repeat(10_000), &ORDINARY),
        (KindOfFault::TooDeep, 1, 41, 40)
    );
    assert_eq!(
        fault(&"{\"a\":".repeat(10_000), &STRICT),
        (KindOfFault::TooDeep, 1, 41, 40)
    );
}

// holds: SEC-4
#[test]
fn the_sixty_fifth_member_is_named_at_its_first_byte() {
    assert!(read(&an_array_of(64), &STRICT).is_ok());
    let text = an_array_of(65);
    // `{"a":[` is six bytes, and each of the 64 members before it takes four.
    assert_eq!(fault(&text, &STRICT), (KindOfFault::TooMany, 1, 263, 262));
    assert_eq!(&text[262..265], "\"x\"");
    // White space before the member is not the member.
    let spaced = text.replacen(",\"x\"]", ",\n  \"x\"]", 1);
    assert_eq!(fault(&spaced, &STRICT), (KindOfFault::TooMany, 2, 3, 265));
    // A comma after the last permitted member, with no member behind it, is the syntax's.
    let comma = an_array_of(64).replace("]}", ",]}");
    assert_eq!(fault(&comma, &STRICT).0, KindOfFault::Syntax);
}

// holds: SEC-4
#[test]
fn a_string_is_named_at_the_character_that_makes_it_too_long() {
    let fits = format!("{{\"a\":\"{}\"}}", "x".repeat(1024));
    assert!(read(&fits, &STRICT).is_ok());
    let beyond = format!("{{\"a\":\"{}\"}}", "x".repeat(1025));
    assert_eq!(
        fault(&beyond, &STRICT),
        (KindOfFault::TooLong, 1, 1031, 1030)
    );
    // The bound counts bytes of the text, not characters.
    let two_bytes = format!("{{\"a\":\"{}é\"}}", "x".repeat(1022));
    assert!(read(&two_bytes, &STRICT).is_ok());
    let split = format!("{{\"a\":\"{}é\"}}", "x".repeat(1023));
    assert_eq!(
        fault(&split, &STRICT),
        (KindOfFault::TooLong, 1, 1030, 1029)
    );
    // An escape counts as the one character that it stands for, and is named at its end.
    let escaped = format!("{{\"a\":\"{}\\\\\"}}", "x".repeat(1023));
    assert!(read(&escaped, &STRICT).is_ok());
    let escaped_beyond = format!("{{\"a\":\"{}\\\\\"}}", "x".repeat(1024));
    assert_eq!(
        fault(&escaped_beyond, &STRICT),
        (KindOfFault::TooLong, 1, 1032, 1031)
    );
    // A key is bound as a string is.
    let key = format!("{{\"{}\":\"b\"}}", "k".repeat(1025));
    assert_eq!(fault(&key, &STRICT), (KindOfFault::TooLong, 1, 1027, 1026));
}

// holds: SEC-4
#[test]
fn anything_else_is_a_fault_of_the_syntax() {
    assert_eq!(fault("", &STRICT), (KindOfFault::Syntax, 1, 1, 0));
    assert_eq!(fault("  \n\t", &STRICT), (KindOfFault::Syntax, 2, 2, 4));
    assert_eq!(fault("{", &STRICT), (KindOfFault::Syntax, 1, 2, 1));
    assert_eq!(fault("{\"a\"", &STRICT), (KindOfFault::Syntax, 1, 5, 4));
    assert_eq!(
        fault("{\"a\" \"b\"}", &STRICT),
        (KindOfFault::Syntax, 1, 6, 5)
    );
    assert_eq!(fault("{\"a\":", &STRICT), (KindOfFault::Syntax, 1, 6, 5));
    assert_eq!(fault("{\"a\":\"b", &STRICT), (KindOfFault::Syntax, 1, 8, 7));
    assert_eq!(
        fault("{\"a\":\"b\"", &STRICT),
        (KindOfFault::Syntax, 1, 9, 8)
    );
    assert_eq!(
        fault("{\"a\":\"b\" \"c\":\"d\"}", &STRICT),
        (KindOfFault::Syntax, 1, 10, 9)
    );
    assert_eq!(
        fault("{\"a\":\"b\",}", &STRICT),
        (KindOfFault::Syntax, 1, 10, 9)
    );
    assert_eq!(fault("{a:\"b\"}", &STRICT), (KindOfFault::Syntax, 1, 2, 1));
    assert_eq!(
        fault("{\"a\":\"b\";}", &STRICT),
        (KindOfFault::Syntax, 1, 9, 8)
    );
    assert_eq!(
        fault("{\"a\":[\"b\" \"c\"]}", &STRICT),
        (KindOfFault::Syntax, 1, 11, 10)
    );
    assert_eq!(
        fault("{\"a\":[,]}", &STRICT),
        (KindOfFault::Syntax, 1, 7, 6)
    );
    assert_eq!(
        fault("{\"a\":\"\\", &STRICT),
        (KindOfFault::Syntax, 1, 8, 7)
    );
    assert_eq!(fault("{\"a\":x}", &STRICT), (KindOfFault::Syntax, 1, 6, 5));
    // A comment, a single quote and a byte order mark are no JSON.
    assert_eq!(fault("{/**/}", &STRICT).0, KindOfFault::Syntax);
    assert_eq!(fault("{'a':'b'}", &STRICT).0, KindOfFault::Syntax);
    assert_eq!(
        fault("\u{FEFF}{}", &ORDINARY),
        (KindOfFault::Syntax, 1, 1, 0)
    );
    // Only four characters are white space.
    assert_eq!(fault("{\u{00A0}}", &STRICT).0, KindOfFault::Syntax);
    assert_eq!(fault("{\u{000C}}", &STRICT).0, KindOfFault::Syntax);
}

// holds: SEC-4
#[test]
fn a_place_counts_lines_by_line_feeds_and_columns_in_bytes() {
    assert_eq!(
        fault("{\n\"a\":\"é\",\n\"b\":1}", &STRICT),
        (KindOfFault::ValueNotAllowed, 3, 5, 16)
    );
    assert_eq!(
        fault("{\"a\":\"é\",\"a\":\"x\"}", &STRICT),
        (KindOfFault::KeyTwice, 1, 13, 12)
    );
    assert_eq!(
        fault("{\r\n\"a\":\r\n1}", &STRICT),
        (KindOfFault::ValueNotAllowed, 3, 1, 9)
    );
    assert_eq!(
        fault("{\"a\":\"雨😀\",\"b\":1}", &STRICT),
        (KindOfFault::ValueNotAllowed, 1, 20, 19)
    );
}

// holds: SEC-4
#[test]
fn a_value_knows_where_it_begins() {
    let Node { place, value } = read(" {\"a\":\n [\"x\", \"y\"]}", &STRICT).unwrap();
    assert_eq!(
        place,
        Place {
            line: 1,
            column: 2,
            offset: 1
        }
    );
    let Value::Object(members) = value else {
        panic!("not an object")
    };
    assert_eq!(members[0].key, "a");
    assert_eq!(
        members[0].key_place,
        Place {
            line: 1,
            column: 3,
            offset: 2
        }
    );
    assert_eq!(
        members[0].value.place,
        Place {
            line: 2,
            column: 2,
            offset: 8
        }
    );
    let Value::Array(strings) = &members[0].value.value else {
        panic!("not an array")
    };
    assert_eq!(
        strings[1].place,
        Place {
            line: 2,
            column: 8,
            offset: 14
        }
    );
    assert!(
        strings[1]
            .value
            .holds_the_same_as(&Value::String("y".to_owned()))
    );
}

// holds: SEC-4
#[test]
fn of_two_faults_at_one_place_the_higher_is_named() {
    // A number as the 65th member: a value that is not allowed, before one member too many.
    let number = an_array_of(64).replace("]}", ",7]}");
    assert_eq!(
        fault(&number, &STRICT),
        (KindOfFault::ValueNotAllowed, 1, 263, 262)
    );
    // A ninth level as the 65th member: too deep, before too many.
    // Seven objects, and the array as the eighth level: its 65th member would open the ninth.
    let deep = format!(
        "{}[{},[]]{}",
        "{\"a\":".repeat(7),
        vec!["\"x\""; 64].join(","),
        "}".repeat(7)
    );
    assert!(read(&deep.replace(",[]]", "]"), &STRICT).is_ok());
    assert_eq!(fault(&deep, &STRICT), (KindOfFault::TooDeep, 1, 293, 292));
    assert_eq!(&deep[292..294], "[]");
    // A refused character as the 1,025th byte: refused, before too long.
    let hidden = format!("{{\"a\":\"{}\u{202E}\"}}", "x".repeat(1024));
    assert_eq!(
        fault(&hidden, &STRICT),
        (KindOfFault::RefusedCharacter, 1, 1031, 1030)
    );
    // A refused character in a key: the shape of the key, before the character.
    assert_eq!(
        fault("{\"a\u{202E}\":\"b\"}", &STRICT),
        (KindOfFault::KeyShape, 1, 4, 3)
    );
    // A backslash in a key: the shape of the key, before the escape.
    assert_eq!(
        fault("{\"a\\n\":\"b\"}", &STRICT),
        (KindOfFault::KeyShape, 1, 4, 3)
    );
    // A refused character after a backslash: the escape, before the character.
    assert_eq!(
        fault("{\"a\":\"\\\u{202E}\"}", &STRICT),
        (KindOfFault::EscapeNotAllowed, 1, 8, 7)
    );
    // An escape that is not allowed as the 1,025th byte: the escape, before too long.
    let escape = format!("{{\"a\":\"{}\\n\"}}", "x".repeat(1024));
    assert_eq!(
        fault(&escape, &STRICT),
        (KindOfFault::EscapeNotAllowed, 1, 1032, 1031)
    );
    // A fault of the syntax comes last: a refused character where a digit must stand.
    let ordinary_with_a_list = Options {
        refused: listed,
        ..ORDINARY
    };
    assert_eq!(
        fault("\"\\u00\u{202E}\"", &ordinary_with_a_list),
        (KindOfFault::RefusedCharacter, 1, 6, 5)
    );
    assert_eq!(
        fault("\"\\ud83d\u{202E}\"", &ordinary_with_a_list),
        (KindOfFault::RefusedCharacter, 1, 8, 7)
    );
}

// holds: CAP-4
#[test]
fn ordinary_json_is_read_in_full() {
    assert_eq!(
        string("\"\\\"\\\\\\/\\b\\f\\n\\r\\t\""),
        "\"\\/\u{8}\u{c}\n\r\t"
    );
    assert_eq!(string("\"\\u00e9\\u00E9\\u96E8\""), "éé雨");
    assert_eq!(string("\"\\ud83d\\ude00\""), "😀");
    assert_eq!(string("\"\\uD83D\\uDE00\""), "😀");
    assert_eq!(string("\"é雨😀\""), "é雨😀");
    for (text, value) in [
        ("true", Value::True),
        (" false ", Value::False),
        ("null", Value::Null),
        ("{}", Value::Object(Vec::new())),
        ("[ ]", Value::Array(Vec::new())),
    ] {
        assert!(
            read(text, &ORDINARY)
                .unwrap()
                .value
                .holds_the_same_as(&value),
            "{text}"
        );
    }
    // The ends of the ranges of a pair, and the characters next to them.
    assert_eq!(string("\"\\ud800\\udc00\""), "\u{10000}");
    assert_eq!(string("\"\\udbff\\udfff\""), "\u{10FFFF}");
    assert_eq!(string("\"\\ud7ff\\ue000\""), "\u{D7FF}\u{E000}");
    // U+0020 is the first character that stands in a string as itself.
    assert_eq!(string("\" \""), " ");
    assert_eq!(
        fault("\"\u{001F}\"", &ORDINARY),
        (KindOfFault::Syntax, 1, 2, 1)
    );
    assert_eq!(
        fault("\"\u{0000}\"", &ORDINARY),
        (KindOfFault::Syntax, 1, 2, 1)
    );
    let Value::Array(members) = read("[1, -2.5e+3, \"x\", true, null, {\"a\": []}]", &ORDINARY)
        .unwrap()
        .value
    else {
        panic!("not an array")
    };
    assert_eq!(members.len(), 6);
}

// holds: CAP-4
#[test]
fn a_number_is_kept_as_it_is_spelled() {
    for spelling in [
        "0",
        "-0",
        "7",
        "-12",
        "1.5",
        "0.0",
        "1e5",
        "1E+5",
        "12.50e-10",
    ] {
        let Value::Number(number) = read(spelling, &ORDINARY).unwrap().value else {
            panic!("not a number")
        };
        assert_eq!(number.spelling(), spelling);
    }
    // 1.0 and 1 are two spellings, and stay two.
    let one = read("1", &ORDINARY).unwrap().value;
    assert!(
        !read("1.0", &ORDINARY)
            .unwrap()
            .value
            .holds_the_same_as(&one)
    );
    // A number ends where its spelling ends: what follows is text after the end.
    assert_eq!(
        fault("01", &ORDINARY),
        (KindOfFault::TextAfterTheEnd, 1, 2, 1)
    );
    assert_eq!(fault("[01]", &ORDINARY), (KindOfFault::Syntax, 1, 3, 2));
}

// holds: SEC-4
#[test]
fn what_json_does_not_allow_is_refused_in_ordinary_json() {
    for text in [
        "-",
        "+1",
        "01",
        "1.",
        ".5",
        "1.e5",
        "1e",
        "1e+",
        "0x10",
        "NaN",
        "Infinity",
        "tru",
        "True",
        "nul",
        "falsey",
        "\"\\x\"",
        "\"\\u12\"",
        "\"\\u12g4\"",
        "\"a",
        "'a'",
        "[1,]",
        "{\"a\":1,}",
        "[1 2]",
        "{\"a\" 1}",
        "{1:2}",
    ] {
        assert!(read(text, &ORDINARY).is_err(), "{text}");
    }
    assert_eq!(fault("-", &ORDINARY), (KindOfFault::Syntax, 1, 2, 1));
    assert_eq!(fault("1.", &ORDINARY), (KindOfFault::Syntax, 1, 3, 2));
    assert_eq!(fault("1e+", &ORDINARY), (KindOfFault::Syntax, 1, 4, 3));
    assert_eq!(fault("tru", &ORDINARY), (KindOfFault::Syntax, 1, 4, 3));
    assert_eq!(fault("trux", &ORDINARY), (KindOfFault::Syntax, 1, 4, 3));
    assert_eq!(fault("\"\\x\"", &ORDINARY), (KindOfFault::Syntax, 1, 3, 2));
    assert_eq!(
        fault("\"\\u12g4\"", &ORDINARY),
        (KindOfFault::Syntax, 1, 6, 5)
    );
}

// holds: SEC-4
#[test]
fn a_half_of_a_pair_that_stands_alone_is_refused() {
    // The first half, and then no second half.
    assert_eq!(
        fault("\"\\ud83d\"", &ORDINARY),
        (KindOfFault::Syntax, 1, 8, 7)
    );
    assert_eq!(
        fault("\"\\ud83dx\"", &ORDINARY),
        (KindOfFault::Syntax, 1, 8, 7)
    );
    assert_eq!(
        fault("\"\\ud83d\\n\"", &ORDINARY),
        (KindOfFault::Syntax, 1, 9, 8)
    );
    assert_eq!(
        fault("\"\\ud83d\\u0041\"", &ORDINARY),
        (KindOfFault::Syntax, 1, 13, 12)
    );
    assert_eq!(
        fault("\"\\ud83d\\ud83d\"", &ORDINARY),
        (KindOfFault::Syntax, 1, 13, 12)
    );
    assert_eq!(
        fault("\"\\ud83d", &ORDINARY),
        (KindOfFault::Syntax, 1, 8, 7)
    );
    // The second half, with no first half before it.
    assert_eq!(
        fault("\"\\ude00\"", &ORDINARY),
        (KindOfFault::Syntax, 1, 7, 6)
    );
}

// holds: SEC-4
#[test]
fn a_character_is_one_place() {
    // Six bytes stand before the string's text, so its 1,024th byte is at offset 1029. A
    // character of several bytes that begins there crosses the bound, and is named where it
    // begins.
    let crossing = format!("{{\"a\":\"{}雨\"}}", "x".repeat(1023));
    assert_eq!(
        fault(&crossing, &STRICT),
        (KindOfFault::TooLong, 1, 1030, 1029)
    );
    // Where that character is one that the caller refuses, the higher row is named there.
    let refused = format!("{{\"a\":\"{}\u{202E}\"}}", "x".repeat(1023));
    assert_eq!(
        fault(&refused, &STRICT),
        (KindOfFault::RefusedCharacter, 1, 1030, 1029)
    );
    // Within the bound it is refused as well, and a character of the same length that the
    // caller does not refuse is read.
    let within = format!("{{\"a\":\"{}\u{202E}\"}}", "x".repeat(1021));
    assert_eq!(
        fault(&within, &STRICT),
        (KindOfFault::RefusedCharacter, 1, 1028, 1027)
    );
    let read_whole = format!("{{\"a\":\"{}\u{200B}\"}}", "x".repeat(1021));
    assert!(read(&read_whole, &STRICT).is_ok());
}

// holds: SEC-4
#[test]
fn a_fault_of_the_syntax_comes_after_too_long() {
    let narrow = Options {
        most_bytes_of_a_string: 3,
        ..ORDINARY
    };
    // A raw control character that the caller does not refuse, as the first character
    // beyond the bound: too long. Within the bound: a fault of the syntax.
    assert_eq!(
        fault("\"abc\u{0001}\"", &narrow),
        (KindOfFault::TooLong, 1, 5, 4)
    );
    assert_eq!(fault("\"abcd\"", &narrow), (KindOfFault::TooLong, 1, 5, 4));
    assert_eq!(
        fault("\"ab\u{0001}\"", &narrow),
        (KindOfFault::Syntax, 1, 4, 3)
    );
    // What is broken stands for no text and makes none longer: a fault of the syntax still.
    assert_eq!(fault("\"abc\\q\"", &narrow), (KindOfFault::Syntax, 1, 6, 5));
    assert_eq!(
        fault("\"abc\\ud800x\"", &narrow),
        (KindOfFault::Syntax, 1, 11, 10)
    );
    assert_eq!(fault("\"abc\\", &narrow), (KindOfFault::Syntax, 1, 6, 5));
    // A whole escape beyond the bound is too long, at its last character.
    assert_eq!(
        fault("\"abc\\n\"", &narrow),
        (KindOfFault::TooLong, 1, 6, 5)
    );
    assert_eq!(
        fault("\"abc\\u0041\"", &narrow),
        (KindOfFault::TooLong, 1, 10, 9)
    );
    // Where the caller refuses it, that is named first, beyond the bound and within it.
    let narrow_with_a_list = Options {
        refused: listed,
        ..narrow
    };
    assert_eq!(
        fault("\"abc\u{0001}\"", &narrow_with_a_list),
        (KindOfFault::RefusedCharacter, 1, 5, 4)
    );
    assert_eq!(
        fault("\"ab\u{0001}\"", &narrow_with_a_list),
        (KindOfFault::RefusedCharacter, 1, 4, 3)
    );
}

// holds: SEC-4
#[test]
fn no_options_let_a_text_go_deeper_than_the_ceiling() {
    assert_eq!(Options::MOST_LEVELS, 128);
    let wide = Options {
        deepest_level: usize::MAX,
        ..ORDINARY
    };
    assert_eq!(
        fault(&"[".repeat(100_000), &wide),
        (KindOfFault::TooDeep, 1, 129, 128)
    );
    assert_eq!(
        fault(&"{\"a\":".repeat(100_000), &wide),
        (KindOfFault::TooDeep, 1, 641, 640)
    );
    let at_the_ceiling = format!("{}{}", "[".repeat(128), "]".repeat(128));
    assert!(read(&at_the_ceiling, &wide).is_ok());
    let beyond = format!("{}{}", "[".repeat(129), "]".repeat(129));
    assert_eq!(fault(&beyond, &wide), (KindOfFault::TooDeep, 1, 129, 128));
    // A caller's bound below the ceiling is the bound.
    let narrow = Options {
        deepest_level: 2,
        ..ORDINARY
    };
    assert_eq!(fault("[[[]]]", &narrow), (KindOfFault::TooDeep, 1, 3, 2));
}

// holds: SEC-4
#[test]
fn the_shape_of_a_key_is_asked_of_its_spelling() {
    // Every escape is allowed here, and the key stands for `a`: but a `\` is no character
    // of the shape.
    let shaped = Options {
        keys_of_regns_shape: true,
        ..ORDINARY
    };
    assert_eq!(
        fault("{\"\\u0061\":1}", &shaped),
        (KindOfFault::KeyShape, 1, 3, 2)
    );
    assert!(read("{\"a\":1}", &shaped).is_ok());
}
