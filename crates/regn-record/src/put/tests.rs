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

use super::{PutCause, not_made, of_the_store_call};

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

// holds: SEC-4
#[test]
fn a_store_call_that_is_not_offered_is_no_failure_and_every_other_error_is() {
    let answer = |kind| of_the_store_call(Err(io::Error::from(kind)));
    for kind in [io::ErrorKind::Unsupported, io::ErrorKind::InvalidInput] {
        assert!(answer(kind).is_ok(), "{kind:?}");
    }
    for kind in [
        io::ErrorKind::Other,
        io::ErrorKind::PermissionDenied,
        io::ErrorKind::StorageFull,
        io::ErrorKind::QuotaExceeded,
        io::ErrorKind::Interrupted,
        io::ErrorKind::TimedOut,
        io::ErrorKind::NotFound,
        io::ErrorKind::WriteZero,
    ] {
        assert_eq!(answer(kind).map_err(|error| error.kind()), Err(kind));
    }
    assert!(of_the_store_call(Ok(())).is_ok());
}
