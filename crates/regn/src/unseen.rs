//! The characters that show nothing (RFC 002, section 7.3, "Characters that show nothing").
//!
//! They are ordinary text, and the format accepts them. **But nobody is to sign or to seal
//! what they cannot see,** so regn says where a text holds one. The text is never changed.
//!
//! The list is the program's, and no part of the format: any release can correct it.

/// Says whether a character shows nothing. The joiners U+200C and U+200D and the variation
/// selectors are not on the list, because words and signs need them.
pub(crate) fn shows_nothing(character: char) -> bool {
    matches!(
        character,
        '\u{00AD}'
            | '\u{115F}'
            | '\u{1160}'
            | '\u{200B}'
            | '\u{2060}'..='\u{2064}'
            | '\u{206A}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FFA0}'
    )
}

/// Returns the sentence for the text of `key` where it holds such a character: how many, and
/// which, each code point once, in the order in which they first stand.
pub(crate) fn saying(key: &str, text: &str) -> Option<String> {
    let mut count = 0_usize;
    let mut which: Vec<String> = Vec::new();
    for character in text.chars().filter(|&character| shows_nothing(character)) {
        count = count.saturating_add(1);
        let point = format!("U+{:04X}", u32::from(character));
        if !which.contains(&point) {
            which.push(point);
        }
    }
    let characters = match count {
        0 => return None,
        1 => "character that shows",
        _ => "characters that show",
    };
    Some(format!(
        "The text of \"{key}\" holds {count} {characters} nothing: {}.",
        which.join(", ")
    ))
}
