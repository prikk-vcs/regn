//! Text that came from outside, shown so that a terminal obeys nothing in it and nothing in it
//! can be taken for what it is not.
//!
//! The rules are those of RFC 001, section 6.1, as RFC 002, section 6.4, changes them: **only
//! printable ASCII stands as it is.** An argument is cut after 80 characters. A path of the
//! working copy is never cut.

#[cfg(test)]
mod tests;

/// How many characters of a text are shown before it is cut.
const SHOWN: usize = 80;

/// Returns `text` between double quotes, as an argument is shown.
///
/// A `"` and a `\` get a `\` before them. Every character outside U+0020 to U+007E is written
/// as an escape, such as `\u{1b}`. What is longer than 80 characters is cut there, and `…`
/// follows the closing quote.
pub(crate) fn quoted(text: &str) -> String {
    let mut shown = quoted_whole(&text.chars().take(SHOWN).collect::<String>());
    if text.chars().nth(SHOWN).is_some() {
        shown.push('…');
    }
    shown
}

/// Returns `text` between double quotes as [`quoted`] does, and never cut: a path is shown
/// whole, because a file's name is part of a statement id. What it returns is ASCII.
pub(crate) fn quoted_whole(text: &str) -> String {
    let mut shown = String::from('"');
    for character in text.chars() {
        match character {
            '"' | '\\' => {
                shown.push('\\');
                shown.push(character);
            }
            ' '..='~' => shown.push(character),
            other => shown.extend(other.escape_unicode()),
        }
    }
    shown.push('"');
    shown
}
