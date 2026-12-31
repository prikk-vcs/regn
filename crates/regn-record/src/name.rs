//! The name of a statement file (RFC 002, section 7.2).

use core::fmt;
use std::hash::{BuildHasher, RandomState};

use regn_model::KindOfStatement;

use crate::file::is_permitted_name;

/// A name that a statement file may have: `[a-z0-9-]{1,64}.json`.
///
/// The type holds no other text, so a file can be put under no other name, and a name never
/// leads out of the folder that it is put into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileName(String);

impl FileName {
    /// Returns `text` as a name, or `None` where the format does not permit it.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        is_permitted_name(text).then(|| Self(text.to_owned()))
    }

    /// Makes a new name for a statement of this kind: the kind, a `-`, and 16 random
    /// hexadecimal digits.
    ///
    /// The digits come from the standard library's randomly keyed hasher. A name needs to be
    /// unlikely to repeat, and not secret: two people who write on two machines must not
    /// choose the same one.
    #[must_use]
    pub fn random(kind: KindOfStatement) -> Self {
        let digits = RandomState::new().hash_one(kind.word());
        Self(format!("{kind}-{digits:016x}.json"))
    }

    /// Returns the name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Writes the name.
impl fmt::Display for FileName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
