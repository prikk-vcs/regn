//! The writer.
//!
//! It has one layout: two spaces for each level, every object and every array with one member
//! on each line, an empty one as `{}` or `[]`, and a line feed at the end of each line and of
//! the text.

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use crate::{Node, Options, Value};

/// Why a value is not written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unwritable {
    /// An object of the value holds a key twice.
    KeyTwice,
    /// The value is deeper than [`Options::MOST_LEVELS`].
    TooDeep,
}

/// How a string is spelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spelling {
    /// Every character from U+0020 on stands for itself.
    AsItIs,
    /// Every character outside U+0020 to U+007E is an escape.
    Ascii,
}

/// Writes `value` as a text of JSON, in the one layout of this crate.
///
/// A string is written with `\"` and `\\`, a character below U+0020 as `\u00XX`, and every
/// other character as itself. A number is written as it is spelled. The keys of an object
/// stand in the order in which the value holds them.
///
/// **What is written is JSON, and is not text for a terminal:** a character from U+007F on
/// stands for itself, whatever a terminal makes of it. What may reach a terminal is written
/// with [`write_in_ascii`].
///
/// # Errors
///
/// The writer writes nothing that the reader of this crate refuses for every caller: a value
/// in which an object holds a key twice, and a value deeper than [`Options::MOST_LEVELS`].
pub fn write(value: &Value) -> Result<String, Unwritable> {
    written(value, Spelling::AsItIs)
}

/// Writes `value` as [`write()`] does, in ASCII: every byte of the text is a line feed or lies
/// within 0x20 to 0x7E.
///
/// In a string and in a key, every character outside U+0020 to U+007E is written as an escape
/// `\uXXXX` with lower-case digits, and a character above U+FFFF as the two escapes of its
/// pair. A reader of JSON gets the same string from it. **This is the spelling for a text that
/// holds names from outside and may reach a terminal:** no terminal obeys anything in it.
///
/// It is not the spelling of a statement file, which has one spelling and no such escape.
///
/// # Errors
///
/// Those of [`write()`].
pub fn write_in_ascii(value: &Value) -> Result<String, Unwritable> {
    written(value, Spelling::Ascii)
}

/// Writes `value` with one spelling of its strings.
fn written(value: &Value, spelling: Spelling) -> Result<String, Unwritable> {
    let mut text = String::new();
    put_value(&mut text, value, 0, spelling)?;
    text.push('\n');
    Ok(text)
}

/// Writes one value. `level` is how deep it stands: an object or an array at `level` opens
/// the level after it.
fn put_value(
    text: &mut String,
    value: &Value,
    level: usize,
    spelling: Spelling,
) -> Result<(), Unwritable> {
    let inner = level.saturating_add(1);
    if matches!(value, Value::Object(_) | Value::Array(_)) && inner > Options::MOST_LEVELS {
        return Err(Unwritable::TooDeep);
    }
    match value {
        Value::Object(members) if members.is_empty() => text.push_str("{}"),
        Value::Object(members) => {
            let mut before = "{\n";
            let mut keys = BTreeSet::new();
            for member in members {
                if !keys.insert(member.key.as_str()) {
                    return Err(Unwritable::KeyTwice);
                }
                text.push_str(before);
                put_indentation(text, inner);
                put_string(text, &member.key, spelling);
                text.push_str(": ");
                put_value(text, &member.value.value, inner, spelling)?;
                before = ",\n";
            }
            text.push('\n');
            put_indentation(text, level);
            text.push('}');
        }
        Value::Array(members) if members.is_empty() => text.push_str("[]"),
        Value::Array(members) => {
            let mut before = "[\n";
            for Node { value: member, .. } in members {
                text.push_str(before);
                put_indentation(text, inner);
                put_value(text, member, inner, spelling)?;
                before = ",\n";
            }
            text.push('\n');
            put_indentation(text, level);
            text.push(']');
        }
        Value::String(string) => put_string(text, string, spelling),
        Value::Number(number) => text.push_str(number.spelling()),
        Value::True => text.push_str("true"),
        Value::False => text.push_str("false"),
        Value::Null => text.push_str("null"),
    }
    Ok(())
}

/// Writes the indentation of a level.
fn put_indentation(text: &mut String, level: usize) {
    for _ in 0..level {
        text.push_str("  ");
    }
}

/// Writes a string between its quotes.
fn put_string(text: &mut String, string: &str, spelling: Spelling) {
    text.push('"');
    for character in string.chars() {
        match character {
            '"' | '\\' => {
                text.push('\\');
                text.push(character);
            }
            '\u{0020}'..='\u{007E}' => text.push(character),
            // A character below U+0020 cannot stand in a string of JSON as itself.
            '\u{0000}'..='\u{001F}' => put_escapes(text, character),
            other => match spelling {
                Spelling::AsItIs => text.push(other),
                Spelling::Ascii => put_escapes(text, other),
            },
        }
    }
    text.push('"');
}

/// Writes a character as its escape `\uXXXX`, or as the two escapes of its pair.
fn put_escapes(text: &mut String, character: char) {
    for unit in character.encode_utf16(&mut [0; 2]) {
        text.push_str("\\u");
        for shift in [12, 8, 4, 0] {
            let digit = u32::from(*unit)
                .checked_shr(shift)
                .map_or(0, |rest| rest & 0xF);
            text.push(char::from_digit(digit, 16).unwrap_or('0'));
        }
    }
}
