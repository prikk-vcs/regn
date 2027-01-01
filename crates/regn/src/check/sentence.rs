//! The one sentence for an entry that does not follow the form. Each says what was found and
//! not what to do, holds no piece of a file's text, and is ASCII.
//!
//! The sentence of a refusal id is worded from the row of RFC 002 that defines the id. Its
//! wording may change between versions: a program compares the id.

use regn_record::RefusalId;

use super::Judged;
use crate::text::quoted_whole;

/// Returns the sentence for what does not follow the form, or `None` for what does.
pub(crate) fn of(judged: Judged<'_>) -> Option<String> {
    match judged {
        Judged::Follows(_) => None,
        // The name of a format has its shape and no more: it is shown as text, and whole. By
        // that shape it is ASCII, and the mark of a cut is not.
        Judged::UnknownFormat(envelope) => Some(format!(
            "It is written in a format that this regn does not know, {}. Only its strict form \
             and its envelope were checked.",
            quoted_whole(&envelope.format().to_string())
        )),
        Judged::Refused(refusal) => Some(of_the_id(refusal.id()).to_owned()),
        Judged::NotRead => Some("regn could not read it.".to_owned()),
    }
}

/// Returns the sentence of a refusal id.
pub(crate) fn of_the_id(id: RefusalId) -> &'static str {
    match id {
        RefusalId::NotAPlainFile => {
            "It is neither a plain file nor a plain folder; it may be a link. It was not opened."
        }
        RefusalId::StrayFile => {
            "\".regn\" is a folder that may hold nothing but the folder \"statements\", which may \
             hold nothing but plain files."
        }
        RefusalId::BadFileName => {
            "A statement file's name is 1 to 64 lower-case letters, digits and \"-\", then \
             \".json\"."
        }
        RefusalId::TooLarge => "The file has more than 16,384 bytes.",
        RefusalId::NotUtf8 => "The file is not UTF-8.",
        RefusalId::ByteOrderMark => "The file begins with a byte order mark.",
        RefusalId::NotJson => "The text is not JSON.",
        RefusalId::NotAnObject => "The text is not one object.",
        RefusalId::TextAfterTheEnd => "Something other than white space follows the object.",
        RefusalId::NotATextValue => "A value is a number, true, false or null.",
        RefusalId::DuplicateKey => "An object holds a key twice.",
        RefusalId::BadKey => {
            "A key is not made of lower-case letters, digits and \"_\" with a letter first."
        }
        RefusalId::BadEscape => "A string holds an escape other than \\\" and \\\\.",
        RefusalId::HiddenCharacter => "A string holds a character that no string may hold.",
        RefusalId::TooDeep => "Objects and lists are nested more than 8 levels deep.",
        RefusalId::TooMany => "A list has more than 64 members.",
        RefusalId::TooLong => "A string is longer than 1,024 bytes.",
        RefusalId::BadFormat => {
            "\"format\" is absent, or is not \"regn-statement-v\" followed by digits."
        }
        RefusalId::UnknownKind => {
            "\"kind\" is absent, is no text, or names no kind of statement of the format."
        }
        RefusalId::BadStatementId => {
            "\"record\", \"replaces\" or \"of\" does not have the form of a statement id."
        }
        RefusalId::BadPublicKey => "A public key is not 64 lower-case hexadecimal digits.",
        RefusalId::NamesWhatPrikkKnows => {
            "A key is named \"signature\", \"signed_at\" or \"id\": that is for Prikk to know, \
             and no statement says it."
        }
        RefusalId::NeitherRootNorSuccessor => {
            "A project statement has one of \"record\" and \"replaces\" without the other."
        }
        RefusalId::MissingKey => "A key that is required here is absent.",
        RefusalId::UnknownKey => "A key stands where the format defines no such key.",
        RefusalId::BadMaintainers => "\"maintainers\" is not a list of 1 to 8 keys, each once.",
        RefusalId::BadText => {
            "\"name\" or \"about\" is no text, is empty, or is longer than its bound."
        }
        RefusalId::BadLink => {
            "A link is not \"https://\" and more, at most 512 bytes, in printable ASCII without \
             a space."
        }
        RefusalId::BadLinks => "\"links\" is not a list of 1 to 4 links.",
        RefusalId::BadSubject => {
            "\"subject\" has none of its forms, or names the speaker's own key."
        }
        RefusalId::BadWork => "\"work\" is not 1 to 32 lower-case letters, digits and \"-\".",
        RefusalId::BadPeriod => {
            "\"period\" is not YYYY, YYYY-MM or YYYY-MM/YYYY-MM with the last month not before \
             the first."
        }
        RefusalId::BadPatchId => "A patch id is not 64 lower-case hexadecimal digits.",
        RefusalId::BadEvidence => {
            "\"evidence\" is not a list of 1 to 16 pointers of its two forms."
        }
    }
}
