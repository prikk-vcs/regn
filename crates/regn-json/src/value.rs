//! The values of JSON.

#[cfg(test)]
mod tests;

use crate::{Number, Place};

/// A value of JSON.
///
/// **The type has no `==`.** A value that was read carries the places of its parts, and a
/// value that was built carries none, so `==` would compare what nobody means to compare.
/// [`Value::holds_the_same_as`] compares what two values hold. A place is compared as a
/// [`Place`].
///
/// A value that was read is no deeper than [`crate::Options::MOST_LEVELS`]. Nothing bounds a
/// value that a caller builds: the writer refuses one that is deeper, and comparing, copying
/// and dropping such a value go as deep as it does.
#[derive(Debug, Clone)]
pub enum Value {
    /// An object: its members, in the order of the text. In a value that was read, no key
    /// stands twice. Nothing keeps a value that is built from holding one twice: the writer
    /// refuses such a value.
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

impl Value {
    /// Says whether two values hold the same, wherever each stands in a text: the same kind
    /// of value; for an object, the same keys with the same values in the same order; for an
    /// array, the same members in the same order; the same text of a string; the same
    /// spelling of a number.
    #[must_use]
    pub fn holds_the_same_as(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Object(one), Self::Object(two)) => {
                one.len() == two.len()
                    && one.iter().zip(two).all(|(one, two)| {
                        one.key == two.key && one.value.value.holds_the_same_as(&two.value.value)
                    })
            }
            (Self::Array(one), Self::Array(two)) => {
                one.len() == two.len()
                    && one
                        .iter()
                        .zip(two)
                        .all(|(one, two)| one.value.holds_the_same_as(&two.value))
            }
            (Self::String(one), Self::String(two)) => one == two,
            (Self::Number(one), Self::Number(two)) => one == two,
            (Self::True, Self::True) | (Self::False, Self::False) | (Self::Null, Self::Null) => {
                true
            }
            _ => false,
        }
    }
}

/// A value together with the place where it begins.
#[derive(Debug, Clone)]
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
#[derive(Debug, Clone)]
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
