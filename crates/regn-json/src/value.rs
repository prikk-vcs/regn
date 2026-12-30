//! The values of JSON.

use crate::{Number, Place};

/// A value of JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// An object: its members, in the order of the text. No key stands twice.
    Object(Vec<Member>),
    /// An array: its members, in the order of the text.
    Array(Vec<Node>),
    /// A string: the text that it stands for, with every escape resolved.
    String(String),
    /// A number, kept as it is spelled.
    Number(Number),
    /// `true`.
    True,
    /// `false`.
    False,
    /// `null`.
    Null,
}

/// A value together with the place where it begins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// Where the value begins. [`Place::NONE`] for a value that was not read.
    pub place: Place,
    /// The value.
    pub value: Value,
}

impl Node {
    /// Returns a node for a value that was not read from a text.
    #[must_use]
    pub fn of(value: Value) -> Self {
        Self {
            place: Place::NONE,
            value,
        }
    }
}

/// One member of an object: a key and its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The key: the text that it stands for.
    pub key: String,
    /// Where the key begins, at its opening quote. [`Place::NONE`] for a key that was not read.
    pub key_place: Place,
    /// The value.
    pub value: Node,
}

impl Member {
    /// Returns a member for a key and a value that were not read from a text.
    #[must_use]
    pub fn of(key: &str, value: Value) -> Self {
        Self {
            key: key.to_owned(),
            key_place: Place::NONE,
            value: Node::of(value),
        }
    }
}
