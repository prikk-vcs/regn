//! The texts of a statement: a name, an about and a link; and the characters that no string
//! of a statement file may hold.

#[cfg(test)]
mod tests;

use core::fmt;

/// Says whether `character` is one that no string of a statement file may hold.
///
/// The list is part of the format, and is the whole of RFC 002, section 7.3, "The characters
/// that no string may hold": the control characters; the characters that change the direction
/// in which text is shown; the separators of lines and of paragraphs; the byte order mark,
/// the annotation marks and the tag characters.
///
/// The joiners U+200C and U+200D are not on it. Neither are the characters that show nothing
/// and are still ordinary text, such as a zero width space: the format accepts those, and
/// regn says where a text holds one. That second list is no part of the format, and is not
/// in this crate.
#[must_use]
pub fn no_string_may_hold(character: char) -> bool {
    matches!(
        character,
        // Control characters. A line feed and a tab are among them: every text is one line.
        '\u{0000}'..='\u{001F}' | '\u{007F}' | '\u{0080}'..='\u{009F}'
        // Characters that change the direction in which text is shown.
        | '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
        // Separators of lines and of paragraphs.
        | '\u{2028}' | '\u{2029}'
        // The byte order mark inside a text, annotation marks, and tag characters.
        | '\u{FEFF}' | '\u{FFF9}'..='\u{FFFB}' | '\u{E0000}'..='\u{E007F}'
    )
}

/// Why a text is no name and no about.
///
/// Where a text has more than one of these, the one that stands first here is given: a
/// character that cannot be seen is named before a length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFault {
    /// The text holds a character that no string may hold ([`no_string_may_hold`]).
    HoldsARefusedCharacter,
    /// The text is empty.
    Empty,
    /// The text has more bytes than its bound.
    TooLong,
}

/// Checks a text against the list of characters and a bound in bytes.
fn check(text: &str, most_bytes: usize) -> Result<(), TextFault> {
    if text.chars().any(no_string_may_hold) {
        Err(TextFault::HoldsARefusedCharacter)
    } else if text.is_empty() {
        Err(TextFault::Empty)
    } else if text.len() > most_bytes {
        Err(TextFault::TooLong)
    } else {
        Ok(())
    }
}

/// The name of a project: a text of 1 to 128 bytes. A label, and never an identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name(String);

impl Name {
    /// The most bytes of a name.
    pub const MOST_BYTES: usize = 128;

    /// Returns `text` as a name.
    ///
    /// # Errors
    ///
    /// Where `text` holds a character that no string may hold, is empty, or is longer than
    /// [`Name::MOST_BYTES`].
    pub fn new(text: &str) -> Result<Self, TextFault> {
        check(text, Self::MOST_BYTES).map(|()| Self(text.to_owned()))
    }
}

/// Writes the name as the text that it was built from. Nothing is escaped.
impl fmt::Display for Name {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// What a project or a piece of work is about: one line, a text of 1 to 512 bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About(String);

impl About {
    /// The most bytes of an about.
    pub const MOST_BYTES: usize = 512;

    /// Returns `text` as an about.
    ///
    /// # Errors
    ///
    /// Where `text` holds a character that no string may hold, is empty, or is longer than
    /// [`About::MOST_BYTES`].
    pub fn new(text: &str) -> Result<Self, TextFault> {
        check(text, Self::MOST_BYTES).map(|()| Self(text.to_owned()))
    }
}

/// Writes the about as the text that it was built from. Nothing is escaped.
impl fmt::Display for About {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A link: `https://` and at least one character more, at most 512 bytes, and only the
/// characters U+0021 to U+007E. regn follows no link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link(String);

impl Link {
    /// The most bytes of a link.
    pub const MOST_BYTES: usize = 512;

    /// Returns `text` as a link, or `None` where it breaks RFC 002, section 7.8.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let rest = text.strip_prefix("https://")?;
        let fits = !rest.is_empty() && text.len() <= Self::MOST_BYTES;
        let spelled = text
            .chars()
            .all(|character| ('\u{0021}'..='\u{007E}').contains(&character));
        (fits && spelled).then(|| Self(text.to_owned()))
    }
}

/// Writes the link as the text that it was built from.
impl fmt::Display for Link {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
