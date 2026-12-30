//! The identifiers: of a patch, of a statement and of a record.

#[cfg(test)]
mod tests;

use core::fmt;

use crate::hex;

/// The id of a patch of Prikk: 32 bytes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PatchId([u8; 32]);

impl PatchId {
    /// Returns the id that `text` spells, or `None` where `text` is not exactly 64 lower-case
    /// hexadecimal digits.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        hex::read(text).map(Self)
    }
}

/// Writes the id as its 64 lower-case hexadecimal digits: the text that it was built from.
impl fmt::Display for PatchId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        hex::write(&self.0, formatter)
    }
}

impl fmt::Debug for PatchId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "PatchId({self})")
    }
}

/// The id of a statement: the id of the patch that created its file, and the file's name
/// without `.json`.
///
/// The name is part of the id because one patch can create several statements. An id is never
/// shortened.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StatementId {
    /// The patch that created the file.
    patch: PatchId,
    /// The file's name without `.json`.
    name: String,
}

impl StatementId {
    /// The most bytes of the file's name without `.json`.
    pub const MOST_BYTES_OF_THE_NAME: usize = 64;

    /// Returns the id that `text` spells, or `None` where `text` is not a patch id, a `/`, and
    /// a name of 1 to 64 lower-case ASCII letters, digits and `-`.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let (patch, name) = text.split_once('/')?;
        let patch = PatchId::new(patch)?;
        let fits = (1..=Self::MOST_BYTES_OF_THE_NAME).contains(&name.len());
        let spelled = name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        (fits && spelled).then(|| Self {
            patch,
            name: name.to_owned(),
        })
    }

    /// Returns the id of the patch that created the statement's file.
    #[must_use]
    pub fn patch(&self) -> PatchId {
        self.patch
    }

    /// Returns the name of the statement's file, without `.json`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Writes the id as the patch id, a `/` and the name: the text that it was built from.
impl fmt::Display for StatementId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.patch, self.name)
    }
}

impl fmt::Debug for StatementId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "StatementId({self})")
    }
}

/// The id of a record: the statement id of the record's root.
///
/// It is a type of its own, so that a statement id is never taken for a record id by mistake.
/// The only way from one to the other is [`RecordId::root`], which says what it gives.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecordId(StatementId);

impl RecordId {
    /// Returns the id that `text` spells, or `None` where `text` is not a statement id.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        StatementId::new(text).map(Self)
    }

    /// Returns the statement id of the record's root.
    #[must_use]
    pub fn root(&self) -> &StatementId {
        &self.0
    }
}

/// Writes the id as the statement id of the root: the text that it was built from.
impl fmt::Display for RecordId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl fmt::Debug for RecordId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "RecordId({self})")
    }
}
