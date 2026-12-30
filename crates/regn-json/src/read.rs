//! The reader.
//!
//! It reads a text from its start and stops at the first byte at which a fault is known.
//! Where two faults are known at one byte, it names the one that stands higher in [`KindOfFault`]:
//! that is the order of RFC 002, section 7.3, and a fault of the syntax comes last.

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::str::Chars;

use crate::{Member, Node, Number, Place, Value};

/// What a caller allows in a text.
///
/// Every bound is the caller's, but one. The reader calls itself once for each level of
/// nesting, so it goes no deeper than [`Options::MOST_LEVELS`], whatever a caller allows.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// The whole text must be an object. Else any value may be the whole text.
    pub whole_text_is_an_object: bool,
    /// Only objects, arrays and strings are values: a number, `true`, `false` or `null` is a
    /// fault at its first byte.
    pub only_text_values: bool,
    /// In a string, only the escapes `\"` and `\\` are allowed. Else every escape of JSON.
    pub only_the_two_escapes: bool,
    /// A key is made of lower-case ASCII letters, digits and `_`, and begins with a letter.
    /// The shape is asked of the spelling: a `\` in a key breaks it, whatever the escape
    /// stands for.
    pub keys_of_regns_shape: bool,
    /// Says which characters no string and no key may hold, as themselves or through an
    /// escape. It is also asked for a character that stands where an escape breaks.
    pub refused: fn(char) -> bool,
    /// The deepest level of nesting. The object or array that is the whole text is level 1.
    /// A bound above [`Options::MOST_LEVELS`] is taken as that.
    pub deepest_level: usize,
    /// The most members that an array may have. An object has no bound of its own: the
    /// length of the text bounds it.
    pub most_members_of_an_array: usize,
    /// The most bytes of the text that one string, or one key, stands for. It is no bound of
    /// the whole text.
    pub most_bytes_of_a_string: usize,
}

impl Options {
    /// The deepest level that the reader reads and the writer writes, whatever a caller
    /// allows. The calls of this crate go as deep as a value does, and no text may end the
    /// program through them.
    ///
    /// The number is chosen for a thread with a stack of the usual size, 2 MiB or more: 128
    /// levels were measured to need less than 512 KiB without optimisation. It gives no
    /// promise for a thread that was given less.
    pub const MOST_LEVELS: usize = 128;
}

/// What kind of fault a text has.
///
/// The order is the order in which two faults at one place are decided: the higher one is
/// named. **A character is one place:** every fault of a character is named at the byte at
/// which the character begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KindOfFault {
    /// The first character that is not white space is not `{`, where an object was asked for.
    NotAnObject,
    /// After the value that is the whole text stands something that is not white space. A
    /// number ends where its spelling ends: of `01` as a whole text, the `1` is text after
    /// the end.
    TextAfterTheEnd,
    /// A number, `true`, `false` or `null`, where only text values are allowed.
    ValueNotAllowed,
    /// An object has a key twice. Keys are compared as the texts that they stand for. The
    /// place is the closing quote of the second.
    KeyTwice,
    /// A key is not of regn's shape. The place is the first character that breaks the shape,
    /// or the closing quote of an empty key.
    KeyShape,
    /// An escape that is not allowed. The place is the character after the `\`.
    EscapeNotAllowed,
    /// A string or a key holds a character that the caller refuses.
    RefusedCharacter,
    /// An object or an array opens a level deeper than the caller's bound, or deeper than
    /// [`Options::MOST_LEVELS`].
    TooDeep,
    /// An array has more members than the caller's bound. The place is the first byte of the
    /// first member beyond it.
    TooMany,
    /// A string or a key stands for more bytes than the caller's bound. The place is the
    /// character, or the last character of the escape, that goes beyond it.
    TooLong,
    /// Anything else that is not JSON: a text that is empty or cut off, a missing or
    /// misplaced comma or colon, a key that is not a string, a raw control character.
    Syntax,
}

/// A fault of a text: its kind and its place. It holds no piece of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
    /// What kind of fault it is.
    pub kind: KindOfFault,
    /// Where the fault is known: the byte at which the character begins that shows it, or
    /// the end of the text.
    pub place: Place,
}

/// Reads `text` as one value of JSON, within what `options` allows.
///
/// # Errors
///
/// Returns the first fault of the text, with its place.
pub fn read(text: &str, options: &Options) -> Result<Node, Fault> {
    let mut reader = Reader {
        rest: text.chars(),
        place: Place::START,
        options,
    };
    reader.skip_white_space();
    let Some(first) = reader.peek() else {
        return Err(reader.fault(KindOfFault::Syntax));
    };
    if options.whole_text_is_an_object && first != '{' {
        return Err(reader.fault(KindOfFault::NotAnObject));
    }
    let whole = reader.value(1)?;
    reader.skip_white_space();
    if reader.peek().is_some() {
        return Err(reader.fault(KindOfFault::TextAfterTheEnd));
    }
    Ok(whole)
}

/// Says whether `spelling` is exactly one number of JSON.
pub(crate) fn spells_a_number(spelling: &str) -> bool {
    let mut reader = Reader {
        rest: spelling.chars(),
        place: Place::START,
        options: &NUMBERS,
    };
    reader.number().is_ok() && reader.peek().is_none()
}

/// The options under which the spelling of a number is checked. A number has no string and
/// no nesting, so nothing here is ever asked.
const NUMBERS: Options = Options {
    whole_text_is_an_object: false,
    only_text_values: false,
    only_the_two_escapes: false,
    keys_of_regns_shape: false,
    refused: nothing_is_refused,
    deepest_level: 0,
    most_members_of_an_array: 0,
    most_bytes_of_a_string: 0,
};

/// Refuses no character.
fn nothing_is_refused(_: char) -> bool {
    false
}

/// Says whether a character is white space between the values of JSON.
fn is_white_space(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\n' | '\r')
}

/// Says whether a character may stand at this place of a key of regn's shape.
fn fits_the_shape(character: char, first: bool) -> bool {
    character.is_ascii_lowercase() || (!first && (character.is_ascii_digit() || character == '_'))
}

/// A text that is being read, and the place of its next character.
struct Reader<'text, 'options> {
    /// What is left of the text.
    rest: Chars<'text>,
    /// The place of the next character.
    place: Place,
    /// What the caller allows.
    options: &'options Options,
}

impl Reader<'_, '_> {
    /// Returns the next character and leaves it where it is.
    fn peek(&self) -> Option<char> {
        self.rest.clone().next()
    }

    /// Takes the next character.
    fn take(&mut self) -> Option<char> {
        let character = self.rest.next()?;
        self.place = self.place.after(character);
        Some(character)
    }

    /// Returns a fault of this kind at the place of the next character.
    fn fault(&self, kind: KindOfFault) -> Fault {
        Fault {
            kind,
            place: self.place,
        }
    }

    /// Takes white space until something else follows.
    fn skip_white_space(&mut self) {
        while self.peek().is_some_and(is_white_space) {
            self.take();
        }
    }

    /// Returns the fault that is known at the first byte of a value, if there is one: a value
    /// that is not allowed, or a level that is too deep. `level` is the level that an object
    /// or an array would open here.
    fn fault_at_the_start_of_a_value(&self, level: usize) -> Option<KindOfFault> {
        match self.peek()? {
            '-' | '0'..='9' | 't' | 'f' | 'n' if self.options.only_text_values => {
                Some(KindOfFault::ValueNotAllowed)
            }
            '{' | '[' if level > self.options.deepest_level.min(Options::MOST_LEVELS) => {
                Some(KindOfFault::TooDeep)
            }
            _ => None,
        }
    }

    /// Reads one value. `level` is the level that an object or an array would open here.
    fn value(&mut self, level: usize) -> Result<Node, Fault> {
        let place = self.place;
        if let Some(kind) = self.fault_at_the_start_of_a_value(level) {
            return Err(Fault { kind, place });
        }
        let value = match self.peek() {
            Some('{') => self.object(level)?,
            Some('[') => self.array(level)?,
            Some('"') => {
                self.take();
                Value::String(self.string(false)?.0)
            }
            Some('-' | '0'..='9') => Value::Number(self.number()?),
            Some('t') => self.word("true", Value::True)?,
            Some('f') => self.word("false", Value::False)?,
            Some('n') => self.word("null", Value::Null)?,
            _ => {
                return Err(Fault {
                    kind: KindOfFault::Syntax,
                    place,
                });
            }
        };
        Ok(Node { place, value })
    }

    /// Reads an object, from its opening brace.
    fn object(&mut self, level: usize) -> Result<Value, Fault> {
        let inner = level.saturating_add(1);
        let mut members = Vec::new();
        let mut keys = BTreeSet::new();
        self.take();
        self.skip_white_space();
        if self.peek() == Some('}') {
            self.take();
            return Ok(Value::Object(members));
        }
        loop {
            let key_place = self.place;
            if self.take() != Some('"') {
                return Err(Fault {
                    kind: KindOfFault::Syntax,
                    place: key_place,
                });
            }
            let (key, closing) = self.string(true)?;
            if !keys.insert(key.clone()) {
                return Err(Fault {
                    kind: KindOfFault::KeyTwice,
                    place: closing,
                });
            }
            self.skip_white_space();
            let colon = self.place;
            if self.take() != Some(':') {
                return Err(Fault {
                    kind: KindOfFault::Syntax,
                    place: colon,
                });
            }
            self.skip_white_space();
            let value = self.value(inner)?;
            members.push(Member {
                key,
                key_place,
                value,
            });
            self.skip_white_space();
            let next = self.place;
            match self.take() {
                Some(',') => self.skip_white_space(),
                Some('}') => return Ok(Value::Object(members)),
                _ => {
                    return Err(Fault {
                        kind: KindOfFault::Syntax,
                        place: next,
                    });
                }
            }
        }
    }

    /// Reads an array, from its opening bracket.
    fn array(&mut self, level: usize) -> Result<Value, Fault> {
        let inner = level.saturating_add(1);
        let mut members = Vec::new();
        self.take();
        self.skip_white_space();
        if self.peek() == Some(']') {
            self.take();
            return Ok(Value::Array(members));
        }
        loop {
            // One member too many is known at its first byte, if a value begins there. A
            // fault that the start of that value has by itself stands higher, and is named.
            let begins_a_value = matches!(
                self.peek(),
                Some('{' | '[' | '"' | '-' | '0'..='9' | 't' | 'f' | 'n')
            );
            if begins_a_value && members.len() >= self.options.most_members_of_an_array {
                let kind = self
                    .fault_at_the_start_of_a_value(inner)
                    .unwrap_or(KindOfFault::TooMany);
                return Err(self.fault(kind));
            }
            members.push(self.value(inner)?);
            self.skip_white_space();
            let next = self.place;
            match self.take() {
                Some(',') => self.skip_white_space(),
                Some(']') => return Ok(Value::Array(members)),
                _ => {
                    return Err(Fault {
                        kind: KindOfFault::Syntax,
                        place: next,
                    });
                }
            }
        }
    }

    /// Reads a string or a key, after its opening quote. Returns the text that it stands for,
    /// and the place of its closing quote.
    fn string(&mut self, is_key: bool) -> Result<(String, Place), Fault> {
        let shaped = is_key && self.options.keys_of_regns_shape;
        let mut text = String::new();
        loop {
            let place = self.place;
            let Some(character) = self.take() else {
                return Err(Fault {
                    kind: KindOfFault::Syntax,
                    place,
                });
            };
            let (stands_for, last) = match character {
                '"' if shaped && text.is_empty() => {
                    return Err(Fault {
                        kind: KindOfFault::KeyShape,
                        place,
                    });
                }
                '"' => return Ok((text, place)),
                other if shaped && !fits_the_shape(other, text.is_empty()) => {
                    return Err(Fault {
                        kind: KindOfFault::KeyShape,
                        place,
                    });
                }
                '\\' => self.escape()?,
                '\u{0000}'..='\u{001F}' => {
                    // A control character cannot stand here as itself. Where the caller
                    // does not refuse it, that is a fault of the syntax, which comes last:
                    // a string that it would make too long is too long.
                    let fault = self.wrong_in_a_string(Some(character), place);
                    let length = text.len().saturating_add(character.len_utf8());
                    if fault.kind == KindOfFault::Syntax
                        && length > self.options.most_bytes_of_a_string
                    {
                        return Err(Fault {
                            kind: KindOfFault::TooLong,
                            place,
                        });
                    }
                    return Err(fault);
                }
                plain => (plain, place),
            };
            if (self.options.refused)(stands_for) {
                return Err(Fault {
                    kind: KindOfFault::RefusedCharacter,
                    place: last,
                });
            }
            text.push(stands_for);
            if text.len() > self.options.most_bytes_of_a_string {
                return Err(Fault {
                    kind: KindOfFault::TooLong,
                    place: last,
                });
            }
        }
    }

    /// Returns the fault for something that may not stand at this place of a string: the
    /// caller's refusal where the caller refuses that character, and else a fault of the
    /// syntax.
    fn wrong_in_a_string(&self, character: Option<char>, place: Place) -> Fault {
        let kind = if character.is_some_and(self.options.refused) {
            KindOfFault::RefusedCharacter
        } else {
            KindOfFault::Syntax
        };
        Fault { kind, place }
    }

    /// Reads an escape, after its `\`. Returns the character that it stands for, and the
    /// place of the escape's last character.
    fn escape(&mut self) -> Result<(char, Place), Fault> {
        let place = self.place;
        let character = self.take();
        if self.options.only_the_two_escapes {
            return match character {
                Some(same @ ('"' | '\\')) => Ok((same, place)),
                Some(_) => Err(Fault {
                    kind: KindOfFault::EscapeNotAllowed,
                    place,
                }),
                None => Err(Fault {
                    kind: KindOfFault::Syntax,
                    place,
                }),
            };
        }
        let stands_for = match character {
            Some(same @ ('"' | '\\' | '/')) => same,
            Some('b') => '\u{0008}',
            Some('f') => '\u{000C}',
            Some('n') => '\n',
            Some('r') => '\r',
            Some('t') => '\t',
            Some('u') => return self.escape_by_number(),
            other => return Err(self.wrong_in_a_string(other, place)),
        };
        Ok((stands_for, place))
    }

    /// Reads the rest of a `\uXXXX` escape, after its `u`, and the second half where the
    /// first is the first half of a pair.
    fn escape_by_number(&mut self) -> Result<(char, Place), Fault> {
        let (first, mut last) = self.four_digits()?;
        let mut code = first;
        if (0xD800..=0xDBFF).contains(&first) {
            for expected in ['\\', 'u'] {
                let place = self.place;
                let character = self.take();
                if character != Some(expected) {
                    return Err(self.wrong_in_a_string(character, place));
                }
            }
            let (second, end) = self.four_digits()?;
            if !(0xDC00..=0xDFFF).contains(&second) {
                return Err(Fault {
                    kind: KindOfFault::Syntax,
                    place: end,
                });
            }
            let high = first.saturating_sub(0xD800).saturating_mul(0x400);
            code = high
                .saturating_add(second.saturating_sub(0xDC00))
                .saturating_add(0x1_0000);
            last = end;
        }
        // A half of a pair that stands alone is no character.
        match char::from_u32(code) {
            Some(stands_for) => Ok((stands_for, last)),
            None => Err(Fault {
                kind: KindOfFault::Syntax,
                place: last,
            }),
        }
    }

    /// Reads four hexadecimal digits. Returns their number, and the place of the last.
    fn four_digits(&mut self) -> Result<(u32, Place), Fault> {
        let mut number: u32 = 0;
        let mut last = self.place;
        for _ in 0..4 {
            last = self.place;
            let character = self.take();
            let Some(digit) = character.and_then(|digit| digit.to_digit(16)) else {
                return Err(self.wrong_in_a_string(character, last));
            };
            number = number.saturating_mul(16).saturating_add(digit);
        }
        Ok((number, last))
    }

    /// Reads a number, and keeps its spelling.
    fn number(&mut self) -> Result<Number, Fault> {
        let mut spelling = String::new();
        if self.peek() == Some('-') {
            self.keep(&mut spelling);
        }
        match self.peek() {
            Some('0') => self.keep(&mut spelling),
            Some('1'..='9') => self.keep_digits(&mut spelling),
            _ => return Err(self.fault(KindOfFault::Syntax)),
        }
        if self.peek() == Some('.') {
            self.keep(&mut spelling);
            self.one_digit_or_more(&mut spelling)?;
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            self.keep(&mut spelling);
            if matches!(self.peek(), Some('+' | '-')) {
                self.keep(&mut spelling);
            }
            self.one_digit_or_more(&mut spelling)?;
        }
        Ok(Number(spelling))
    }

    /// Takes the next character into a spelling.
    fn keep(&mut self, spelling: &mut String) {
        if let Some(character) = self.take() {
            spelling.push(character);
        }
    }

    /// Takes digits into a spelling until something else follows.
    fn keep_digits(&mut self, spelling: &mut String) {
        while matches!(self.peek(), Some('0'..='9')) {
            self.keep(spelling);
        }
    }

    /// Takes digits into a spelling, and names a fault where none stands here.
    fn one_digit_or_more(&mut self, spelling: &mut String) -> Result<(), Fault> {
        if !matches!(self.peek(), Some('0'..='9')) {
            return Err(self.fault(KindOfFault::Syntax));
        }
        self.keep_digits(spelling);
        Ok(())
    }

    /// Reads one of the three words of JSON, and returns its value.
    fn word(&mut self, word: &str, value: Value) -> Result<Value, Fault> {
        for expected in word.chars() {
            let place = self.place;
            if self.take() != Some(expected) {
                return Err(Fault {
                    kind: KindOfFault::Syntax,
                    place,
                });
            }
        }
        Ok(value)
    }
}
