//! Tests of the putting of a file that need no file.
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

use std::io;

use super::{PutCause, not_made};

// holds: SEC-4
#[test]
fn an_entry_that_is_there_is_told_from_one_that_cannot_be_made() {
    let cause = |kind| not_made(&io::Error::from(kind), "a");
    assert_eq!(
        cause(io::ErrorKind::AlreadyExists),
        PutCause::Taken("a".to_owned())
    );
    assert_eq!(
        cause(io::ErrorKind::PermissionDenied),
        PutCause::NotMade("a".to_owned())
    );
}
