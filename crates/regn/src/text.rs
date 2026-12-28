//! Text that came from outside, shown so that a terminal obeys nothing in it.
//!
//! The rules are those of RFC 001, section 6.1.

#[cfg(test)]
mod tests;

/// How many characters of a text are shown before it is cut.
const SHOWN: usize = 80;

/// Returns `text` between double quotes, with nothing in it that a terminal obeys.
///
/// A `"` and a `\` get a `\` before them. A character that [`is_hidden`] is written as an
/// escape, such as `\u{1b}`. What is longer than 80 characters is cut there, and `…` follows
/// the closing quote.
pub(crate) fn quoted(text: &str) -> String {
    let mut shown = String::from('"');
    for character in text.chars().take(SHOWN) {
        match character {
            '"' | '\\' => {
                shown.push('\\');
                shown.push(character);
            }
            hidden if is_hidden(hidden) => shown.extend(hidden.escape_unicode()),
            plain => shown.push(plain),
        }
    }
    shown.push('"');
    if text.chars().nth(SHOWN).is_some() {
        shown.push('…');
    }
    shown
}

/// Says whether a character is never shown as it is.
///
/// These are the control characters, the characters that change the direction in which text
/// is shown, the separators of lines and of paragraphs, the byte order mark, the annotation
/// marks and the tag characters. The joiners U+200C and U+200D are not among them: several
/// languages cannot be written without them.
fn is_hidden(character: char) -> bool {
    matches!(
        character,
        '\u{0000}'..='\u{001F}'
            | '\u{007F}'..='\u{009F}'
            | '\u{061C}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{E0000}'..='\u{E007F}'
    )
}
