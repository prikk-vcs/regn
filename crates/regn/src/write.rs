//! The command `regn write` (RFC 002, section 6.2): one statement file, made in the working
//! copy, with everything said that the person must know before they commit it.
//!
//! The steps are kept apart: the arguments are understood, the statement is built, and only
//! then is the folder looked at and the file made. It starts no process and reads no
//! environment.

mod arguments;
mod notice;
mod statement;

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

use regn_record::{FileName, PutCause, RefusalId, put_statement};

use crate::cli::{NO_OUTPUT, not_understood};
use crate::exit;

/// What follows a refusal that left nothing behind.
const NOTHING_WRITTEN: &str = "Nothing was written.";

/// Runs `regn write` with the arguments that follow `write`, in the working copy whose root is
/// `root`. Returns one of the three codes of [`exit`].
pub(crate) fn run(args: &[OsString], root: &Path, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let given = match arguments::understand(args) {
        Ok(given) => given,
        Err(why) => return not_understood(&why.sentence(), err),
    };
    let statement = match statement::build(&given) {
        Ok(statement) => statement,
        Err(refused) => {
            let message = format!("regn: {}: {}", refused.id, refused.sentence);
            return does_not_hold(&[&message, NOTHING_WRITTEN], err);
        }
    };
    let name = FileName::random(statement.kind());
    let put = match put_statement(root, &name, &statement) {
        Ok(put) => put,
        Err(fault) => {
            let last = fault
                .stays()
                .map_or_else(|| NOTHING_WRITTEN.to_owned(), stays);
            return does_not_hold(&[&of_the_cause(fault.cause()), &last], err);
        }
    };
    let notice = notice::notice(&statement, put.path(), put.text());
    match out.write_all(notice.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => exit::HOLDS,
        // No file stays whose notice was not printed.
        Err(_) => match put.take_back() {
            Ok(()) => does_not_hold(&[NO_OUTPUT], err),
            Err(path) => does_not_hold(&[NO_OUTPUT, &stays(&path)], err),
        },
    }
}

/// Writes these lines on `err`, and returns the code for what does not hold.
fn does_not_hold(lines: &[&str], err: &mut dyn Write) -> u8 {
    // If this cannot be written, the exit code alone speaks.
    let _ = writeln!(err, "{}", lines.join("\n"));
    exit::DOES_NOT_HOLD
}

/// The sentence for what regn made and could not take away again. It is the last that is
/// written.
fn stays(path: &str) -> String {
    format!("regn could not take away what it made: {path} stays.")
}

/// The sentence for a cause for which no file was put. Each path is a fixed text, or holds a
/// name that the format permits.
fn of_the_cause(cause: &PutCause) -> String {
    match cause {
        PutCause::Unwritable(id @ RefusalId::TooLarge) => {
            format!("regn: {id}: the statement would be longer than 16,384 bytes.")
        }
        PutCause::Unwritable(id) => format!("regn: {id}: the statement cannot be written."),
        PutCause::NotAPlainFolder(path, id) => format!("regn: {id}: {path} is not a plain folder."),
        PutCause::NotRead(".") => "regn: could not read the folder in which it was run.".to_owned(),
        PutCause::NotRead(path) => format!("regn: could not read {path}."),
        PutCause::NoRecord => "regn: there is no record here: this folder has no \
                               .regn/statements/. Run regn write at the root of the working \
                               copy. Only regn write project without --record begins a record."
            .to_owned(),
        PutCause::Taken(path) => format!(
            "regn: {path} is there already, or an entry whose name differs from it only in the \
             case of its letters. regn replaces nothing."
        ),
        PutCause::NotMade(path) => format!("regn: could not make {path}."),
    }
}
