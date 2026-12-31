//! The look at a working copy's `.regn` (RFC 002, section 7.1).
//!
//! It finds `.regn`, `statements` and every statement file **by listing the folder that holds
//! them, and compares names byte for byte.** It never asks whether a path exists: on a file
//! system that does not tell upper case from lower case, that finds `.regn/Statements`. It
//! asks what an entry is without following a link, and opens only a plain file.

#[cfg(test)]
mod tests;

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

use regn_model::Format;

use crate::file::{MOST_BYTES, is_permitted_name, read_bytes};
use crate::{Accepted, Refusal, RefusalId};

/// The name of the folder of a record, in the root of a working copy.
pub(crate) const REGN: &str = ".regn";

/// The name of the folder of the statement files, under [`REGN`].
pub(crate) const STATEMENTS: &str = "statements";

/// The most bytes that are read of a file: one more than a statement file may have.
const READ_AT_MOST: u64 = MOST_BYTES as u64 + 1;

/// What is at and under `.regn` of a working copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    /// There is nothing to check, and regn knows it: no `.regn`, an empty `.regn`, or
    /// nothing under it but an empty `statements/`. **This is no pass.**
    NoEntry,
    /// The entries: one at least.
    Entries(Entries),
}

/// The statement files, and every other entry that is refused or could not be read. There is
/// one at least, and they stand in the order of their paths, compared as bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entries(Vec<Entry>);

impl Entries {
    /// Returns the entries, in the order of their paths.
    #[must_use]
    pub fn all(&self) -> &[Entry] {
        &self.0
    }

    /// Says whether regn knows every statement file of the folder. It does not where an entry
    /// could not be read: nothing is said of such an entry, not even whether it is a
    /// statement file, and a folder that could not be listed may hold any number.
    #[must_use]
    pub fn knows_every_statement_file(&self) -> bool {
        self.0.iter().all(|entry| entry.finding != Finding::NotRead)
    }
}

/// One entry, at its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The path from the root of the working copy.
    path: String,
    /// The name of the file's format, where it could be read.
    format: Option<Format>,
    /// What the entry is.
    finding: Finding,
}

impl Entry {
    /// Returns the path from the root of the working copy, with `/` between its parts. It is
    /// `.` where the root itself could not be listed. A part of a name that is no text is
    /// given as U+FFFD.
    ///
    /// **The path comes from outside** and can hold any character. It is not text for a
    /// terminal as it stands.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the name of the file's format, where the file passed steps 1 and 2 of section
    /// 7.11 and the value has the shape of a format's name.
    #[must_use]
    pub fn format(&self) -> Option<&Format> {
        self.format.as_ref()
    }

    /// Returns what the entry is.
    #[must_use]
    pub fn finding(&self) -> &Finding {
        &self.finding
    }

    /// Says whether the entry is a statement file that regn judged: a plain file directly
    /// under `.regn/statements/`, whatever its name.
    ///
    /// It says no for an entry that could not be read: regn says nothing of such an entry.
    #[must_use]
    pub fn is_statement_file(&self) -> bool {
        match &self.finding {
            Finding::Accepted(_) => true,
            Finding::Refused(refusal) => !matches!(
                refusal.id(),
                RefusalId::NotAPlainFile | RefusalId::StrayFile
            ),
            Finding::NotRead => false,
        }
    }
}

/// What an entry is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// A statement file that is not refused: a statement, or the envelope of a file in a
    /// format that this regn does not know.
    Accepted(Box<Accepted>),
    /// The one refusal of the entry.
    Refused(Refusal),
    /// regn could not look at the entry, list it, open it or read it, or it was gone when
    /// regn looked. **This says nothing about the entry:** it is no refusal and no pass.
    NotRead,
}

/// Reads what is at and under `.regn` of the working copy whose root is `root`.
///
/// Every failure is an entry that could not be read: the function has no error of its own,
/// and carries no text of the system.
#[must_use]
pub fn read_folder(root: &Path) -> Reading {
    let mut found = Found(Vec::new());
    look_at_the_root(root, &mut found);
    found.into_reading()
}

/// Looks for `.regn` in the root.
fn look_at_the_root(root: &Path, found: &mut Found) {
    let Some(names) = names_in(root) else {
        found.add(".".into(), Finding::NotRead);
        return;
    };
    if !names.iter().any(|name| name == REGN) {
        return;
    }
    let path = root.join(REGN);
    match plain_folder(&path) {
        Ok(()) => look_into_regn(&path, found),
        Err(finding) => found.add(REGN.into(), finding),
    }
}

/// Looks at everything directly under `.regn/`.
fn look_into_regn(regn: &Path, found: &mut Found) {
    let Some(names) = names_in(regn) else {
        found.add(REGN.into(), Finding::NotRead);
        return;
    };
    for name in names {
        let path = regn.join(&name);
        let shown = below(REGN.into(), &name);
        if name == STATEMENTS {
            match plain_folder(&path) {
                Ok(()) => look_into_statements(&path, &shown, found),
                Err(finding) => found.add(shown, finding),
            }
            continue;
        }
        match kind_of(&path) {
            None => found.add(shown, Finding::NotRead),
            Some(Kind::Other) => found.add(shown, refused(RefusalId::NotAPlainFile)),
            Some(Kind::File | Kind::Folder) => found.add(shown, refused(RefusalId::StrayFile)),
        }
    }
}

/// Looks at everything under `.regn/statements/`.
fn look_into_statements(statements: &Path, shown: &OsStr, found: &mut Found) {
    let Some(names) = names_in(statements) else {
        found.add(shown.to_owned(), Finding::NotRead);
        return;
    };
    for name in names {
        let path = statements.join(&name);
        let shown = below(shown.to_owned(), &name);
        match kind_of(&path) {
            None => found.add(shown, Finding::NotRead),
            Some(Kind::Other) => found.add(shown, refused(RefusalId::NotAPlainFile)),
            Some(Kind::Folder) => found.add(shown, refused(RefusalId::StrayFile)),
            // A name that is not permitted refuses the file before it is opened.
            Some(Kind::File) if !name.to_str().is_some_and(is_permitted_name) => {
                found.add(shown, refused(RefusalId::BadFileName));
            }
            Some(Kind::File) => match bytes_of(&path) {
                Ok(bytes) => {
                    let (format, result) = read_bytes(&bytes);
                    let finding = match result {
                        Ok(accepted) => Finding::Accepted(Box::new(accepted)),
                        Err(refusal) => Finding::Refused(refusal),
                    };
                    found.add_of_a_format(shown, format, finding);
                }
                Err(_) => found.add(shown, Finding::NotRead),
            },
        }
    }
}

/// Says that the entry at `path` is a plain folder, or else what is found where `.regn` or
/// `statements` should be one.
pub(crate) fn plain_folder(path: &Path) -> Result<(), Finding> {
    match kind_of(path) {
        Some(Kind::Folder) => Ok(()),
        Some(Kind::File) => Err(refused(RefusalId::StrayFile)),
        Some(Kind::Other) => Err(refused(RefusalId::NotAPlainFile)),
        None => Err(Finding::NotRead),
    }
}

/// A refusal of an entry as a whole.
fn refused(id: RefusalId) -> Finding {
    Finding::Refused(Refusal::of_the_entry(id))
}

/// The path of `name` in the folder whose path is `folder`.
fn below(mut folder: OsString, name: &OsStr) -> OsString {
    folder.push("/");
    folder.push(name);
    folder
}

/// The names in a folder, or `None` where it cannot be listed in full.
pub(crate) fn names_in(folder: &Path) -> Option<Vec<OsString>> {
    fs::read_dir(folder)
        .ok()?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<io::Result<Vec<OsString>>>()
        .ok()
}

/// What an entry is, asked without following a link.
#[derive(Debug, Clone, Copy)]
enum Kind {
    /// A plain folder.
    Folder,
    /// A plain file.
    File,
    /// A link, a pipe, a device, a socket, or anything else.
    Other,
}

/// What the entry at `path` is, or `None` where it cannot be looked at.
fn kind_of(path: &Path) -> Option<Kind> {
    let kind = fs::symlink_metadata(path).ok()?.file_type();
    Some(if kind.is_dir() {
        Kind::Folder
    } else if kind.is_file() {
        Kind::File
    } else {
        Kind::Other
    })
}

/// The first bytes of the plain file at `path`, as many as a statement needs.
///
/// Whoever can write to the working copy can put another entry there between the look at it
/// and this opening.
fn bytes_of(path: &Path) -> io::Result<Vec<u8>> {
    bounded(fs::File::open(path)?)
}

/// Reads no more than [`READ_AT_MOST`] bytes.
fn bounded(source: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    source.take(READ_AT_MOST).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The entries as they are found, each with its path as the file system spells it.
struct Found(Vec<(OsString, Entry)>);

impl Found {
    /// Adds an entry whose format was not read.
    fn add(&mut self, path: OsString, finding: Finding) {
        self.add_of_a_format(path, None, finding);
    }

    /// Adds an entry.
    fn add_of_a_format(&mut self, path: OsString, format: Option<Format>, finding: Finding) {
        let entry = Entry {
            path: path.to_string_lossy().into_owned(),
            format,
            finding,
        };
        self.0.push((path, entry));
    }

    /// Puts the entries in the order of their paths, compared as bytes.
    fn into_reading(mut self) -> Reading {
        if self.0.is_empty() {
            return Reading::NoEntry;
        }
        self.0
            .sort_by(|(one, _), (two, _)| one.as_encoded_bytes().cmp(two.as_encoded_bytes()));
        Reading::Entries(Entries(
            self.0.into_iter().map(|(_, entry)| entry).collect(),
        ))
    }
}
