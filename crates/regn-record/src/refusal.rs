//! The refusal ids of RFC 002, and a refusal.

#[cfg(test)]
mod tests;

use core::fmt;

use regn_json::Place;

/// Why a statement file, or an entry at or under `.regn`, is refused: the ids of RFC 002,
/// sections 7.1, 7.2, 7.3 and 7.11.
///
/// **The type is closed, and the order of its variants is a rule.** It is the order of
/// section 7.11: the entry and its bytes, the strict form, the fields. Where a file breaks
/// more than one row of the fields, it gets the row that stands first here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RefusalId {
    /// The entry is a link, a pipe, a device, a socket, or anything else that is neither a
    /// plain file nor a plain folder.
    NotAPlainFile,
    /// A plain file or folder that may not stand where it does.
    StrayFile,
    /// A statement file with a name that the format does not permit.
    BadFileName,
    /// The file has more than 16,384 bytes.
    TooLarge,
    /// The file is not UTF-8.
    NotUtf8,
    /// The file begins with a byte order mark.
    ByteOrderMark,
    /// The text is not JSON, where no other id names the fault more exactly.
    NotJson,
    /// The whole text is not an object.
    NotAnObject,
    /// Something follows the object.
    TextAfterTheEnd,
    /// A number, `true`, `false` or `null`.
    NotATextValue,
    /// An object holds a key twice.
    DuplicateKey,
    /// A key is not of the permitted shape.
    BadKey,
    /// An escape other than `\"` and `\\`.
    BadEscape,
    /// A string holds a character that no string may hold.
    HiddenCharacter,
    /// A ninth level of nesting.
    TooDeep,
    /// A 65th member of an array.
    TooMany,
    /// A string of more than 1,024 bytes.
    TooLong,
    /// `format` is absent or has not the shape of a format's name.
    BadFormat,
    /// `kind` is absent, is no text, or names no kind of the format.
    UnknownKind,
    /// `record`, `replaces` or `of` is no statement id.
    BadStatementId,
    /// A public key is not 64 lower-case hexadecimal digits.
    BadPublicKey,
    /// A key that names what Prikk already knows: `signature`, `signed_at` or `id`.
    NamesWhatPrikkKnows,
    /// A `project` statement with one of `record` and `replaces` and not the other.
    NeitherRootNorSuccessor,
    /// A key that the kind of statement requires is absent.
    MissingKey,
    /// A key that the format does not define at its place.
    UnknownKey,
    /// `maintainers` is no list of 1 to 8 keys, or holds one twice.
    BadMaintainers,
    /// `name` or `about` is no text within its bound, or is empty.
    BadText,
    /// A link is no link.
    BadLink,
    /// `links` is no list of 1 to 4 links.
    BadLinks,
    /// `subject` is of none of its forms, or names the speaker's own key.
    BadSubject,
    /// `work` is no kind of work.
    BadWork,
    /// `period` is no period.
    BadPeriod,
    /// A patch id is not 64 lower-case hexadecimal digits.
    BadPatchId,
    /// `evidence` is no list of 1 to 16 pointers of its two forms.
    BadEvidence,
}

impl RefusalId {
    /// Every id, in the order of section 7.11.
    pub const ALL: [Self; 34] = [
        Self::NotAPlainFile,
        Self::StrayFile,
        Self::BadFileName,
        Self::TooLarge,
        Self::NotUtf8,
        Self::ByteOrderMark,
        Self::NotJson,
        Self::NotAnObject,
        Self::TextAfterTheEnd,
        Self::NotATextValue,
        Self::DuplicateKey,
        Self::BadKey,
        Self::BadEscape,
        Self::HiddenCharacter,
        Self::TooDeep,
        Self::TooMany,
        Self::TooLong,
        Self::BadFormat,
        Self::UnknownKind,
        Self::BadStatementId,
        Self::BadPublicKey,
        Self::NamesWhatPrikkKnows,
        Self::NeitherRootNorSuccessor,
        Self::MissingKey,
        Self::UnknownKey,
        Self::BadMaintainers,
        Self::BadText,
        Self::BadLink,
        Self::BadLinks,
        Self::BadSubject,
        Self::BadWork,
        Self::BadPeriod,
        Self::BadPatchId,
        Self::BadEvidence,
    ];

    /// Returns the id as the RFC spells it. A program compares this text.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotAPlainFile => "not-a-plain-file",
            Self::StrayFile => "stray-file",
            Self::BadFileName => "bad-file-name",
            Self::TooLarge => "too-large",
            Self::NotUtf8 => "not-utf-8",
            Self::ByteOrderMark => "byte-order-mark",
            Self::NotJson => "not-json",
            Self::NotAnObject => "not-an-object",
            Self::TextAfterTheEnd => "text-after-the-end",
            Self::NotATextValue => "not-a-text-value",
            Self::DuplicateKey => "duplicate-key",
            Self::BadKey => "bad-key",
            Self::BadEscape => "bad-escape",
            Self::HiddenCharacter => "hidden-character",
            Self::TooDeep => "too-deep",
            Self::TooMany => "too-many",
            Self::TooLong => "too-long",
            Self::BadFormat => "bad-format",
            Self::UnknownKind => "unknown-kind",
            Self::BadStatementId => "bad-statement-id",
            Self::BadPublicKey => "bad-public-key",
            Self::NamesWhatPrikkKnows => "names-what-prikk-knows",
            Self::NeitherRootNorSuccessor => "neither-root-nor-successor",
            Self::MissingKey => "missing-key",
            Self::UnknownKey => "unknown-key",
            Self::BadMaintainers => "bad-maintainers",
            Self::BadText => "bad-text",
            Self::BadLink => "bad-link",
            Self::BadLinks => "bad-links",
            Self::BadSubject => "bad-subject",
            Self::BadWork => "bad-work",
            Self::BadPeriod => "bad-period",
            Self::BadPatchId => "bad-patch-id",
            Self::BadEvidence => "bad-evidence",
        }
    }
}

/// Writes the id as the RFC spells it.
impl fmt::Display for RefusalId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// One refusal: its id, and where in the text it arose. It holds no piece of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refusal {
    /// The id.
    id: RefusalId,
    /// The place, where the refusal has one.
    place: Option<Place>,
}

impl Refusal {
    /// Returns a refusal that concerns the entry or its bytes as a whole.
    pub(crate) fn of_the_entry(id: RefusalId) -> Self {
        Self { id, place: None }
    }

    /// Returns a refusal that arose at `place` of the text.
    pub(crate) fn at(id: RefusalId, place: Place) -> Self {
        Self {
            id,
            place: Some(place),
        }
    }

    /// Returns the id.
    #[must_use]
    pub fn id(self) -> RefusalId {
        self.id
    }

    /// Returns where the refusal arose, or `None` where it concerns the entry or its bytes as
    /// a whole (step 1 of section 7.11).
    #[must_use]
    pub fn place(self) -> Option<Place> {
        self.place
    }
}
