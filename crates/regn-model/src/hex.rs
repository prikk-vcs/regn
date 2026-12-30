//! 32 bytes, written as 64 lower-case hexadecimal digits.

use core::fmt;

/// Returns the 32 bytes that `text` spells, or `None` where it is not exactly 64 lower-case
/// hexadecimal digits.
pub(crate) fn read(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 {
        return None;
    }
    let mut digits = text.chars().map(digit);
    let mut bytes = [0_u8; 32];
    for byte in &mut bytes {
        let high = digits.next()??;
        let low = digits.next()??;
        *byte = high.checked_mul(16)?.checked_add(low)?;
    }
    Some(bytes)
}

/// Returns the value of one lower-case hexadecimal digit.
fn digit(character: char) -> Option<u8> {
    if character.is_ascii_digit() || ('a'..='f').contains(&character) {
        character
            .to_digit(16)
            .and_then(|value| u8::try_from(value).ok())
    } else {
        None
    }
}

/// Writes 32 bytes as 64 lower-case hexadecimal digits.
pub(crate) fn write(bytes: &[u8; 32], formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    bytes
        .iter()
        .try_for_each(|byte| write!(formatter, "{byte:02x}"))
}
