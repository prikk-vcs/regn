//! Tests of the built program: what it prints, and how it ends (RFC 001, section 6.1).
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

use std::ffi::OsStr;
use std::process::{Command, Output, Stdio};

/// Starts the built program with these arguments, and waits for it.
fn regn<S: AsRef<OsStr>>(args: &[S]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_regn"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("the built program starts")
}

/// What the program wrote to standard output, as text.
fn out(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("standard output is text")
}

/// What the program wrote to standard error, as text.
fn err(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("standard error is text")
}

// holds: UX-5
#[test]
fn the_version_is_one_line_and_a_pass() {
    let output = regn(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        out(&output),
        format!("regn {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(err(&output), "");
}

// holds: UX-5
#[test]
fn help_and_no_argument_give_the_same_fixed_text() {
    let help = regn(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert_eq!(err(&help), "");
    assert_eq!(
        out(&help),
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
    );

    let nothing = regn::<&str>(&[]);
    assert_eq!(nothing.status.code(), Some(0));
    assert_eq!(out(&nothing), out(&help));
    assert_eq!(err(&nothing), "");
}

// holds: UX-5
#[test]
fn an_unknown_argument_ends_with_two() {
    let output = regn(&["--frob"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(out(&output), "");
    assert_eq!(
        err(&output),
        "regn: unknown argument: \"--frob\"\nTry: regn --help\n"
    );
}

// holds: UX-5
#[test]
fn an_argument_after_an_option_ends_with_two() {
    let output = regn(&["--version", "extra"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(out(&output), "");
    assert_eq!(
        err(&output),
        "regn: unexpected argument after --version: \"extra\"\nTry: regn --help\n"
    );

    let output = regn(&["--help", "extra"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(out(&output), "");
    assert_eq!(
        err(&output),
        "regn: unexpected argument after --help: \"extra\"\nTry: regn --help\n"
    );
}

// holds: SEC-4
#[test]
fn an_escape_character_never_reaches_the_terminal() {
    let output = regn(&["\u{1b}[31mred"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.contains(&0x1b));
    assert!(!output.stdout.contains(&0x1b));
    assert_eq!(
        err(&output),
        "regn: unknown argument: \"\\u{1b}[31mred\"\nTry: regn --help\n"
    );
}

// holds: SEC-4
#[cfg(unix)]
#[test]
fn an_argument_that_is_not_text_is_not_understood_and_is_no_defect() {
    use std::os::unix::ffi::OsStrExt;

    let output = regn(&[OsStr::from_bytes(b"--\xff")]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(out(&output), "");
    assert_eq!(
        err(&output),
        "regn: unknown argument: \"--\u{fffd}\"\nTry: regn --help\n"
    );
}

// holds: UX-5
#[cfg(target_os = "linux")]
#[test]
fn an_answer_that_cannot_be_written_ends_with_one() {
    for args in [vec!["--version"], vec!["--help"], vec![]] {
        let full = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .expect("the full device opens");
        let output = Command::new(env!("CARGO_BIN_EXE_regn"))
            .args(&args)
            .stdin(Stdio::null())
            .stdout(full)
            .output()
            .expect("the built program starts");
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert_eq!(err(&output), "regn: could not write its output.\n");
    }
}
