//! Tests of the values.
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

use crate::{Member, Node, Number, Options, Place, Value, read};

/// Ordinary JSON, within wide bounds.
const ORDINARY: Options = Options {
    whole_text_is_an_object: false,
    only_text_values: false,
    only_the_two_escapes: false,
    keys_of_regns_shape: false,
    refused: |_| false,
    deepest_level: 8,
    most_members_of_an_array: 64,
    most_bytes_of_a_string: 1024,
};

/// The value of a text.
fn value(text: &str) -> Value {
    read(text, &ORDINARY).unwrap().value
}

// holds: CAP-4
#[test]
fn two_values_hold_the_same_wherever_they_stand() {
    // A value that was read, and the same value built.
    let built = Value::Array(vec![Node::of(Value::Number(Number::from(1)))]);
    assert!(value("[1]").holds_the_same_as(&built));
    assert!(built.holds_the_same_as(&value("[1]")));
    // The same value read at other places.
    assert!(value("[[1]]").holds_the_same_as(&value("[ [1]]")));
    let one = value(r#"{"a":["x",true,null,false,-1.5e3,{}]}"#);
    let other = value("\n {\n\"a\" : [ \"x\" ,\ttrue, null, false, -1.5e3, { } ] }\n");
    assert!(one.holds_the_same_as(&other));
    // An escape and the character that it stands for.
    assert!(value(r#""\u0061\n""#).holds_the_same_as(&Value::String("a\n".to_owned())));
}

// holds: CAP-4
#[test]
fn two_values_that_differ_in_one_thing_do_not_hold_the_same() {
    let whole = r#"{"a":["x",true,null,1],"b":{}}"#;
    for other in [
        // One string, one key, one number, one word.
        r#"{"a":["y",true,null,1],"b":{}}"#,
        r#"{"c":["x",true,null,1],"b":{}}"#,
        r#"{"a":["x",true,null,1.0],"b":{}}"#,
        r#"{"a":["x",false,null,1],"b":{}}"#,
        // One member more, one less, in an array and in an object.
        r#"{"a":["x",true,null,1,1],"b":{}}"#,
        r#"{"a":["x",true,null],"b":{}}"#,
        r#"{"a":["x",true,null,1],"b":{},"c":{}}"#,
        r#"{"a":["x",true,null,1]}"#,
        // The order of two members, in an array and in an object.
        r#"{"a":[true,"x",null,1],"b":{}}"#,
        r#"{"b":{},"a":["x",true,null,1]}"#,
        // Another kind of value.
        r#"{"a":["x",true,null,1],"b":[]}"#,
        r#"{"a":["x",true,null,"1"],"b":{}}"#,
        "[]",
    ] {
        assert!(!value(whole).holds_the_same_as(&value(other)), "{other}");
        assert!(!value(other).holds_the_same_as(&value(whole)), "{other}");
    }
    assert!(value(whole).holds_the_same_as(&value(whole)));
}

// holds: CAP-4
#[test]
fn a_value_that_is_built_has_no_place() {
    let node = Node::of(Value::Null);
    assert_eq!(node.place, Place::NONE);
    let member = Member::of("a", Value::Null);
    assert_eq!(member.key_place, Place::NONE);
    assert_eq!(member.value.place, Place::NONE);
    // No line of a text has the number 0: a place of a text is never this one.
    assert_eq!((Place::NONE.line, Place::NONE.column), (0, 0));
    assert_eq!(read("null", &ORDINARY).unwrap().place.line, 1);
}
