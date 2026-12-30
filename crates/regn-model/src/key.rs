//! A public key.

#[cfg(test)]
mod tests;

use core::fmt;

use crate::hex;

/// A public key of Prikk: 32 bytes.
///
/// It is the one type for a key everywhere in regn, for an AUTHOR key and for a MAINTAINER
/// key alike. Two keys are the same exactly when their 32 bytes are. There is no type for a
/// key id, and no shortened form: a shortened key can be imitated.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PublicKey([u8; 32]);

impl PublicKey {
    /// Returns the key that `text` spells, or `None` where `text` is not exactly 64 lower-case
    /// hexadecimal digits.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        hex::read(text).map(Self)
    }
}

/// Writes the key as its 64 lower-case hexadecimal digits: the text that it was built from.
impl fmt::Display for PublicKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        hex::write(&self.0, formatter)
    }
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "PublicKey({self})")
    }
}
