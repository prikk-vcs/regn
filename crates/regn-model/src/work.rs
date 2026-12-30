//! A kind of work.

#[cfg(test)]
mod tests;

use core::fmt;

/// A kind of work: a word of lower-case ASCII letters, digits and `-`, of 1 to 32 bytes.
///
/// The list of kinds is open. A word that is not on the core list is kept and shown as
/// written, marked as not one of the core list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindOfWork(String);

impl KindOfWork {
    /// The most bytes of a kind of work.
    pub const MOST_BYTES: usize = 32;

    /// The core list of the format `regn-statement-v0`, in the order of RFC 002, section 7.7.
    ///
    /// The list is part of the format: nothing is added to it, taken from it or changed in it.
    /// A later format may have another list.
    pub const CORE: [&'static str; 14] = [
        "code",
        "review",
        "design",
        "documentation",
        "translation",
        "testing",
        "triage",
        "support",
        "security",
        "operations",
        "community",
        "mentoring",
        "research",
        "accessibility",
    ];

    /// Returns `text` as a kind of work, or `None` where it is not a word of the permitted
    /// characters and length.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let fits = (1..=Self::MOST_BYTES).contains(&text.len());
        let spelled = text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        (fits && spelled).then(|| Self(text.to_owned()))
    }

    /// Says whether the word is one of the core list of `regn-statement-v0`.
    #[must_use]
    pub fn is_core(&self) -> bool {
        Self::CORE.contains(&self.0.as_str())
    }
}

/// Writes the word as the text that it was built from.
impl fmt::Display for KindOfWork {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
