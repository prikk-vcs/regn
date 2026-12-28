//! Tests of the catch: a defect of regn ends with the fixed message and the exit code for it.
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

use std::io::{self, Write};
use std::sync::Once;

use super::{file_name, guarded, install_hook, message};

/// The fixed message of RFC 001, section 7.4, for a place.
fn fixed_message(place: &str) -> String {
    format!(
        "regn: an internal fault ({place}). This is a defect of regn, not of your input. \
         Please report it: https://github.com/prikk-vcs/regn/issues\n"
    )
}

/// Installs the hook once for all tests of this program, as the entry of regn does.
fn with_the_hook() {
    static INSTALLED: Once = Once::new();
    INSTALLED.call_once(install_hook);
}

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

// holds: UX-5, SEC-4
#[test]
fn a_panic_ends_with_the_fixed_message_and_nothing_else() {
    with_the_hook();
    let mut err = Vec::new();
    let line = line!() + 1;
    let code = guarded(|_| panic!("a secret from the input"), &mut err);
    assert_eq!(code, 1);
    let said = String::from_utf8(err).unwrap();
    assert_eq!(said, fixed_message(&format!("tests.rs:{line}")));
    assert!(!said.contains("secret"));
}

// holds: UX-5, SEC-4
#[test]
fn a_panic_with_a_value_that_is_no_text_ends_the_same_way() {
    with_the_hook();
    let mut err = Vec::new();
    let line = line!() + 1;
    let code = guarded(|_| std::panic::panic_any(7_u32), &mut err);
    assert_eq!(code, 1);
    assert_eq!(
        String::from_utf8(err).unwrap(),
        fixed_message(&format!("tests.rs:{line}"))
    );
}

// holds: UX-5
#[test]
fn what_does_not_panic_keeps_its_own_code_and_its_own_words() {
    with_the_hook();
    for code in [0, 1, 2] {
        let mut err = Vec::new();
        let returned = guarded(
            |err| {
                write!(err, "its own words").unwrap();
                code
            },
            &mut err,
        );
        assert_eq!(returned, code);
        assert_eq!(String::from_utf8(err).unwrap(), "its own words");
    }
}

// holds: UX-5
#[test]
fn the_exit_code_speaks_when_the_message_cannot_be_written() {
    with_the_hook();
    assert_eq!(guarded(|_| panic!("planted"), &mut Broken), 1);
}

// holds: UX-5
#[test]
fn a_second_defect_names_its_own_place() {
    with_the_hook();
    let mut first = Vec::new();
    guarded(|_| panic!("first"), &mut first);
    let mut second = Vec::new();
    let line = line!() + 1;
    guarded(|_| panic!("second"), &mut second);
    assert_eq!(
        String::from_utf8(second).unwrap(),
        fixed_message(&format!("tests.rs:{line}"))
    );
}

// holds: SEC-4
#[test]
fn the_place_holds_no_folder() {
    assert_eq!(file_name("crates/regn/src/cli.rs"), "cli.rs");
    assert_eq!(file_name("crates\\regn\\src\\cli.rs"), "cli.rs");
    assert_eq!(file_name("/a/b\\c/d.rs"), "d.rs");
    assert_eq!(file_name("cli.rs"), "cli.rs");
    assert_eq!(file_name(""), "");
}

// holds: UX-5
#[test]
fn a_place_that_is_not_known_is_said_to_be_unknown() {
    assert_eq!(
        format!("{}\n", message(None)),
        fixed_message("place unknown")
    );
}
