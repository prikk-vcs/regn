//! The first step of `regn write`: understanding the arguments (RFC 002, section 6.2).
//!
//! An option and its value are two arguments, in any order. The argument after an option is
//! its value, whatever it holds, unless it is the name of an option of regn.

use std::ffi::{OsStr, OsString};

use regn_model::KindOfStatement;

use crate::text::quoted;

/// The names of the options of every command of this release. None of them is ever a value.
const NAMES: [&str; 16] = [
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
    "--help",
    "--version",
];

/// An option of `regn write`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Named {
    /// `--speaker`
    Speaker,
    /// `--name`
    Name,
    /// `--maintainer`
    Maintainer,
    /// `--about`
    About,
    /// `--link`
    Link,
    /// `--record`
    Record,
    /// `--replaces`
    Replaces,
    /// `--work`
    Work,
    /// `--subject`
    Subject,
    /// `--period`
    Period,
    /// `--patch`
    Patch,
    /// `--of`
    Of,
}

impl Named {
    /// Returns the name of the option.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Speaker => "--speaker",
            Self::Name => "--name",
            Self::Maintainer => "--maintainer",
            Self::About => "--about",
            Self::Link => "--link",
            Self::Record => "--record",
            Self::Replaces => "--replaces",
            Self::Work => "--work",
            Self::Subject => "--subject",
            Self::Period => "--period",
            Self::Patch => "--patch",
            Self::Of => "--of",
        }
    }

    /// Says whether the option may be given several times.
    fn may_repeat(self) -> bool {
        matches!(self, Self::Maintainer | Self::Link | Self::Patch)
    }
}

/// The options that a form of the command has, and those of them that it requires.
fn form(kind: KindOfStatement) -> (&'static [Named], &'static [Named]) {
    use Named::{
        About, Link, Maintainer, Name, Of, Patch, Period, Record, Replaces, Speaker, Subject, Work,
    };
    match kind {
        KindOfStatement::Project => (
            &[Speaker, Name, Maintainer, About, Link, Record, Replaces],
            &[Speaker, Name, Maintainer],
        ),
        KindOfStatement::Contribution => (
            &[
                Record, Speaker, Work, Subject, About, Period, Patch, Link, Replaces,
            ],
            &[Record, Speaker, Work, Subject],
        ),
        KindOfStatement::Withdrawal => (&[Record, Speaker, Of], &[Record, Speaker, Of]),
    }
}

/// What a command `regn write` gives, once it is understood.
#[derive(Debug)]
pub(crate) struct Given {
    /// The kind of statement.
    pub(crate) kind: KindOfStatement,
    /// The options with their values, in the order of the arguments.
    pub(crate) options: Vec<(Named, OsString)>,
}

/// Why `regn write` is not understood.
#[derive(Debug)]
pub(crate) enum NotUnderstood<'a> {
    /// Nothing follows `write`, or what follows it is no kind of statement.
    NoKind(Option<&'a OsStr>),
    /// An argument that regn does not know at its place.
    Unknown(&'a OsStr),
    /// An option of regn that this form does not have.
    NotOfThisForm(KindOfStatement, &'a OsStr),
    /// An option without its value.
    NoValue(Named),
    /// An option that may be given once is given twice.
    Twice(Named),
    /// A required option is missing.
    Missing(KindOfStatement, Named),
}

impl NotUnderstood<'_> {
    /// Returns the sentence that names what was not understood.
    pub(crate) fn sentence(&self) -> String {
        match self {
            Self::NoKind(argument) => {
                let needs = "regn: regn write needs a kind of statement: project, contribution \
                             or withdrawal";
                argument.map_or_else(
                    || needs.to_owned(),
                    |argument| format!("{needs}, not {}", quoted(&argument.to_string_lossy())),
                )
            }
            Self::Unknown(argument) => {
                let shown = quoted(&argument.to_string_lossy());
                format!("regn: unknown argument: {shown}")
            }
            // The argument is one of `NAMES`, and so it is shown as it is.
            Self::NotOfThisForm(kind, option) => {
                format!(
                    "regn: regn write {kind} has no option {}",
                    option.to_string_lossy()
                )
            }
            Self::NoValue(option) => format!("regn: the option {} has no value", option.name()),
            Self::Twice(option) => format!("regn: the option {} is given twice", option.name()),
            Self::Missing(kind, option) => {
                format!("regn: regn write {kind} needs the option {}", option.name())
            }
        }
    }
}

/// Says whether an argument is the name of an option of regn.
fn is_a_name(argument: &OsStr) -> bool {
    NAMES.iter().any(|&name| argument == OsStr::new(name))
}

/// Understands what follows `write`.
///
/// # Errors
///
/// Returns why the command is not understood: the first fault in the order of the arguments,
/// and a missing option where there is no other.
pub(crate) fn understand(args: &[OsString]) -> Result<Given, NotUnderstood<'_>> {
    let Some((first, rest)) = args.split_first() else {
        return Err(NotUnderstood::NoKind(None));
    };
    let kind = first
        .to_str()
        .and_then(KindOfStatement::new)
        .ok_or(NotUnderstood::NoKind(Some(first)))?;
    let (defined, required) = form(kind);
    let mut options: Vec<(Named, OsString)> = Vec::new();
    let mut rest = rest.iter();
    while let Some(argument) = rest.next() {
        let Some(&option) = defined.iter().find(|option| argument == option.name()) else {
            return Err(if is_a_name(argument) {
                NotUnderstood::NotOfThisForm(kind, argument)
            } else {
                NotUnderstood::Unknown(argument)
            });
        };
        let value = rest
            .next()
            .filter(|value| !is_a_name(value))
            .ok_or(NotUnderstood::NoValue(option))?;
        if !option.may_repeat() && options.iter().any(|&(held, _)| held == option) {
            return Err(NotUnderstood::Twice(option));
        }
        options.push((option, value.clone()));
    }
    let missing = required
        .iter()
        .find(|&&option| options.iter().all(|&(held, _)| held != option));
    match missing {
        Some(&option) => Err(NotUnderstood::Missing(kind, option)),
        None => Ok(Given { kind, options }),
    }
}
