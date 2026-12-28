//! Planted: a test that fails.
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

// holds: PU-8
#[test]
fn planted() {
    assert_eq!(1, 2, "planted");
}
