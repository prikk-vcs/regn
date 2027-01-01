//! Understanding what follows `check` (RFC 002, sections 6.2 and 6.3).
//!
//! The two options stand in any order. The argument after `--format` is its value, unless it
//! is the name of an option of regn.

use std::ffi::{OsStr, OsString};

use crate::cli::is_an_option_name;
use crate::text::quoted;

/// The option that asks for the check of the form.
const FILES_ONLY: &str = "--files-only";

/// The option that names the form of the output.
const FORMAT: &str = "--format";

/// The one value of [`FORMAT`].
const JSON: &str = "json";

/// For whom the output is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Output {
    /// Text for people.
    People,
    /// The report for programs.
    Programs,
}

/// What a command `regn check` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asked {
    /// The check of the form of the files.
    Files(Output),
    /// A check without `--files-only`: this release cannot make it.
    Whole,
}

/// Why `regn check` is not understood.
#[derive(Debug)]
pub(crate) enum NotUnderstood<'a> {
    /// An argument that regn does not know.
    Unknown(&'a OsStr),
    /// An option of regn that `check` does not have.
    NoSuchOption(&'a OsStr),
    /// `--format` without its value.
    NoValue,
    /// An option that is given twice.
    Twice(&'static str),
    /// A value of `--format` that is not `json`.
    OtherFormat(&'a OsStr),
}

impl NotUnderstood<'_> {
    /// Returns the sentence that names what was not understood.
    pub(crate) fn sentence(&self) -> String {
        match self {
            Self::Unknown(argument) => {
                let shown = quoted(&argument.to_string_lossy());
                format!("regn: unknown argument: {shown}")
            }
            // The argument is the name of an option of regn, and so it is shown as it is.
            Self::NoSuchOption(option) => {
                format!(
                    "regn: regn check has no option {}",
                    option.to_string_lossy()
                )
            }
            Self::NoValue => format!("regn: the option {FORMAT} has no value"),
            Self::Twice(option) => format!("regn: the option {option} is given twice"),
            Self::OtherFormat(value) => {
                let shown = quoted(&value.to_string_lossy());
                format!("regn: {FORMAT} takes the one value {JSON}, not {shown}")
            }
        }
    }
}

/// Understands what follows `check`.
///
/// # Errors
///
/// Returns why the command is not understood: the first fault in the order of the arguments.
pub(crate) fn understand(args: &[OsString]) -> Result<Asked, NotUnderstood<'_>> {
    let mut files_only = false;
    let mut output = Output::People;
    let mut args = args.iter();
    while let Some(argument) = args.next() {
        if argument == FILES_ONLY {
            if files_only {
                return Err(NotUnderstood::Twice(FILES_ONLY));
            }
            files_only = true;
        } else if argument == FORMAT {
            let value = args
                .next()
                .filter(|value| !is_an_option_name(value))
                .ok_or(NotUnderstood::NoValue)?;
            if output == Output::Programs {
                return Err(NotUnderstood::Twice(FORMAT));
            }
            if value != JSON {
                return Err(NotUnderstood::OtherFormat(value));
            }
            output = Output::Programs;
        } else if is_an_option_name(argument) {
            return Err(NotUnderstood::NoSuchOption(argument));
        } else {
            return Err(NotUnderstood::Unknown(argument));
        }
    }
    Ok(if files_only {
        Asked::Files(output)
    } else {
        Asked::Whole
    })
}
