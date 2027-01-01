//! Putting a statement file into a working copy (RFC 002, sections 6.2 and 7.1).
//!
//! It finds `.regn` and `statements` as the reading does, by the same code: by listing, byte
//! for byte, and without following a link. It replaces no entry. What a call makes it takes
//! away again where it fails, and it takes away nothing else.

#[cfg(test)]
mod tests;

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use regn_model::{Project, Shape, Statement};

use crate::folder::{REGN, STATEMENTS, names_in, plain_folder};
use crate::{FileName, Finding, RefusalId, write_statement};

/// The path of `.regn/statements` from the root of the working copy.
const STATEMENTS_PATH: &str = ".regn/statements";

/// A statement file that was put into a working copy.
#[derive(Debug)]
pub struct PutStatement {
    /// The path from the root of the working copy.
    path: String,
    /// The text of the file.
    text: String,
    /// What the call made.
    made: Made,
}

impl PutStatement {
    /// Returns the path of the file from the root of the working copy, with `/` between its
    /// parts.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the text that the file was made with.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Takes away the file, and then each folder that the call made. A folder is taken away
    /// only where it is empty.
    ///
    /// # Errors
    ///
    /// Returns the path of what stays, from the root of the working copy: the first that
    /// could not be taken away. The folders around it stay with it.
    pub fn take_back(self) -> Result<(), String> {
        self.made.take_back()
    }
}

/// Why a statement file was not put, and what of the call stays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PutFault {
    /// The cause.
    cause: PutCause,
    /// What the call made and could not take away again.
    stays: Option<String>,
}

impl PutFault {
    /// Returns the cause.
    #[must_use]
    pub fn cause(&self) -> &PutCause {
        &self.cause
    }

    /// Returns the path of what the call made and could not take away again, or `None` where
    /// it left nothing behind.
    #[must_use]
    pub fn stays(&self) -> Option<&str> {
        self.stays.as_deref()
    }
}

/// The cause of a [`PutFault`]. Each path is from the root of the working copy, and `.` is the
/// root itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PutCause {
    /// The statement has no text that the reader accepts.
    Unwritable(RefusalId),
    /// `.regn` or `.regn/statements` is there and is not a plain folder: the path, and the id
    /// that the reading gives the entry.
    NotAPlainFolder(&'static str, RefusalId),
    /// The folder or the entry at this path could not be listed or looked at.
    NotRead(&'static str),
    /// There is no `.regn/statements/`, and the statement does not begin a record.
    NoRecord,
    /// An entry of the name is there already, or one that the file system takes for it. It is
    /// as it was.
    Taken(String),
    /// The folder or the file at this path could not be made, or not be written and stored in
    /// full.
    NotMade(String),
}

/// Puts `statement` into the working copy whose root is `root`, as a new file of this name.
///
/// Only a statement that begins a record makes `.regn/` and `.regn/statements/`. Every other
/// statement needs them to be there.
///
/// Whoever can write to the working copy can put another entry in the place of a folder
/// between the look at it and the making of the file.
///
/// # Errors
///
/// Returns a [`PutFault`]: nothing was replaced, and what the call made is taken away again,
/// or else named.
pub fn put_statement(
    root: &Path,
    name: &FileName,
    statement: &Statement,
) -> Result<PutStatement, PutFault> {
    let text = write_statement(statement).map_err(|id| PutFault {
        cause: PutCause::Unwritable(id),
        stays: None,
    })?;
    let begins_a_record = matches!(
        statement,
        Statement::Project(Project {
            shape: Shape::Root,
            ..
        })
    );
    let mut made = Made(Vec::new());
    let path = format!("{STATEMENTS_PATH}/{name}");
    let done = make_folders(root, begins_a_record, &mut made)
        .and_then(|statements| make_file(&statements.join(name.as_str()), &path, &text, &mut made));
    match done {
        Ok(()) => Ok(PutStatement { path, text, made }),
        Err(cause) => Err(PutFault {
            cause,
            stays: made.take_back().err(),
        }),
    }
}

/// Finds `.regn/statements`, makes what is missing of it for a statement that begins a record,
/// and returns its path.
fn make_folders(root: &Path, begins_a_record: bool, made: &mut Made) -> Result<PathBuf, PutCause> {
    let regn = root.join(REGN);
    let statements = regn.join(STATEMENTS);
    let has_regn = has_folder(root, ".", &regn, REGN, REGN)?;
    let has_statements =
        has_regn && has_folder(&regn, REGN, &statements, STATEMENTS, STATEMENTS_PATH)?;
    if !has_statements {
        if !begins_a_record {
            return Err(PutCause::NoRecord);
        }
        if !has_regn {
            made.folder(&regn, REGN)?;
        }
        made.folder(&statements, STATEMENTS_PATH)?;
    }
    Ok(statements)
}

/// Says whether the listing of `parent` holds `name`, byte for byte, as a plain folder. It is
/// an error where the entry is there and is something else.
fn has_folder(
    parent: &Path,
    parent_shown: &'static str,
    path: &Path,
    name: &str,
    shown: &'static str,
) -> Result<bool, PutCause> {
    let names = names_in(parent).ok_or(PutCause::NotRead(parent_shown))?;
    if !names.iter().any(|held| held == name) {
        return Ok(false);
    }
    match plain_folder(path) {
        Ok(()) => Ok(true),
        Err(Finding::Refused(refusal)) => Err(PutCause::NotAPlainFolder(shown, refusal.id())),
        Err(_) => Err(PutCause::NotRead(shown)),
    }
}

/// Makes the file, only where no entry of its name is there, writes all of its bytes, and has
/// the system store them.
fn make_file(path: &Path, shown: &str, text: &str, made: &mut Made) -> Result<(), PutCause> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| not_made(&error, shown))?;
    made.0.push(MadeEntry {
        path: path.to_owned(),
        shown: shown.to_owned(),
        is_a_folder: false,
    });
    // Some systems report only when asked to store them that they could not keep the bytes.
    let filled = file
        .write_all(text.as_bytes())
        .and_then(|()| of_the_store_call(file.sync_all()));
    // Closed before anything is taken away: some systems remove no open file.
    drop(file);
    filled.map_err(|_| PutCause::NotMade(shown.to_owned()))
}

/// What the answer of the store call means. Where the system says that it does not offer the
/// call, that is no failure: regn knows then what it knew without asking. Some network volumes
/// say so on Apple systems, where the standard library asks with a call of its own. Every
/// other error is a failure.
fn of_the_store_call(answer: io::Result<()>) -> io::Result<()> {
    match answer {
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput
            ) =>
        {
            Ok(())
        }
        other => other,
    }
}

/// The cause for an entry that could not be made.
fn not_made(error: &io::Error, shown: &str) -> PutCause {
    if error.kind() == io::ErrorKind::AlreadyExists {
        PutCause::Taken(shown.to_owned())
    } else {
        PutCause::NotMade(shown.to_owned())
    }
}

/// What one call made, in the order in which it was made.
#[derive(Debug)]
struct Made(Vec<MadeEntry>);

/// One entry that a call made.
#[derive(Debug)]
struct MadeEntry {
    /// Where it is.
    path: PathBuf,
    /// Its path from the root of the working copy.
    shown: String,
    /// Whether it is a folder.
    is_a_folder: bool,
}

impl Made {
    /// Makes a folder, and keeps that this call made it.
    fn folder(&mut self, path: &Path, shown: &str) -> Result<(), PutCause> {
        fs::create_dir(path).map_err(|error| not_made(&error, shown))?;
        self.0.push(MadeEntry {
            path: path.to_owned(),
            shown: shown.to_owned(),
            is_a_folder: true,
        });
        Ok(())
    }

    /// Takes away what was made, the last first. It stops at what cannot be taken away, and
    /// returns its path.
    fn take_back(&self) -> Result<(), String> {
        for entry in self.0.iter().rev() {
            let taken = if entry.is_a_folder {
                // Removes an empty folder only: what another program put there stays.
                fs::remove_dir(&entry.path)
            } else {
                fs::remove_file(&entry.path)
            };
            match taken {
                Err(error) if error.kind() != io::ErrorKind::NotFound => {
                    return Err(entry.shown.clone());
                }
                _ => {}
            }
        }
        Ok(())
    }
}
