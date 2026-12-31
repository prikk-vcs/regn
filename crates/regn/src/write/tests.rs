//! Tests of the sentences of `regn write` that no run of the built program gives in a test.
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

use regn_record::{PutCause, RefusalId};

use super::{of_the_cause, stays};

// holds: PRV-5, UX-5
#[test]
fn what_could_not_be_taken_away_is_named() {
    assert_eq!(
        stays(".regn/statements/a.json"),
        "regn could not take away what it made: .regn/statements/a.json stays."
    );
}

// holds: UX-5
#[test]
fn each_cause_names_what_it_is_about() {
    let said = |cause| of_the_cause(&cause);
    assert_eq!(
        said(PutCause::Unwritable(RefusalId::TooLarge)),
        "regn: too-large: the statement would be longer than 16,384 bytes."
    );
    assert_eq!(
        said(PutCause::NotRead(".")),
        "regn: could not read the folder in which it was run."
    );
    assert_eq!(
        said(PutCause::NotRead(".regn")),
        "regn: could not read .regn."
    );
    assert_eq!(
        said(PutCause::NotMade(".regn".to_owned())),
        "regn: could not make .regn."
    );
}
