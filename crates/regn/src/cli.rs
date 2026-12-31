//! What the command understands, and the fixed texts that it writes.
//!
//! The texts are those of RFC 001, section 6.1. Tests hold them word for word. What follows
//! `write` is for the module of that name.

use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::Path;

use crate::text::quoted;
use crate::{exit, write};

#[cfg(test)]
mod tests;

/// The option that asks for the help text.
const HELP_OPTION: &str = "--help";

/// The option that asks for the version.
const VERSION_OPTION: &str = "--version";

/// The command that writes a statement file.
const WRITE_COMMAND: &str = "write";

/// The answer to `--help`, and to no argument at all.
///
/// The description and the address of the documentation come from the manifest, where each
/// has its one home.
const HELP: &str = concat!(
    "regn ",
    env!("CARGO_PKG_VERSION"),
    "\n",
    env!("CARGO_PKG_DESCRIPTION"),
    "\n",
    "\n",
    "This version has no commands yet.\n",
    "\n",
    "Usage:\n",
    "  regn --version    print the version\n",
    "  regn --help       print this text\n",
    "\n",
    "Documentation: ",
    env!("CARGO_PKG_HOMEPAGE"),
    "\n",
);

/// The answer to `--version`.
const VERSION: &str = concat!("regn ", env!("CARGO_PKG_VERSION"), "\n");

/// The line that follows every message about a command that was not understood.
const TRY_HELP: &str = "Try: regn --help";

/// What regn says when its answer could not be written.
pub(crate) const NO_OUTPUT: &str = "regn: could not write its output.";

/// What a list of arguments asks for.
enum Asked<'a> {
    /// The help text.
    Help,
    /// The version.
    Version,
    /// The command `write`, with what follows it.
    Write(&'a [OsString]),
    /// Something that regn does not know: the first argument.
    Unknown(&'a OsStr),
    /// Something after an option that stands alone.
    Unexpected {
        /// The option that the argument follows.
        after: &'static str,
        /// The first argument after that option.
        argument: &'a OsStr,
    },
}

/// Runs the command: decides what `args` ask for, and writes the answer.
///
/// `args` are the arguments without the name of the program, and `root` is the root of the
/// working copy that `write` writes into. The answer goes to `out`, and everything else to
/// `err`. The return value is one of the three codes of [`exit`].
///
/// An answer that could not be written is never a pass: the return value is then
/// [`exit::DOES_NOT_HOLD`].
pub(crate) fn run(args: &[OsString], root: &Path, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    match asked(args) {
        Asked::Help => answer(HELP, out, err),
        Asked::Version => answer(VERSION, out, err),
        Asked::Write(rest) => write::run(rest, root, out, err),
        Asked::Unknown(argument) => {
            let shown = quoted(&argument.to_string_lossy());
            not_understood(&format!("regn: unknown argument: {shown}"), err)
        }
        Asked::Unexpected { after, argument } => {
            let shown = quoted(&argument.to_string_lossy());
            not_understood(
                &format!("regn: unexpected argument after {after}: {shown}"),
                err,
            )
        }
    }
}

/// Decides what a list of arguments asks for, from the whole list.
fn asked(args: &[OsString]) -> Asked<'_> {
    let Some((first, rest)) = args.split_first() else {
        return Asked::Help;
    };
    if first.as_os_str() == OsStr::new(WRITE_COMMAND) {
        return Asked::Write(rest);
    }
    let (option, alone) = if first.as_os_str() == OsStr::new(HELP_OPTION) {
        (HELP_OPTION, Asked::Help)
    } else if first.as_os_str() == OsStr::new(VERSION_OPTION) {
        (VERSION_OPTION, Asked::Version)
    } else {
        return Asked::Unknown(first);
    };
    match rest.first() {
        None => alone,
        Some(next) => Asked::Unexpected {
            after: option,
            argument: next,
        },
    }
}

/// Writes an answer to `out`, and says on `err` if that could not be done.
fn answer(text: &str, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => exit::HOLDS,
        Err(_) => {
            // If this cannot be written either, the exit code alone speaks.
            let _ = writeln!(err, "{NO_OUTPUT}");
            exit::DOES_NOT_HOLD
        }
    }
}

/// Says on `err` what was not understood, and where the help is.
pub(crate) fn not_understood(message: &str, err: &mut dyn Write) -> u8 {
    // If this cannot be written, the exit code alone speaks.
    let _ = writeln!(err, "{message}\n{TRY_HELP}");
    exit::NOT_UNDERSTOOD
}
