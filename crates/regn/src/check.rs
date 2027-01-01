//! The command `regn check` (RFC 002, section 6.3). In this release it checks the form of the
//! statement files and nothing else, and every output of it says so.
//!
//! The folder is read by the function of `regn-record`: this module adds no reading of its
//! own. It writes nothing into the folder, starts no process and reads no environment.

mod arguments;
mod people;
mod report;
mod sentence;

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

use regn_model::{Envelope, Statement};
use regn_record::{Accepted, Entry, Finding, Reading, Refusal, read_folder};

use crate::cli::{NO_OUTPUT, answer, not_understood};
use crate::exit;

use arguments::{Asked, Output};

/// What `regn check` without `--files-only` says in this release.
const CANNOT_CHECK_MORE: &str = concat!(
    "regn ",
    env!("CARGO_PKG_VERSION"),
    " cannot check who signed and who sealed. Nothing was checked. This checks the form of the \
     files:\n  regn check --files-only"
);

/// What one entry is, as this command judges it.
#[derive(Debug, Clone, Copy)]
enum Judged<'a> {
    /// A statement file that follows the form.
    Follows(&'a Statement),
    /// A file in a format that this regn does not know, whose strict form and envelope are in
    /// order.
    UnknownFormat(&'a Envelope),
    /// An entry that is refused.
    Refused(Refusal),
    /// An entry that regn could not read. Nothing is said of it.
    NotRead,
}

impl<'a> Judged<'a> {
    /// Judges an entry.
    fn of(entry: &'a Entry) -> Self {
        match entry.finding() {
            Finding::Accepted(accepted) => match accepted.as_ref() {
                Accepted::Statement(statement) => Self::Follows(statement),
                Accepted::Envelope(envelope) => Self::UnknownFormat(envelope),
            },
            Finding::Refused(refusal) => Self::Refused(*refusal),
            Finding::NotRead => Self::NotRead,
        }
    }
}

/// What the check found of the folder as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// There is a statement file, every one follows the form, and nothing else is listed.
    InOrder,
    /// An entry is refused, or a file is in a format that this regn does not know.
    NotInOrder,
    /// Nothing is refused or in such a format, and something could not be read.
    NotRead,
    /// There is nothing to check.
    NothingChecked,
}

impl Outcome {
    /// What the entries come to.
    fn of(entries: &[Entry]) -> Self {
        let any =
            |of_this_kind: fn(Judged<'_>) -> bool| entries.iter().map(Judged::of).any(of_this_kind);
        if entries.is_empty() {
            Self::NothingChecked
        } else if any(|judged| matches!(judged, Judged::Refused(_) | Judged::UnknownFormat(_))) {
            Self::NotInOrder
        } else if any(|judged| matches!(judged, Judged::NotRead)) {
            Self::NotRead
        } else {
            Self::InOrder
        }
    }

    /// The word of the report for programs.
    fn word(self) -> &'static str {
        match self {
            Self::InOrder => "in-order",
            Self::NotInOrder => "not-in-order",
            Self::NotRead => "not-read",
            Self::NothingChecked => "nothing-checked",
        }
    }

    /// The exit code: a pass only where everything that was found follows the form.
    fn code(self) -> u8 {
        match self {
            Self::InOrder => exit::HOLDS,
            Self::NotInOrder | Self::NotRead | Self::NothingChecked => exit::DOES_NOT_HOLD,
        }
    }
}

/// Runs `regn check` with the arguments that follow `check`, on the working copy whose root is
/// `root`. Returns one of the three codes of [`exit`].
pub(crate) fn run(args: &[OsString], root: &Path, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let output = match arguments::understand(args) {
        Ok(Asked::Files(output)) => output,
        Ok(Asked::Whole) => {
            // If this cannot be written, the exit code alone speaks.
            let _ = writeln!(err, "{CANNOT_CHECK_MORE}");
            return exit::DOES_NOT_HOLD;
        }
        Err(why) => return not_understood(&why.sentence(), err),
    };
    let reading = read_folder(root);
    let entries: &[Entry] = match &reading {
        Reading::NoEntry => &[],
        Reading::Entries(entries) => entries.all(),
    };
    let outcome = Outcome::of(entries);
    let text = match output {
        Output::People => Some(people::text(&reading)),
        Output::Programs => report::text(entries, outcome),
    };
    let Some(text) = text else {
        let _ = writeln!(err, "{NO_OUTPUT}");
        return exit::DOES_NOT_HOLD;
    };
    answer(&text, outcome.code(), out, err)
}
