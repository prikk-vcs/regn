//! The statements of the format `regn-statement-v0`, and the envelope that every format has.

#[cfg(test)]
mod tests;

use core::fmt;

use crate::{
    About, KindOfWork, Link, Name, PatchId, Period, PublicKey, RecordId, StatementId,
    no_string_may_hold,
};

/// The name of a format of statements: `regn-statement-v` and digits.
///
/// A statement names its format, and a reader judges exactly the formats that it lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Format(String);

impl Format {
    /// Returns `text` as the name of a format, or `None` where it is not `regn-statement-v`
    /// and one ASCII digit or more.
    ///
    /// The name has no bound of its own here: the strict form bounds every string of a file
    /// before it reaches this type.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let digits = text.strip_prefix("regn-statement-v")?;
        let spelled = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
        spelled.then(|| Self(text.to_owned()))
    }

    /// Returns the name of the first format, `regn-statement-v0`: the one whose vocabulary
    /// this crate holds.
    #[must_use]
    pub fn v0() -> Self {
        Self("regn-statement-v0".to_owned())
    }
}

/// Writes the name as the text that it was built from.
impl fmt::Display for Format {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A kind of statement of `regn-statement-v0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KindOfStatement {
    /// "This is the record of a project with this name, and these maintainer keys speak for
    /// it."
    Project,
    /// "The subject did work of this kind for the project of this record."
    Contribution,
    /// "The statement that I name no longer stands."
    Withdrawal,
}

impl KindOfStatement {
    /// Returns the kind that `word` names, or `None` where the format defines no such kind.
    #[must_use]
    pub fn new(word: &str) -> Option<Self> {
        [Self::Project, Self::Contribution, Self::Withdrawal]
            .into_iter()
            .find(|kind| kind.word() == word)
    }

    /// Returns the word of the kind, as a statement file and the name of a file hold it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Contribution => "contribution",
            Self::Withdrawal => "withdrawal",
        }
    }
}

/// Writes the word of the kind.
impl fmt::Display for KindOfStatement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.word())
    }
}

/// Who did the work that a contribution names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subject {
    /// The holder of the key that the statement names as its speaker: they say it about their
    /// own work.
    Speaker,
    /// The holder of this AUTHOR key. The format refuses the speaker's own key here: that is
    /// [`Subject::Speaker`], and one meaning keeps one spelling
    /// ([`Subject::is_given_as_the_key_of`]).
    Key(PublicKey),
    /// Somebody whom the record does not identify.
    Unnamed,
}

impl Subject {
    /// Says whether the subject is given as a key, and that key is `speaker`.
    ///
    /// The format refuses a contribution of which this holds for its own speaker (RFC 002,
    /// section 7.6): it would say what [`Subject::Speaker`] says, in a form that reads as one
    /// person's word about another. A reader asks this as soon as it has the two values, before
    /// it knows whether the rest of the file can be built.
    #[must_use]
    pub fn is_given_as_the_key_of(self, speaker: PublicKey) -> bool {
        self == Self::Key(speaker)
    }
}

/// Something that the speaker of a contribution points to. regn follows no link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pointer {
    /// A patch of Prikk.
    Patch(PatchId),
    /// A link.
    Link(Link),
}

/// The maintainer keys that a `project` statement names: 1 to 8 public keys, none twice, in
/// the order given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maintainers(Vec<PublicKey>);

impl Maintainers {
    /// The most keys that a `project` statement names.
    pub const MOST: usize = 8;

    /// Returns `keys` as the maintainers, or `None` where there is no key, where there are
    /// more than [`Maintainers::MOST`], or where one stands twice.
    #[must_use]
    pub fn new(keys: Vec<PublicKey>) -> Option<Self> {
        let fits = (1..=Self::MOST).contains(&keys.len());
        (fits && distinct(&keys)).then_some(Self(keys))
    }

    /// Returns the keys, in the order given.
    #[must_use]
    pub fn keys(&self) -> &[PublicKey] {
        &self.0
    }

    /// Says whether `key` is one of the keys.
    #[must_use]
    pub fn holds(&self, key: PublicKey) -> bool {
        self.0.contains(&key)
    }
}

/// Says whether no key of `keys` stands twice.
fn distinct(keys: &[PublicKey]) -> bool {
    let mut sorted = keys.to_vec();
    sorted.sort_unstable();
    sorted.windows(2).all(|pair| pair.first() != pair.last())
}

/// The links of a `project` statement: at most 4, in the order given.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Links(Vec<Link>);

impl Links {
    /// The most links that a `project` statement holds.
    pub const MOST: usize = 4;

    /// Returns `links` as the links of a statement, or `None` where there are more than
    /// [`Links::MOST`]. There may be none.
    #[must_use]
    pub fn new(links: Vec<Link>) -> Option<Self> {
        (links.len() <= Self::MOST).then_some(Self(links))
    }

    /// Returns the links, in the order given.
    #[must_use]
    pub fn links(&self) -> &[Link] {
        &self.0
    }
}

/// The evidence of a contribution: at most 16 pointers, in the order given.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Evidence(Vec<Pointer>);

impl Evidence {
    /// The most pointers that a contribution holds.
    pub const MOST: usize = 16;

    /// Returns `pointers` as the evidence of a statement, or `None` where there are more than
    /// [`Evidence::MOST`]. There may be none.
    #[must_use]
    pub fn new(pointers: Vec<Pointer>) -> Option<Self> {
        (pointers.len() <= Self::MOST).then_some(Self(pointers))
    }

    /// Returns the pointers, in the order given.
    #[must_use]
    pub fn pointers(&self) -> &[Pointer] {
        &self.0
    }
}

/// The two shapes of a `project` statement. There is no third: a statement that names a
/// record and replaces nothing, or the reverse, cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shape {
    /// It begins a record. Its statement id is the record id.
    Root,
    /// It takes the place of the `project` statement that stands: a new name, or new keys.
    Successor {
        /// The record that it belongs to.
        record: RecordId,
        /// The `project` statement whose place it takes.
        replaces: StatementId,
    },
}

/// A statement of the kind `project`: "This is the record of a project with this name, and
/// these maintainer keys speak for it."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// The key that the text names as its speaker. The name alone makes no speaker.
    pub speaker: PublicKey,
    /// Whether it is a root or a successor.
    pub shape: Shape,
    /// The project's name. A label.
    pub name: Name,
    /// The maintainer keys that speak for the record.
    pub maintainers: Maintainers,
    /// One line about the project.
    pub about: Option<About>,
    /// Links of the project.
    pub links: Links,
}

/// A statement of the kind `contribution`: "The subject did work of this kind for the project
/// of this record."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contribution {
    /// The record that it belongs to.
    pub record: RecordId,
    /// The key that the text names as its speaker. The name alone makes no speaker.
    pub speaker: PublicKey,
    /// The contribution whose place it takes.
    pub replaces: Option<StatementId>,
    /// Who did the work.
    pub subject: Subject,
    /// The kind of work.
    pub work: KindOfWork,
    /// What the work was about.
    pub about: Option<About>,
    /// When, as the speaker says it.
    pub period: Option<Period>,
    /// What the speaker points to.
    pub evidence: Evidence,
}

impl Contribution {
    /// Says whether the subject is given as a key, and that key is the speaker's own.
    ///
    /// The format refuses such a contribution (RFC 002, section 7.6). A reader refuses the
    /// file, and a writer does not write it. The rule is [`Subject::is_given_as_the_key_of`].
    #[must_use]
    pub fn names_its_speaker_as_a_key(&self) -> bool {
        self.subject.is_given_as_the_key_of(self.speaker)
    }
}

/// A statement of the kind `withdrawal`: "The statement that I name no longer stands."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawal {
    /// The record that it belongs to.
    pub record: RecordId,
    /// The key that the text names as its speaker. The name alone makes no speaker.
    pub speaker: PublicKey,
    /// The statement that it ends.
    pub of: StatementId,
}

/// A statement of the format `regn-statement-v0`.
///
/// Each kind has the keys of its kind and no other: a withdrawal replaces nothing, and only a
/// withdrawal names a statement that it ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// A `project` statement.
    Project(Project),
    /// A `contribution`.
    Contribution(Contribution),
    /// A `withdrawal`.
    Withdrawal(Withdrawal),
}

impl Statement {
    /// Returns the kind of the statement.
    #[must_use]
    pub fn kind(&self) -> KindOfStatement {
        match self {
            Self::Project(_) => KindOfStatement::Project,
            Self::Contribution(_) => KindOfStatement::Contribution,
            Self::Withdrawal(_) => KindOfStatement::Withdrawal,
        }
    }

    /// Returns the key that the text names as its speaker.
    #[must_use]
    pub fn speaker(&self) -> PublicKey {
        match self {
            Self::Project(project) => project.speaker,
            Self::Contribution(contribution) => contribution.speaker,
            Self::Withdrawal(withdrawal) => withdrawal.speaker,
        }
    }

    /// Returns the record that the statement names, or `None` for a root: a root names no
    /// record, because its own id is the record id.
    #[must_use]
    pub fn record(&self) -> Option<&RecordId> {
        match self {
            Self::Project(Project {
                shape: Shape::Root, ..
            }) => None,
            Self::Project(Project {
                shape: Shape::Successor { record, .. },
                ..
            }) => Some(record),
            Self::Contribution(contribution) => Some(&contribution.record),
            Self::Withdrawal(withdrawal) => Some(&withdrawal.record),
        }
    }
}

/// What is read of a statement file in a format that this regn does not know.
///
/// The envelope outlives every format: every later format carries these keys with the
/// meanings of RFC 002. So an older regn honours a withdrawal that a newer one wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    /// The name of the format.
    format: Format,
    /// The kind, as the file has it.
    kind: String,
    /// The record that the statement names, where the file has the key.
    pub record: Option<RecordId>,
    /// The key that the text names as its speaker, where the file has the key.
    pub speaker: Option<PublicKey>,
    /// The statement whose place this one takes, where the file has the key.
    pub replaces: Option<StatementId>,
    /// The statement that this one ends, where the file has the key.
    pub of: Option<StatementId>,
}

impl Envelope {
    /// Returns an envelope of this format and kind, with none of the four other keys, or
    /// `None` where `kind` holds a character that no string may hold.
    ///
    /// The kind is a text and no [`KindOfStatement`]: a later format may define kinds that
    /// this regn does not know. It may be empty, and it has no bound of its own here: the
    /// strict form bounds every string of a file before it reaches this type. The four other
    /// keys are set by their names.
    #[must_use]
    pub fn new(format: Format, kind: &str) -> Option<Self> {
        let kind = (!kind.chars().any(no_string_may_hold)).then(|| kind.to_owned())?;
        Some(Self {
            format,
            kind,
            record: None,
            speaker: None,
            replaces: None,
            of: None,
        })
    }

    /// Returns the shape that this envelope says of a statement of the kind `project`: a root
    /// without `record` and `replaces`, a successor with both.
    ///
    /// `None` for an envelope of another kind, and for one of the kind `project` with one of
    /// the two keys: such a file takes no statement's place and names no record of its own,
    /// and changes nothing in the rules for keys.
    #[must_use]
    pub fn shape_of_a_project(&self) -> Option<Shape> {
        if self.kind != KindOfStatement::Project.word() {
            return None;
        }
        match (&self.record, &self.replaces) {
            (None, None) => Some(Shape::Root),
            (Some(record), Some(replaces)) => Some(Shape::Successor {
                record: record.clone(),
                replaces: replaces.clone(),
            }),
            _ => None,
        }
    }

    /// Returns the name of the format.
    #[must_use]
    pub fn format(&self) -> &Format {
        &self.format
    }

    /// Returns the kind, as the file has it. Nothing is escaped.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }
}
