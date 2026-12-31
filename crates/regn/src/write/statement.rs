//! The second step of `regn write`: each value is turned into its type, and the statement is
//! built (RFC 002, section 6.2).
//!
//! **A value gets the refusal id that a file would get which held it.** So each value is first
//! read as a string of a statement file is read, and only then by the rule of its field.
//! Where several values break a rule, the id that stands first in the order of section 7.11 is
//! named: the person corrects it, and is told the next.

use std::ffi::OsString;
use std::fmt;

use regn_model::{
    About, Contribution, Evidence, KindOfStatement, KindOfWork, Link, Links, Maintainers, Name,
    PatchId, Period, Pointer, Project, PublicKey, RecordId, Shape, Statement, StatementId, Subject,
    Withdrawal, no_string_may_hold,
};
use regn_record::{MOST_MEMBERS_OF_A_LIST, RefusalId, check_value};

use super::arguments::{Given, Named};

/// What stands before the key in the value of `--subject`.
const KEY_PREFIX: &[u8] = b"key:";

/// Why no statement is built: one refusal id, and the sentence that names the option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Refused {
    /// The id.
    pub(crate) id: RefusalId,
    /// The sentence.
    pub(crate) sentence: String,
}

/// Builds the statement that the options give.
///
/// # Errors
///
/// Returns why a value is refused.
pub(crate) fn build(given: &Given) -> Result<Statement, Refused> {
    let mut values = Values::default();
    values.read(given);
    let statement = match given.kind {
        KindOfStatement::Project => project(&mut values),
        KindOfStatement::Contribution => contribution(&mut values),
        KindOfStatement::Withdrawal => withdrawal(&mut values),
    };
    if let Some(first) = values.faults.into_iter().min_by_key(|fault| fault.id) {
        return Err(first);
    }
    // Where no value is refused, every required one was given and read.
    statement.ok_or_else(|| Refused {
        id: RefusalId::MissingKey,
        sentence: "A value is missing.".to_owned(),
    })
}

/// What a sentence calls one value: the name of its option, and, where the option is given
/// several times, the place of the value among the options of that name, counted from 1.
#[derive(Debug, Clone, Copy)]
struct Called {
    /// The option.
    option: Named,
    /// The place, where the option is given more than once.
    place: Option<usize>,
}

impl Called {
    /// What to call the value of `option` that stands at `index` among `options`.
    fn new(options: &[(Named, OsString)], index: usize, option: Named) -> Self {
        let same = |(held, _): &&(Named, OsString)| *held == option;
        let several = options.iter().filter(same).count() > 1;
        let before = options.iter().take(index).filter(same).count();
        Self {
            option,
            place: several.then(|| before.saturating_add(1)),
        }
    }
}

impl fmt::Display for Called {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.option.name())?;
        match self.place {
            Some(place) => write!(formatter, " number {place}"),
            None => Ok(()),
        }
    }
}

/// The values that are texts of a statement file, and every fault that was found.
#[derive(Default)]
struct Values<'given> {
    /// Each text with what it is called, in the order of the arguments.
    texts: Vec<(Called, &'given str)>,
    /// The faults.
    faults: Vec<Refused>,
}

impl<'given> Values<'given> {
    /// Notes a fault.
    fn note(&mut self, id: RefusalId, sentence: impl Into<String>) {
        self.faults.push(Refused {
            id,
            sentence: sentence.into(),
        });
    }

    /// Reads each value as a string of a statement file is read, and bounds each list.
    fn read(&mut self, given: &'given Given) {
        for (index, (option, value)) in given.options.iter().enumerate() {
            let called = Called::new(&given.options, index, *option);
            let bytes = value.as_encoded_bytes();
            // Of `key:` and a key, a statement holds the key.
            let of_a_key = bytes
                .strip_prefix(KEY_PREFIX)
                .filter(|_| *option == Named::Subject);
            match check_value(of_a_key.unwrap_or(bytes)) {
                // The whole value is kept, and is UTF-8 where its part is.
                Ok(_) => self.texts.extend(value.to_str().map(|text| (called, text))),
                Err(id) => {
                    let what = match of_a_key {
                        Some(_) => "The key that --subject gives".to_owned(),
                        None => called.to_string(),
                    };
                    let value = of_a_key.unwrap_or(bytes);
                    self.note(id, sentence_of_a_string(&what, id, value));
                }
            }
        }
        self.bound_the_lists(given);
    }

    /// Notes a list that has more members than any list of a file may have.
    fn bound_the_lists(&mut self, given: &Given) {
        let count = |wanted: &[Named]| {
            let held = |(option, _): &&(Named, _)| wanted.contains(option);
            given.options.iter().filter(held).count()
        };
        let lists: &[(&[Named], &str)] = match given.kind {
            KindOfStatement::Project => &[
                (&[Named::Maintainer], "--maintainer is"),
                (&[Named::Link], "--link is"),
            ],
            KindOfStatement::Contribution => {
                &[(&[Named::Patch, Named::Link], "--patch and --link are")]
            }
            KindOfStatement::Withdrawal => &[],
        };
        for (options, what) in lists {
            if count(options) > MOST_MEMBERS_OF_A_LIST {
                let sentence = format!("{what} given more than 64 times.");
                self.note(RefusalId::TooMany, sentence);
            }
        }
    }

    /// The texts of the options among `wanted`, in the order of the arguments.
    fn all(&self, wanted: &[Named]) -> Vec<(Called, &'given str)> {
        let held = |(called, _): &&(Called, &str)| wanted.contains(&called.option);
        self.texts.iter().filter(held).copied().collect()
    }

    /// The text of an option that may be given once.
    fn text(&self, wanted: Named) -> Option<&'given str> {
        self.all(&[wanted]).first().map(|&(_, text)| text)
    }

    /// Turns the text of an option into its type, where the option is given. Notes `id` and
    /// `sentence` where `read` refuses it.
    fn one<T>(
        &mut self,
        option: Named,
        id: RefusalId,
        read: impl FnOnce(&str) -> Option<T>,
        sentence: &str,
    ) -> Option<T> {
        let value = read(self.text(option)?);
        if value.is_none() {
            self.note(id, sentence);
        }
        value
    }
}

/// The sentence for a value that cannot stand in a file as a string.
fn sentence_of_a_string(what: &str, id: RefusalId, value: &[u8]) -> String {
    let hidden = std::str::from_utf8(value).ok().and_then(|text| {
        text.chars()
            .find(|&character| no_string_may_hold(character))
    });
    match (id, hidden) {
        (RefusalId::NotUtf8, _) => format!("{what} is not UTF-8."),
        (RefusalId::HiddenCharacter, Some(character)) => format!(
            "{what} holds the character U+{:04X}, which no statement may hold.",
            u32::from(character)
        ),
        (RefusalId::TooLong, _) => format!("{what} is longer than 1,024 bytes."),
        _ => format!("{what} cannot stand in a statement."),
    }
}

/// The sentence for a value of `--record`, `--replaces` or `--of` that is no id.
fn no_id(option: Named, what: &str) -> String {
    format!(
        "{} is not a {what} id: 64 lower-case hexadecimal digits, a \"/\" and the name of a \
         statement file without \".json\".",
        option.name()
    )
}

/// Reads `--speaker`.
fn speaker(values: &mut Values<'_>) -> Option<PublicKey> {
    values.one(
        Named::Speaker,
        RefusalId::BadPublicKey,
        PublicKey::new,
        "--speaker is not a public key: 64 lower-case hexadecimal digits.",
    )
}

/// Reads `--record`.
fn record(values: &mut Values<'_>) -> Option<RecordId> {
    let sentence = no_id(Named::Record, "record");
    values.one(
        Named::Record,
        RefusalId::BadStatementId,
        RecordId::new,
        &sentence,
    )
}

/// Reads `--replaces` or `--of`.
fn statement_id(values: &mut Values<'_>, option: Named) -> Option<StatementId> {
    let sentence = no_id(option, "statement");
    values.one(
        option,
        RefusalId::BadStatementId,
        StatementId::new,
        &sentence,
    )
}

/// Reads `--about`.
fn about(values: &mut Values<'_>) -> Option<About> {
    values.one(
        Named::About,
        RefusalId::BadText,
        |text| About::new(text).ok(),
        "--about must hold 1 to 512 bytes.",
    )
}

/// Reads a link.
fn link(values: &mut Values<'_>, called: Called, text: &str) -> Option<Link> {
    let link = Link::new(text);
    if link.is_none() {
        let sentence = format!(
            "{called} is not a link: \"https://\" and more, at most 512 bytes, in printable ASCII \
             without a space."
        );
        values.note(RefusalId::BadLink, sentence);
    }
    link
}

/// Builds a `project` statement.
fn project(values: &mut Values<'_>) -> Option<Statement> {
    let speaker = speaker(values);
    let name = values.one(
        Named::Name,
        RefusalId::BadText,
        |text| Name::new(text).ok(),
        "--name must hold 1 to 128 bytes.",
    );
    let maintainers = maintainers(values);
    let about = about(values);
    let links = links(values);
    let shape = shape(values);
    Some(Statement::Project(Project {
        speaker: speaker?,
        shape: shape?,
        name: name?,
        maintainers: maintainers?,
        about,
        links: links?,
    }))
}

/// Reads the keys of `--maintainer`.
fn maintainers(values: &mut Values<'_>) -> Option<Maintainers> {
    let given = values.all(&[Named::Maintainer]);
    let mut keys: Vec<(Called, PublicKey)> = Vec::new();
    for &(called, text) in &given {
        let Some(key) = PublicKey::new(text) else {
            let sentence =
                format!("{called} is not a public key: 64 lower-case hexadecimal digits.");
            values.note(RefusalId::BadPublicKey, sentence);
            continue;
        };
        match keys.iter().find(|&&(_, held)| held == key) {
            Some(&(first, _)) => values.note(
                RefusalId::BadMaintainers,
                format!("{called} gives the key that {first} gives."),
            ),
            None => keys.push((called, key)),
        }
    }
    if given.len() > Maintainers::MOST {
        values.note(
            RefusalId::BadMaintainers,
            "--maintainer is given more than 8 times.",
        );
    }
    Maintainers::new(keys.into_iter().map(|(_, key)| key).collect())
}

/// Reads the links of a `project` statement.
fn links(values: &mut Values<'_>) -> Option<Links> {
    let given = values.all(&[Named::Link]);
    let links = given
        .iter()
        .filter_map(|&(called, text)| link(values, called, text))
        .collect();
    if given.len() > Links::MOST {
        values.note(RefusalId::BadLinks, "--link is given more than 4 times.");
    }
    Links::new(links)
}

/// The shape of a `project` statement: `--record` and `--replaces` go together.
fn shape(values: &mut Values<'_>) -> Option<Shape> {
    let given = (values.text(Named::Record), values.text(Named::Replaces));
    let record = record(values);
    let replaces = statement_id(values, Named::Replaces);
    match given {
        (None, None) => Some(Shape::Root),
        (Some(_), Some(_)) => Some(Shape::Successor {
            record: record?,
            replaces: replaces?,
        }),
        _ => {
            values.note(
                RefusalId::NeitherRootNorSuccessor,
                "--record and --replaces go together: give both to replace a project statement, \
                 or neither to begin a record.",
            );
            None
        }
    }
}

/// Builds a contribution.
fn contribution(values: &mut Values<'_>) -> Option<Statement> {
    let record = record(values);
    let speaker = speaker(values);
    let replaces = statement_id(values, Named::Replaces);
    let subject = subject(values, speaker);
    let work = values.one(
        Named::Work,
        RefusalId::BadWork,
        KindOfWork::new,
        "--work is not a kind of work: 1 to 32 lower-case letters, digits and \"-\".",
    );
    let about = about(values);
    let period = values.one(
        Named::Period,
        RefusalId::BadPeriod,
        Period::new,
        "--period is not a period: YYYY, YYYY-MM or YYYY-MM/YYYY-MM, the last month not before \
         the first.",
    );
    let evidence = evidence(values);
    Some(Statement::Contribution(Contribution {
        record: record?,
        speaker: speaker?,
        replaces,
        subject: subject?,
        work: work?,
        about,
        period,
        evidence: evidence?,
    }))
}

/// Reads `--subject`. `speaker` is the key of `--speaker`, where it is one.
fn subject(values: &mut Values<'_>, speaker: Option<PublicKey>) -> Option<Subject> {
    let text = values.text(Named::Subject)?;
    let subject = match text {
        "speaker" => Subject::Speaker,
        "unnamed" => Subject::Unnamed,
        _ => {
            let Some(key) = text.strip_prefix("key:") else {
                values.note(
                    RefusalId::BadSubject,
                    "--subject is none of \"speaker\", \"unnamed\" and \"key:\" with a public \
                     key.",
                );
                return None;
            };
            let Some(key) = PublicKey::new(key) else {
                values.note(
                    RefusalId::BadPublicKey,
                    "The key that --subject gives is not a public key: 64 lower-case \
                     hexadecimal digits.",
                );
                return None;
            };
            Subject::Key(key)
        }
    };
    if speaker.is_some_and(|speaker| subject.is_given_as_the_key_of(speaker)) {
        values.note(
            RefusalId::BadSubject,
            "--subject gives the key of --speaker. Write --subject speaker for your own work.",
        );
    }
    Some(subject)
}

/// Reads the pointers of `--patch` and `--link`, each at its place.
fn evidence(values: &mut Values<'_>) -> Option<Evidence> {
    let given = values.all(&[Named::Patch, Named::Link]);
    let mut pointers = Vec::new();
    for &(called, text) in &given {
        if called.option == Named::Link {
            pointers.extend(link(values, called, text).map(Pointer::Link));
        } else if let Some(patch) = PatchId::new(text) {
            pointers.push(Pointer::Patch(patch));
        } else {
            let sentence = format!("{called} is not a patch id: 64 lower-case hexadecimal digits.");
            values.note(RefusalId::BadPatchId, sentence);
        }
    }
    if given.len() > Evidence::MOST {
        values.note(
            RefusalId::BadEvidence,
            "--patch and --link are given more than 16 times together.",
        );
    }
    Evidence::new(pointers)
}

/// Builds a withdrawal.
fn withdrawal(values: &mut Values<'_>) -> Option<Statement> {
    let record = record(values);
    let speaker = speaker(values);
    let of = statement_id(values, Named::Of);
    Some(Statement::Withdrawal(Withdrawal {
        record: record?,
        speaker: speaker?,
        of: of?,
    }))
}
