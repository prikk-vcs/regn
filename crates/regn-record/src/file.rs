//! One statement file: its name, its bytes and the strict form (RFC 002, sections 7.2, 7.3
//! and steps 1 and 2 of section 7.11). The fields are step 3, in `fields`.

use regn_json::{KindOfFault, Options};
use regn_model::{Envelope, Format, Statement, StatementId, no_string_may_hold};

use crate::{Refusal, RefusalId, fields};

/// The most bytes of a statement file.
pub(crate) const MOST_BYTES: usize = 16_384;

/// The most members that a list of a statement file may have: the strict form's bound, which
/// stands above the bound of every field.
pub const MOST_MEMBERS_OF_A_LIST: usize = 64;

/// What the strict form allows (section 7.3).
const STRICT: Options = Options {
    whole_text_is_an_object: true,
    only_text_values: true,
    only_the_two_escapes: true,
    keys_of_regns_shape: true,
    refused: no_string_may_hold,
    deepest_level: 8,
    most_members_of_an_array: MOST_MEMBERS_OF_A_LIST,
    most_bytes_of_a_string: 1024,
};

/// A file that is not refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Accepted {
    /// A file in `regn-statement-v0` that follows the form.
    Statement(Statement),
    /// A file in a format that this regn does not know. Its strict form and its envelope were
    /// checked, and nothing more of it was read (section 9).
    Envelope(Envelope),
}

/// Reads one statement file from its name, such as `contribution-0000000000000003.json`, and
/// its bytes.
///
/// # Errors
///
/// Returns the one refusal of the file: the first that arises in the order of RFC 002,
/// section 7.11.
pub fn read_file(name: &str, bytes: &[u8]) -> Result<Accepted, Refusal> {
    if !is_permitted_name(name) {
        return Err(Refusal::of_the_entry(RefusalId::BadFileName));
    }
    read_bytes(bytes).1
}

/// Returns the text of one value that a statement file is to hold, such as the value of an
/// option of `regn write`.
///
/// # Errors
///
/// Returns the id that a file would get which held the value, by the rules of section 7.3 for
/// bytes and for strings: `not-utf-8`, or else the first of `hidden-character` and `too-long`
/// in the text. The rules of the field that the value is for are not looked at.
pub fn check_value(value: &[u8]) -> Result<&str, RefusalId> {
    let text = std::str::from_utf8(value).map_err(|_| RefusalId::NotUtf8)?;
    // The value as a file holds it: the two characters that have an escape are escaped.
    let escaped = text.replace('\\', r"\\").replace('"', r#"\""#);
    match regn_json::read(&format!(r#"{{"value":"{escaped}"}}"#), &STRICT) {
        Ok(_) => Ok(text),
        Err(fault) => Err(id_of(fault.kind)),
    }
}

/// Says whether a file under `statements/` may have this name (section 7.2).
pub(crate) fn is_permitted_name(name: &str) -> bool {
    name.strip_suffix(".json").is_some_and(|stem| {
        (1..=StatementId::MOST_BYTES_OF_THE_NAME).contains(&stem.len())
            && stem
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    })
}

/// Reads the bytes of a file whose name is permitted. Returns beside the result the name of
/// the file's format, where the file passed steps 1 and 2 and the value has the shape of one.
///
/// Of a file that is too large, the first `MOST_BYTES + 1` bytes are enough.
pub(crate) fn read_bytes(bytes: &[u8]) -> (Option<Format>, Result<Accepted, Refusal>) {
    let refused = |id| (None, Err(Refusal::of_the_entry(id)));
    if bytes.len() > MOST_BYTES {
        return refused(RefusalId::TooLarge);
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return refused(RefusalId::NotUtf8);
    };
    if text.starts_with('\u{FEFF}') {
        return refused(RefusalId::ByteOrderMark);
    }
    match regn_json::read(text, &STRICT) {
        Ok(whole) => fields::read(&whole),
        Err(fault) => (None, Err(Refusal::at(id_of(fault.kind), fault.place))),
    }
}

/// Returns the refusal id of a fault of the reader.
fn id_of(kind: KindOfFault) -> RefusalId {
    match kind {
        KindOfFault::NotAnObject => RefusalId::NotAnObject,
        KindOfFault::TextAfterTheEnd => RefusalId::TextAfterTheEnd,
        KindOfFault::ValueNotAllowed => RefusalId::NotATextValue,
        KindOfFault::KeyTwice => RefusalId::DuplicateKey,
        KindOfFault::KeyShape => RefusalId::BadKey,
        KindOfFault::EscapeNotAllowed => RefusalId::BadEscape,
        KindOfFault::RefusedCharacter => RefusalId::HiddenCharacter,
        KindOfFault::TooDeep => RefusalId::TooDeep,
        KindOfFault::TooMany => RefusalId::TooMany,
        KindOfFault::TooLong => RefusalId::TooLong,
        KindOfFault::Syntax => RefusalId::NotJson,
    }
}
