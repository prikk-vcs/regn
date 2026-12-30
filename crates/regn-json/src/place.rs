//! A place in a text.

/// Where something stands in a text: its line, its column and its offset.
///
/// The line and the column count from 1, and the column counts bytes. The offset counts bytes
/// from 0. A value that was not read from a text has the place [`Place::NONE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// The line, from 1. Only a line feed ends a line.
    pub line: usize,
    /// The column on that line, from 1, in bytes.
    pub column: usize,
    /// The offset from the start of the text, from 0, in bytes.
    pub offset: usize,
}

impl Place {
    /// The place of a value that was not read from a text.
    ///
    /// No line of a text has the number 0, so nothing that was read stands here. It is no
    /// place to show to a person: a caller that prints places asks first whether a place is
    /// this one.
    pub const NONE: Self = Self {
        line: 0,
        column: 0,
        offset: 0,
    };

    /// The place of the first character of a text.
    pub(crate) const START: Self = Self {
        line: 1,
        column: 1,
        offset: 0,
    };

    /// Returns the place of the character that follows `character`, which stands here.
    pub(crate) fn after(self, character: char) -> Self {
        let width = character.len_utf8();
        let offset = self.offset.saturating_add(width);
        if character == '\n' {
            Self {
                line: self.line.saturating_add(1),
                column: 1,
                offset,
            }
        } else {
            Self {
                line: self.line,
                column: self.column.saturating_add(width),
                offset,
            }
        }
    }
}
