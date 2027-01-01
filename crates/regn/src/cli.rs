//! What the command understands, and the fixed texts that it writes.
//!
//! The texts are those of RFC 001, section 6.1, and the help that of RFC 002, section 6.5.
//! Tests hold them word for word. What follows `write` and `check` is for the module of that
//! name.

use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::Path;

use crate::text::quoted;
use crate::{check, exit, write};

#[cfg(test)]
mod tests;

/// The option that asks for the help text.
const HELP_OPTION: &str = "--help";

/// The option that asks for the version.
const VERSION_OPTION: &str = "--version";

/// The command that writes a statement file.
const WRITE_COMMAND: &str = "write";

/// The command that checks the statement files.
const CHECK_COMMAND: &str = "check";

/// The names of the options of every command of this release. None of them is ever the value
/// of an option.
const OPTION_NAMES: [&str; 16] = [
    "--speaker",
    "--name",
    "--maintainer",
    "--about",
    "--link",
    "--record",
    "--replaces",
    "--work",
    "--subject",
    "--period",
    "--patch",
    "--of",
    "--files-only",
    "--format",
    HELP_OPTION,
    VERSION_OPTION,
];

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
    "This version writes statement files and checks their form.\n",
    "It cannot check who signed a statement or who sealed it.\n",
    "\n",
    "Usage:\n",
    "  regn write project      --speaker KEY --name NAME --maintainer KEY [--maintainer KEY]...\n",
    "                          [--about TEXT] [--link URL]...\n",
    "                          [--record RECORD_ID --replaces STATEMENT_ID]\n",
    "  regn write contribution --record RECORD_ID --speaker KEY --work WORK\n",
    "                          --subject speaker|unnamed|key:PUBLIC_KEY\n",
    "                          [--about TEXT] [--period PERIOD] [--patch PATCH_ID]... [--link URL]...\n",
    "                          [--replaces STATEMENT_ID]\n",
    "  regn write withdrawal   --record RECORD_ID --speaker KEY --of STATEMENT_ID\n",
    "  regn check --files-only [--format json]\n",
    "  regn --version          print the version\n",
    "  regn --help             print this text\n",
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
    /// The command `check`, with what follows it.
    Check(&'a [OsString]),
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
/// working copy that `write` writes into and `check` reads. The answer goes to `out`, and
/// everything else to `err`. The return value is one of the three codes of [`exit`].
///
/// An answer that could not be written is never a pass: the return value is then
/// [`exit::DOES_NOT_HOLD`].
pub(crate) fn run(args: &[OsString], root: &Path, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    match asked(args) {
        Asked::Help => answer(HELP, exit::HOLDS, out, err),
        Asked::Version => answer(VERSION, exit::HOLDS, out, err),
        Asked::Write(rest) => write::run(rest, root, out, err),
        Asked::Check(rest) => check::run(rest, root, out, err),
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
    if first.as_os_str() == OsStr::new(CHECK_COMMAND) {
        return Asked::Check(rest);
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

/// Says whether an argument is the name of an option of regn.
pub(crate) fn is_an_option_name(argument: &OsStr) -> bool {
    OPTION_NAMES
        .iter()
        .any(|&name| argument == OsStr::new(name))
}

/// Writes an answer to `out` and returns `code`, or says on `err` that the answer could not be
/// written.
pub(crate) fn answer(text: &str, code: u8, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => code,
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
