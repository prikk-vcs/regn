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

use super::write;
use crate::{Member, Node, Number, Value};

/// A string value.
fn string(text: &str) -> Value {
    Value::String(text.to_owned())
}

// holds: CAP-4
#[test]
fn a_value_that_holds_nothing_is_one_line() {
    assert_eq!(write(&Value::Object(Vec::new())), "{}\n");
    assert_eq!(write(&Value::Array(Vec::new())), "[]\n");
    assert_eq!(write(&string("")), "\"\"\n");
    assert_eq!(write(&Value::True), "true\n");
    assert_eq!(write(&Value::False), "false\n");
    assert_eq!(write(&Value::Null), "null\n");
    assert_eq!(write(&Value::Number(Number::from(42))), "42\n");
    assert_eq!(
        write(&Value::Number(Number::new("-1.50e+3").unwrap())),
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
    assert_eq!(write(&value), expected);
}

// holds: CAP-4
#[test]
fn the_keys_stand_in_the_order_given() {
    let value = Value::Object(vec![
        Member::of("b", string("1")),
        Member::of("a", string("2")),
    ]);
    assert_eq!(write(&value), "{\n  \"b\": \"1\",\n  \"a\": \"2\"\n}\n");
}

// holds: SEC-4
#[test]
fn a_string_has_one_spelling() {
    assert_eq!(write(&string("a\"b\\c")), "\"a\\\"b\\\\c\"\n");
    assert_eq!(write(&string("/")), "\"/\"\n");
    assert_eq!(write(&string("é雨😀")), "\"é雨😀\"\n");
    // A character below U+0020 cannot stand in a string of JSON as itself.
    assert_eq!(
        write(&string("\u{0000}\t\n\u{001B}\u{001F}")),
        "\"\\u0000\\u0009\\u000a\\u001b\\u001f\"\n"
    );
    // Every other character stands for itself, also one that shows nothing.
    assert_eq!(
        write(&string("\u{007F}\u{200B}\u{202E}")),
        "\"\u{007F}\u{200B}\u{202E}\"\n"
    );
    // A key is written as a string is.
    assert_eq!(
        write(&Value::Object(vec![Member::of("a\"\n", Value::Null)])),
        "{\n  \"a\\\"\\u000a\": null\n}\n"
    );
}
