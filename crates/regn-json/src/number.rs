//! A number of JSON, kept as its spelling.

#[cfg(test)]
mod tests;

use crate::read::spells_a_number;

/// A number of JSON, kept as it is spelled.
///
/// This crate turns the spelling into nothing: readers of JSON differ in what they make of a
/// number, and whoever needs one decides what it accepts. A value of this type always holds a
/// spelling that JSON allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Number(pub(crate) String);

impl Number {
    /// Returns the number that `spelling` spells, or `None` where JSON does not allow it.
    #[must_use]
    pub fn new(spelling: &str) -> Option<Self> {
        spells_a_number(spelling).then(|| Self(spelling.to_owned()))
    }

    /// Returns the spelling.
    #[must_use]
    pub fn spelling(&self) -> &str {
        &self.0
    }
}

impl From<usize> for Number {
    fn from(count: usize) -> Self {
        Self(count.to_string())
    }
}
