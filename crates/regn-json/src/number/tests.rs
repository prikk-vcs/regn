//! Tests of a number that is kept as its spelling.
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

use super::Number;

// holds: CAP-4
#[test]
fn every_form_that_json_allows_is_kept_as_it_is_spelled() {
    for spelling in [
        "0",
        "-0",
        "7",
        "-12",
        "1.5",
        "0.0",
        "-0.25",
        "1e5",
        "1E5",
        "1e+5",
        "1E-5",
        "12.50e-10",
        "0e0",
    ] {
        assert_eq!(Number::new(spelling).unwrap().spelling(), spelling);
    }
}

// holds: SEC-4
#[test]
fn a_form_that_json_does_not_allow_is_no_number() {
    for spelling in [
        "", "-", "+1", "01", "-01", "1.", ".5", "1.e5", "1e", "1e+", "0x10", "1 ", " 1", "1,",
        "NaN", "Infinity", "1_000", "1.5.5", "--1", "١",
    ] {
        assert_eq!(Number::new(spelling), None, "{spelling:?}");
    }
}

// holds: CAP-4
#[test]
fn a_count_is_a_number() {
    assert_eq!(Number::from(0).spelling(), "0");
    assert_eq!(Number::from(16_384).spelling(), "16384");
    assert_eq!(Number::from(usize::MAX).spelling(), usize::MAX.to_string());
}
