//! Step 3 of reading a statement file: the fields (RFC 002, sections 7.4 to 7.8, 7.11 and 9).
//!
//! **Every row that a file breaks is noted, with its place.** The file then gets the row that
//! stands first in the table of section 7.11, and of that row the first place in the text. So
//! the order is a matter of the ids, and not of which check happens to run first.

use regn_json::{Member, Node, Place, Value};
use regn_model::{
    About, Contribution, Envelope, Evidence, Format, KindOfStatement, KindOfWork, Link, Links,
    Maintainers, Name, PatchId, Period, Pointer, Project, PublicKey, RecordId, Shape, Statement,
    StatementId, Subject, Withdrawal,
};

use crate::{Accepted, Refusal, RefusalId};

/// The keys that name what Prikk already knows (section 7.4).
const WHAT_PRIKK_KNOWS: [&str; 3] = ["signature", "signed_at", "id"];

/// Reads the fields of a text that follows the strict form. Returns beside the result the
/// name of the file's format, where the value has the shape of one.
pub(crate) fn read(whole: &Node) -> (Option<Format>, Result<Accepted, Refusal>) {
    let Value::Object(members) = &whole.value else {
        // The strict form lets nothing else be the whole text.
        let refusal = Refusal::at(RefusalId::NotAnObject, whole.place);
        return (None, Err(refusal));
    };
    let file = Object {
        place: whole.place,
        members,
    };
    match format_of(file) {
        Ok(format) => (Some(format.clone()), of_a_format(whole, file, format)),
        Err(refusal) => (None, Err(refusal)),
    }
}

/// Reads `format`, which every file has.
fn format_of(file: Object<'_>) -> Result<Format, Refusal> {
    let Some(node) = file.value("format") else {
        return Err(Refusal::at(RefusalId::BadFormat, file.place));
    };
    text(node)
        .and_then(Format::new)
        .ok_or_else(|| Refusal::at(RefusalId::BadFormat, node.place))
}

/// Reads `kind`, and then the file as its format asks.
fn of_a_format(whole: &Node, file: Object<'_>, format: Format) -> Result<Accepted, Refusal> {
    let Some(node) = file.value("kind") else {
        return Err(Refusal::at(RefusalId::UnknownKind, file.place));
    };
    let unknown_kind = || Refusal::at(RefusalId::UnknownKind, node.place);
    let kind = text(node).ok_or_else(unknown_kind)?;
    if format == Format::v0() {
        let kind = KindOfStatement::new(kind).ok_or_else(unknown_kind)?;
        statement(whole, file, kind).map(Accepted::Statement)
    } else {
        envelope(file, format, kind).map(Accepted::Envelope)
    }
}

/// Reads the envelope of a file in a format that this regn does not know, and nothing more.
fn envelope(file: Object<'_>, format: Format, kind: &str) -> Result<Envelope, Refusal> {
    let mut noted = Noted::default();
    let shared = Shared::of(file, &mut noted);
    noted.refuse()?;
    let Some(mut envelope) = Envelope::new(format, kind) else {
        // The strict form has refused every character that an envelope refuses.
        return Err(Refusal::at(RefusalId::HiddenCharacter, file.place));
    };
    envelope.record = shared.record;
    envelope.speaker = shared.speaker;
    envelope.replaces = shared.replaces;
    envelope.of = shared.of;
    Ok(envelope)
}

/// Reads a file in `regn-statement-v0` whose kind is one of the format.
fn statement(whole: &Node, file: Object<'_>, kind: KindOfStatement) -> Result<Statement, Refusal> {
    let mut noted = Noted::default();
    let shared = Shared::of(file, &mut noted);
    note_what_prikk_knows(whole, &mut noted);
    note_keys_of_the_file(file, kind, &mut noted);
    let statement = match kind {
        KindOfStatement::Project => project(file, shared, &mut noted),
        KindOfStatement::Contribution => contribution(file, shared, &mut noted),
        KindOfStatement::Withdrawal => withdrawal(shared),
    };
    noted.refuse()?;
    // Where no row is broken, every required value was read.
    statement.ok_or_else(|| Refusal::at(RefusalId::MissingKey, file.place))
}

/// Notes the rows on the keys at the top of the file: the shape of a `project` statement,
/// a required key that is absent, and a key that this kind of statement does not have.
fn note_keys_of_the_file(file: Object<'_>, kind: KindOfStatement, noted: &mut Noted) {
    let (required, defined): (&[&str], &[&str]) = match kind {
        KindOfStatement::Project => (
            &["speaker", "name", "maintainers"],
            &[
                "format",
                "kind",
                "record",
                "speaker",
                "replaces",
                "name",
                "maintainers",
                "about",
                "links",
            ],
        ),
        KindOfStatement::Contribution => (
            &["record", "speaker", "subject", "work"],
            &[
                "format", "kind", "record", "speaker", "replaces", "subject", "work", "about",
                "period", "evidence",
            ],
        ),
        KindOfStatement::Withdrawal => (
            &["record", "speaker", "of"],
            &["format", "kind", "record", "speaker", "of"],
        ),
    };
    if kind == KindOfStatement::Project {
        // A root has neither of the two keys, and a successor has both.
        if let (Some(one), None) | (None, Some(one)) =
            (file.member("record"), file.member("replaces"))
        {
            noted.note(RefusalId::NeitherRootNorSuccessor, one.key_place);
        }
    }
    if required.iter().any(|key| file.member(key).is_none()) {
        noted.note(RefusalId::MissingKey, file.place);
    }
    for member in file.members {
        if !defined.contains(&member.key.as_str()) {
            noted.note(RefusalId::UnknownKey, member.key_place);
        } else if !matches!(member.key.as_str(), "subject" | "evidence") {
            // The format defines a text or a list of texts here, and so no key below.
            note_every_key_below(&member.value, noted);
        }
    }
}

/// Reads a `project` statement. `None` where a value that it needs could not be read.
fn project(file: Object<'_>, shared: Shared, noted: &mut Noted) -> Option<Statement> {
    let name = noted.optional(file.value("name"), RefusalId::BadText, |text| {
        Name::new(text).ok()
    });
    let maintainers = file
        .value("maintainers")
        .and_then(|node| maintainers(node, noted));
    let about = about(file, noted);
    let links = match file.value("links") {
        Some(node) => links(node, noted),
        None => Some(Links::default()),
    };
    let shape = match (shared.record, shared.replaces) {
        (None, None) => Some(Shape::Root),
        (Some(record), Some(replaces)) => Some(Shape::Successor { record, replaces }),
        _ => None,
    };
    Some(Statement::Project(Project {
        speaker: shared.speaker?,
        shape: shape?,
        name: name?,
        maintainers: maintainers?,
        about,
        links: links?,
    }))
}

/// Reads a `contribution`. `None` where a value that it needs could not be read.
fn contribution(file: Object<'_>, shared: Shared, noted: &mut Noted) -> Option<Statement> {
    let subject = file
        .value("subject")
        .and_then(|node| subject(node, shared.speaker, noted));
    let work = noted.optional(file.value("work"), RefusalId::BadWork, KindOfWork::new);
    let about = about(file, noted);
    let period = noted.optional(file.value("period"), RefusalId::BadPeriod, Period::new);
    let evidence = match file.value("evidence") {
        Some(node) => evidence(node, noted),
        None => Some(Evidence::default()),
    };
    Some(Statement::Contribution(Contribution {
        record: shared.record?,
        speaker: shared.speaker?,
        replaces: shared.replaces,
        subject: subject?,
        work: work?,
        about,
        period,
        evidence: evidence?,
    }))
}

/// Reads a `withdrawal`. `None` where a value that it needs could not be read.
fn withdrawal(shared: Shared) -> Option<Statement> {
    Some(Statement::Withdrawal(Withdrawal {
        record: shared.record?,
        speaker: shared.speaker?,
        of: shared.of?,
    }))
}

/// Reads `about`, which a `project` statement and a contribution may have.
fn about(file: Object<'_>, noted: &mut Noted) -> Option<About> {
    noted.optional(file.value("about"), RefusalId::BadText, |text| {
        About::new(text).ok()
    })
}

/// Reads `maintainers`: 1 to 8 public keys, none twice.
fn maintainers(node: &Node, noted: &mut Noted) -> Option<Maintainers> {
    let members = noted.list(node, RefusalId::BadMaintainers, Maintainers::MOST)?;
    let mut keys = Vec::new();
    for member in members {
        if let Some(key) = noted.value(member, RefusalId::BadPublicKey, PublicKey::new) {
            if keys.contains(&key) {
                noted.note(RefusalId::BadMaintainers, member.place);
            }
            keys.push(key);
        }
    }
    Maintainers::new(keys)
}

/// Reads `links`: 1 to 4 links.
fn links(node: &Node, noted: &mut Noted) -> Option<Links> {
    let members = noted.list(node, RefusalId::BadLinks, Links::MOST)?;
    let links = members
        .iter()
        .filter_map(|member| noted.value(member, RefusalId::BadLink, Link::new))
        .collect();
    Links::new(links)
}

/// Reads `evidence`: 1 to 16 pointers.
fn evidence(node: &Node, noted: &mut Noted) -> Option<Evidence> {
    let Value::Array(_) = node.value else {
        note_every_key_below(node, noted);
        noted.note(RefusalId::BadEvidence, node.place);
        return None;
    };
    let members = noted.list(node, RefusalId::BadEvidence, Evidence::MOST)?;
    let pointers = members
        .iter()
        .filter_map(|member| pointer(member, noted))
        .collect();
    Evidence::new(pointers)
}

/// Reads one pointer of `evidence`: `patch` or `link`.
fn pointer(node: &Node, noted: &mut Noted) -> Option<Pointer> {
    let Value::Object(members) = &node.value else {
        note_every_key_below(node, noted);
        noted.note(RefusalId::BadEvidence, node.place);
        return None;
    };
    let object = Object {
        place: node.place,
        members,
    };
    let (key, form) = noted.form(object, RefusalId::BadEvidence, |is| match is {
        "patch" => Some(("patch_id", PointerForm::Patch)),
        "link" => Some(("to", PointerForm::Link)),
        _ => None,
    })?;
    object.note_keys_beyond(key, noted);
    let Some(value) = object.value(key) else {
        noted.note(RefusalId::BadEvidence, node.place);
        return None;
    };
    match form {
        PointerForm::Patch => noted
            .value(value, RefusalId::BadPatchId, PatchId::new)
            .map(Pointer::Patch),
        PointerForm::Link => noted
            .value(value, RefusalId::BadLink, Link::new)
            .map(Pointer::Link),
    }
}

/// The two forms of a pointer.
enum PointerForm {
    /// A patch of Prikk.
    Patch,
    /// A link.
    Link,
}

/// Reads `subject`. `speaker` is the file's speaker, where it could be read.
fn subject(node: &Node, speaker: Option<PublicKey>, noted: &mut Noted) -> Option<Subject> {
    let Value::Object(members) = &node.value else {
        note_every_key_below(node, noted);
        noted.note(RefusalId::BadSubject, node.place);
        return None;
    };
    let object = Object {
        place: node.place,
        members,
    };
    let form = noted.form(object, RefusalId::BadSubject, |is| match is {
        "speaker" => Some(Some(Subject::Speaker)),
        "unnamed" => Some(Some(Subject::Unnamed)),
        "key" => Some(None),
        _ => None,
    })?;
    if let Some(subject) = form {
        object.note_keys_beyond("is", noted);
        return Some(subject);
    }
    object.note_keys_beyond("public_key", noted);
    let Some(value) = object.value("public_key") else {
        noted.note(RefusalId::BadSubject, node.place);
        return None;
    };
    let subject = Subject::Key(noted.value(value, RefusalId::BadPublicKey, PublicKey::new)?);
    if speaker.is_some_and(|speaker| subject.is_given_as_the_key_of(speaker)) {
        noted.note(RefusalId::BadSubject, value.place);
    }
    Some(subject)
}

/// Returns the text of a value that is a string.
fn text(node: &Node) -> Option<&str> {
    match &node.value {
        Value::String(text) => Some(text),
        _ => None,
    }
}

/// Calls `each` for every member of every object in `node`, at any depth. The strict form
/// has bounded the depth.
fn every_member(node: &Node, each: &mut impl FnMut(&Member)) {
    match &node.value {
        Value::Object(members) => {
            for member in members {
                each(member);
                every_member(&member.value, each);
            }
        }
        Value::Array(members) => {
            for member in members {
                every_member(member, each);
            }
        }
        _ => {}
    }
}

/// Notes every key in `node`, at any depth, as a key that the format does not define: for a
/// value at a place where the format defines no object.
fn note_every_key_below(node: &Node, noted: &mut Noted) {
    every_member(node, &mut |member| {
        noted.note(RefusalId::UnknownKey, member.key_place);
    });
}

/// Notes every key in the file, at any depth, that names what Prikk knows.
fn note_what_prikk_knows(whole: &Node, noted: &mut Noted) {
    every_member(whole, &mut |member| {
        if WHAT_PRIKK_KNOWS.contains(&member.key.as_str()) {
            noted.note(RefusalId::NamesWhatPrikkKnows, member.key_place);
        }
    });
}

/// An object of the file: where it begins, and its members.
#[derive(Clone, Copy)]
struct Object<'file> {
    /// The place of its opening brace.
    place: Place,
    /// Its members, none of whose keys stands twice.
    members: &'file [Member],
}

impl<'file> Object<'file> {
    /// Returns the member with this key.
    fn member(self, key: &str) -> Option<&'file Member> {
        self.members.iter().find(|member| member.key == key)
    }

    /// Returns the value of the member with this key.
    fn value(self, key: &str) -> Option<&'file Node> {
        self.member(key).map(|member| &member.value)
    }

    /// Notes, for a subject or a pointer of a known form, every key beyond `is` and `key`,
    /// and every key below the values of those two.
    fn note_keys_beyond(self, key: &str, noted: &mut Noted) {
        for member in self.members {
            if member.key == "is" || member.key == key {
                note_every_key_below(&member.value, noted);
            } else {
                noted.note(RefusalId::UnknownKey, member.key_place);
            }
        }
    }
}

/// The values of the envelope that the two readings share.
struct Shared {
    /// `record`, where it is there and is a statement id.
    record: Option<RecordId>,
    /// `speaker`, where it is there and is a public key.
    speaker: Option<PublicKey>,
    /// `replaces`, where it is there and is a statement id.
    replaces: Option<StatementId>,
    /// `of`, where it is there and is a statement id.
    of: Option<StatementId>,
}

impl Shared {
    /// Reads the four keys, and notes each value that has not its form.
    fn of(file: Object<'_>, noted: &mut Noted) -> Self {
        let id = RefusalId::BadStatementId;
        Self {
            record: noted.optional(file.value("record"), id, RecordId::new),
            speaker: noted.optional(
                file.value("speaker"),
                RefusalId::BadPublicKey,
                PublicKey::new,
            ),
            replaces: noted.optional(file.value("replaces"), id, StatementId::new),
            of: noted.optional(file.value("of"), id, StatementId::new),
        }
    }
}

/// The one refusal that a file gets, of all that were noted so far.
#[derive(Default)]
struct Noted(Option<(RefusalId, Place)>);

impl Noted {
    /// Notes that the row `id` is broken at `place`.
    fn note(&mut self, id: RefusalId, place: Place) {
        let first = self
            .0
            .is_none_or(|(held, at)| (id, place.offset) < (held, at.offset));
        if first {
            self.0 = Some((id, place));
        }
    }

    /// Gives the refusal, where a row was noted.
    fn refuse(&self) -> Result<(), Refusal> {
        match self.0 {
            Some((id, place)) => Err(Refusal::at(id, place)),
            None => Ok(()),
        }
    }

    /// Reads a text with `read`, and notes `id` where the value is no text or `read` refuses
    /// it.
    fn value<T>(
        &mut self,
        node: &Node,
        id: RefusalId,
        read: impl FnOnce(&str) -> Option<T>,
    ) -> Option<T> {
        let value = text(node).and_then(read);
        if value.is_none() {
            self.note(id, node.place);
        }
        value
    }

    /// As [`Noted::value`], for a value that may be absent.
    fn optional<T>(
        &mut self,
        node: Option<&Node>,
        id: RefusalId,
        read: impl FnOnce(&str) -> Option<T>,
    ) -> Option<T> {
        node.and_then(|node| self.value(node, id, read))
    }

    /// Returns the members of a list, and notes `id` where the value is no list, the list is
    /// empty, or it has more than `most` members.
    fn list<'file>(
        &mut self,
        node: &'file Node,
        id: RefusalId,
        most: usize,
    ) -> Option<&'file [Node]> {
        let Value::Array(members) = &node.value else {
            self.note(id, node.place);
            return None;
        };
        if members.is_empty() {
            self.note(id, node.place);
        }
        if let Some(too_many) = members.get(most) {
            self.note(id, too_many.place);
        }
        Some(members)
    }

    /// Reads `is` of a subject or a pointer. Notes `id` where it is absent or names no form
    /// that `read` knows. An object of no form defines no key.
    fn form<T>(
        &mut self,
        object: Object<'_>,
        id: RefusalId,
        read: impl FnOnce(&str) -> Option<T>,
    ) -> Option<T> {
        let Some(is) = object.value("is") else {
            self.note(id, object.place);
            return None;
        };
        self.value(is, id, read)
    }
}
