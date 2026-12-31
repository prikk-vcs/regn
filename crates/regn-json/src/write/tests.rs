//! Tests of the writer.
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

use super::{Unwritable, write, write_in_ascii};
use crate::{Member, Node, Number, Options, Value, read};

/// A string value.
fn string(text: &str) -> Value {
    Value::String(text.to_owned())
}

/// The text of a value that the writer writes.
fn written(value: &Value) -> String {
    write(value).unwrap()
}

/// An array in an array, `levels` deep, with a string innermost.
fn nested(levels: usize) -> Value {
    (0..levels).fold(string("x"), |inner, _| Value::Array(vec![Node::of(inner)]))
}

// holds: CAP-4
#[test]
fn a_value_that_holds_nothing_is_one_line() {
    assert_eq!(written(&Value::Object(Vec::new())), "{}\n");
    assert_eq!(written(&Value::Array(Vec::new())), "[]\n");
    assert_eq!(written(&string("")), "\"\"\n");
    assert_eq!(written(&Value::True), "true\n");
    assert_eq!(written(&Value::False), "false\n");
    assert_eq!(written(&Value::Null), "null\n");
    assert_eq!(written(&Value::Number(Number::from(42))), "42\n");
    assert_eq!(
        written(&Value::Number(Number::new("-1.50e+3").unwrap())),
        "-1.50e+3\n"
    );
}

// holds: CAP-4
#[test]
fn every_object_and_every_array_has_one_member_on_each_line() {
    let value = Value::Object(vec![
        Member::of("format", string("regn-statement-v0")),
        Member::of(
            "maintainers",
            Value::Array(vec![Node::of(string("b395")), Node::of(string("a411"))]),
        ),
        Member::of(
            "subject",
            Value::Object(vec![Member::of("is", string("speaker"))]),
        ),
        Member::of("empty", Value::Array(Vec::new())),
        Member::of(
            "counts",
            Value::Object(vec![Member::of("refused", Value::Number(Number::from(0)))]),
        ),
    ]);
    let expected = "\
{
  \"format\": \"regn-statement-v0\",
  \"maintainers\": [
    \"b395\",
    \"a411\"
  ],
  \"subject\": {
    \"is\": \"speaker\"
  },
  \"empty\": [],
  \"counts\": {
    \"refused\": 0
  }
}
";
    assert_eq!(written(&value), expected);
}

// holds: CAP-4
#[test]
fn the_keys_stand_in_the_order_given() {
    let value = Value::Object(vec![
        Member::of("b", string("1")),
        Member::of("a", string("2")),
    ]);
    assert_eq!(written(&value), "{\n  \"b\": \"1\",\n  \"a\": \"2\"\n}\n");
}

// holds: SEC-4
#[test]
fn a_string_has_one_spelling() {
    assert_eq!(written(&string("a\"b\\c")), "\"a\\\"b\\\\c\"\n");
    assert_eq!(written(&string("/")), "\"/\"\n");
    assert_eq!(written(&string("é雨😀")), "\"é雨😀\"\n");
    // A character below U+0020 cannot stand in a string of JSON as itself.
    assert_eq!(
        written(&string("\u{0000}\t\n\u{001B}\u{001F}")),
        "\"\\u0000\\u0009\\u000a\\u001b\\u001f\"\n"
    );
    // Every other character stands for itself, also one that shows nothing.
    assert_eq!(
        written(&string("\u{007F}\u{200B}\u{202E}")),
        "\"\u{007F}\u{200B}\u{202E}\"\n"
    );
    // A key is written as a string is.
    assert_eq!(
        written(&Value::Object(vec![Member::of("a\"\n", Value::Null)])),
        "{\n  \"a\\\"\\u000a\": null\n}\n"
    );
}

// holds: SEC-4
#[test]
fn in_ascii_nothing_is_written_that_a_terminal_obeys() {
    // An escape character, a delete, the one-byte opening of a control sequence, a character
    // that turns the direction of text, a separator of lines, a letter of another script, and
    // a character above U+FFFF.
    let name = "a\u{001B}b\u{007F}c\u{009B}d\u{202E}e\u{2028}f雨g😀h\"\\~ ";
    assert_eq!(
        write_in_ascii(&string(name)).unwrap(),
        "\"a\\u001bb\\u007fc\\u009bd\\u202ee\\u2028f\\u96e8g\\ud83d\\ude00h\\\"\\\\~ \"\n"
    );
    // A key is written as a string is, and so is everything inside an array and inside an
    // object, at any depth: the report's `files` is an array of objects.
    let inner = Value::Object(vec![Member::of(name, string(name))]);
    let value = Value::Object(vec![
        Member::of(name, string(name)),
        Member::of(
            "files",
            Value::Array(vec![
                Node::of(string(name)),
                Node::of(inner.clone()),
                Node::of(Value::Array(vec![Node::of(inner)])),
            ]),
        ),
    ]);
    let text = write_in_ascii(&value).unwrap();
    assert!(
        text.bytes()
            .all(|byte| byte == b'\n' || (0x20..=0x7E).contains(&byte)),
        "{text:?}"
    );
    // A reader of JSON gets the same value from it.
    let ordinary = Options {
        whole_text_is_an_object: false,
        only_text_values: false,
        only_the_two_escapes: false,
        keys_of_regns_shape: false,
        refused: |_| false,
        deepest_level: 8,
        most_members_of_an_array: 64,
        most_bytes_of_a_string: 1024,
    };
    assert!(
        read(&text, &ordinary)
            .unwrap()
            .value
            .holds_the_same_as(&value)
    );
    // Every seventh character from U+0000 on, and four at the edges: ASCII out, and the same
    // string back. What is no character, a half of a pair, is passed over.
    for code in (0..=0x0011_0000_u32)
        .step_by(7)
        .chain([0x7E, 0x7F, 0xFFFF, 0x0001_0000])
    {
        let Some(character) = char::from_u32(code) else {
            continue;
        };
        let value = string(&format!("x{character}y"));
        let text = write_in_ascii(&value).unwrap();
        assert!(text.is_ascii(), "{code:x}");
        assert!(
            read(&text, &ordinary)
                .unwrap()
                .value
                .holds_the_same_as(&value),
            "{code:x}"
        );
    }
    // The other spelling is untouched by it.
    assert_eq!(written(&string("\u{007F}雨")), "\"\u{007F}雨\"\n");
}

// holds: SEC-4
#[test]
fn a_value_with_a_key_twice_is_not_written() {
    let twice = Value::Object(vec![
        Member::of("a", Value::Null),
        Member::of("a", Value::True),
    ]);
    assert_eq!(write(&twice), Err(Unwritable::KeyTwice));
    // Also in an inner object, and in an object of an array.
    let inner = Value::Object(vec![Member::of("b", twice.clone())]);
    assert_eq!(write(&inner), Err(Unwritable::KeyTwice));
    assert_eq!(
        write(&Value::Array(vec![Node::of(string("x")), Node::of(twice)])),
        Err(Unwritable::KeyTwice)
    );
    // The same key in two objects is written.
    let one = Value::Object(vec![Member::of("a", Value::Null)]);
    let two = Value::Array(vec![Node::of(one.clone()), Node::of(one)]);
    assert!(write(&two).is_ok());
    // Keys that differ in their case, or by a space, are two keys.
    let near = Value::Object(vec![
        Member::of("a", Value::Null),
        Member::of("A", Value::Null),
        Member::of("a ", Value::Null),
    ]);
    assert!(write(&near).is_ok());
}

// holds: SEC-4
#[test]
fn a_value_deeper_than_the_ceiling_is_not_written() {
    assert_eq!(Options::MOST_LEVELS, 128);
    let deepest = write(&nested(128)).unwrap();
    assert_eq!(write(&nested(129)), Err(Unwritable::TooDeep));
    assert_eq!(write(&nested(5_000)), Err(Unwritable::TooDeep));
    // An object opens a level as an array does.
    let objects = |levels: usize| {
        (0..levels).fold(string("x"), |inner, _| {
            Value::Object(vec![Member::of("a", inner)])
        })
    };
    assert!(write(&objects(128)).is_ok());
    assert_eq!(write(&objects(129)), Err(Unwritable::TooDeep));
    let empty_object_at_the_ceiling = (0..128).fold(Value::Object(Vec::new()), |inner, _| {
        Value::Array(vec![Node::of(inner)])
    });
    assert_eq!(
        write(&empty_object_at_the_ceiling),
        Err(Unwritable::TooDeep)
    );
    // An empty array or object opens a level as well.
    let empty_at_the_ceiling = (0..128).fold(Value::Array(Vec::new()), |inner, _| {
        Value::Array(vec![Node::of(inner)])
    });
    assert_eq!(write(&empty_at_the_ceiling), Err(Unwritable::TooDeep));
    // What the writer wrote at the ceiling, a reader that allows every depth reads.
    let wide = Options {
        whole_text_is_an_object: false,
        only_text_values: false,
        only_the_two_escapes: false,
        keys_of_regns_shape: false,
        refused: |_| false,
        deepest_level: usize::MAX,
        most_members_of_an_array: usize::MAX,
        most_bytes_of_a_string: usize::MAX,
    };
    assert!(
        read(&deepest, &wide)
            .unwrap()
            .value
            .holds_the_same_as(&nested(128))
    );
}
