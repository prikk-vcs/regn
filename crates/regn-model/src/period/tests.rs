//! Tests of a period.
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

use super::Period;

// holds: CAP-1
#[test]
fn the_three_shapes_are_periods_and_are_given_back() {
    for text in [
        "2027",
        "0000",
        "9999",
        "2027-02",
        "2027-01",
        "2027-12",
        "2027-02/2027-03",
        "2027-02/2027-02",
        "2026-12/2027-01",
        "2026-01/2027-12",
        "0000-01/9999-12",
    ] {
        assert_eq!(Period::new(text).unwrap().to_string(), text);
    }
}

// holds: CAP-1
#[test]
fn a_month_is_from_01_to_12() {
    for text in [
        "2027-00",
        "2027-13",
        "2027-99",
        "2027-00/2027-01",
        "2027-01/2027-13",
        "2027-13/2027-14",
    ] {
        assert!(Period::new(text).is_none(), "{text}");
    }
}

// holds: CAP-1
#[test]
fn a_period_does_not_end_before_it_begins() {
    for text in [
        "2027-03/2027-02",
        "2027-01/2026-12",
        "2027-12/2026-01",
        "2027-02/2027-01",
        "9999-01/0000-12",
    ] {
        assert!(Period::new(text).is_none(), "{text}");
    }
}

// holds: CAP-1
#[test]
fn anything_else_is_no_period() {
    for text in [
        "",
        "27",
        "202",
        "20270",
        "2027-2",
        "2027-002",
        "2027-02-01",
        "2027/2028",
        "2027-02/2028",
        "2027/2027-02",
        "2027-02/",
        "/2027-02",
        "2027-02/2027-03/2027-04",
        "2027-02 / 2027-03",
        " 2027",
        "2027 ",
        "+027",
        "-027",
        "2027-+1",
        "2027_02",
        "2027.02",
        "202x",
        "2027-0x",
        "\u{ff12}027",
        "2027-\u{0661}\u{0662}",
        "2027-02\n",
        "2027–02",
    ] {
        assert!(Period::new(text).is_none(), "{text:?}");
    }
}
