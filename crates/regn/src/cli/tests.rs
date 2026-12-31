//! Tests of what the command understands and of the texts that it writes.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    clippy::panic,
    clippy::unreachable,
    clippy::disallowed_methods
)]

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

use super::run;

/// A writer that cannot be written to.
struct Broken;

impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("planted"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("planted"))
    }
}

/// Runs the command, and returns its exit code, its output and its errors.
fn ran(args: &[&str]) -> (u8, String, String) {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run(&args, Path::new("."), &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// The help text of RFC 001, section 6.1, word for word. Only the version is not written out.
fn help_text() -> String {
    format!(
        "regn {}\n\
         A contribution network for people and projects, built beside the Prikk version-control system.\n\
         \n\
         This version has no commands yet.\n\
         \n\
         Usage:\n\
         \x20 regn --version    print the version\n\
         \x20 regn --help       print this text\n\
         \n\
         Documentation: https://prikk-vcs.github.io/regn/docs/\n",
        env!("CARGO_PKG_VERSION")
    )
}

// holds: UX-5
#[test]
fn the_version_is_one_line() {
    let (code, out, err) = ran(&["--version"]);
    assert_eq!(code, 0);
    assert_eq!(out, format!("regn {}\n", env!("CARGO_PKG_VERSION")));
    assert_eq!(err, "");
}

// holds: UX-5
#[test]
fn help_is_the_fixed_text() {
    let (code, out, err) = ran(&["--help"]);
    assert_eq!(code, 0);
    assert_eq!(out, help_text());
    assert_eq!(err, "");
}

// holds: UX-5
#[test]
fn no_argument_gives_the_help_text() {
    assert_eq!(ran(&[]), ran(&["--help"]));
}

// holds: UX-5
#[test]
fn an_unknown_argument_is_not_understood() {
    let (code, out, err) = ran(&["--frob"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(
        err,
        "regn: unknown argument: \"--frob\"\nTry: regn --help\n"
    );
}

// holds: UX-5
#[test]
fn only_the_first_unknown_argument_is_named() {
    let (code, _, err) = ran(&["check", "--version"]);
    assert_eq!(code, 2);
    assert_eq!(err, "regn: unknown argument: \"check\"\nTry: regn --help\n");
}

// holds: UX-5
#[test]
fn nothing_may_follow_an_option() {
    let (code, out, err) = ran(&["--version", "extra", "more"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(
        err,
        "regn: unexpected argument after --version: \"extra\"\nTry: regn --help\n"
    );

    let (code, out, err) = ran(&["--help", "--version"]);
    assert_eq!(code, 2);
    assert_eq!(out, "");
    assert_eq!(
        err,
        "regn: unexpected argument after --help: \"--version\"\nTry: regn --help\n"
    );
}

// holds: UX-5
#[test]
fn an_empty_argument_can_be_seen() {
    let (code, _, err) = ran(&[""]);
    assert_eq!(code, 2);
    assert_eq!(err, "regn: unknown argument: \"\"\nTry: regn --help\n");
}

// holds: SEC-4
#[test]
fn an_argument_reaches_no_terminal_as_a_command() {
    let (code, _, err) = ran(&["\u{1b}[31mred"]);
    assert_eq!(code, 2);
    assert_eq!(
        err,
        "regn: unknown argument: \"\\u{1b}[31mred\"\nTry: regn --help\n"
    );
    assert!(!err.contains('\u{1b}'));
}

// holds: UX-5
#[test]
fn an_answer_that_cannot_be_written_is_not_a_pass() {
    for args in [vec![], vec!["--help"], vec!["--version"]] {
        let args: Vec<OsString> = args.into_iter().map(OsString::from).collect();
        let mut err = Vec::new();
        assert_eq!(run(&args, Path::new("."), &mut Broken, &mut err), 1);
        assert_eq!(
            String::from_utf8(err).unwrap(),
            "regn: could not write its output.\n"
        );
    }
}

// holds: UX-5
#[test]
fn the_exit_code_speaks_when_nothing_can_be_written() {
    let version = [OsString::from("--version")];
    assert_eq!(run(&version, Path::new("."), &mut Broken, &mut Broken), 1);
    let unknown = [OsString::from("--frob")];
    assert_eq!(run(&unknown, Path::new("."), &mut Broken, &mut Broken), 2);
}
