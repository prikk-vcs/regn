//! Tests of a public key.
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

use super::PublicKey;

/// A key of the measurement, with its throwaway digits.
const KEY: &str = "34ec1bb63e9d0ed4a8e7e681f123483135b668ed1580fbdb7d8068db3749bf50";

// holds: CAP-1
#[test]
fn sixty_four_lower_case_digits_are_a_key_and_are_given_back() {
    assert_eq!(PublicKey::new(KEY).unwrap().to_string(), KEY);
    let every_digit = "0123456789abcdef".repeat(4);
    assert_eq!(
        PublicKey::new(&every_digit).unwrap().to_string(),
        every_digit
    );
    assert_eq!(
        PublicKey::new(&"0".repeat(64)).unwrap().to_string(),
        "0".repeat(64)
    );
    assert_eq!(
        PublicKey::new(&"f".repeat(64)).unwrap().to_string(),
        "f".repeat(64)
    );
}

// holds: CAP-1
#[test]
fn anything_else_is_no_key() {
    assert!(PublicKey::new(&KEY[..63]).is_none());
    assert!(PublicKey::new(&format!("{KEY}0")).is_none());
    assert!(PublicKey::new("").is_none());
    assert!(PublicKey::new(&KEY.to_uppercase()).is_none());
    assert!(PublicKey::new(&KEY.replacen('e', "E", 1)).is_none());
    assert!(PublicKey::new(&KEY.replacen('3', "g", 1)).is_none());
    assert!(PublicKey::new(&KEY.replacen('3', " ", 1)).is_none());
    assert!(PublicKey::new(&KEY.replacen('3', "+", 1)).is_none());
    assert!(PublicKey::new(&format!(" {}", &KEY[..63])).is_none());
    assert!(PublicKey::new(&format!("0x{}", &KEY[..62])).is_none());
    // 64 bytes that are not 64 digits: a digit of another script takes several bytes.
    let other_script = format!("{}\u{0663}", &KEY[..62]);
    assert_eq!(other_script.len(), 64);
    assert!(PublicKey::new(&other_script).is_none());
    // 64 characters that are more than 64 bytes.
    assert!(PublicKey::new(&format!("{}\u{ff11}", &KEY[..63])).is_none());
}

// holds: EV-5
#[test]
fn two_keys_are_the_same_exactly_when_their_bytes_are() {
    let key = PublicKey::new(KEY).unwrap();
    assert_eq!(key, PublicKey::new(KEY).unwrap());
    // Each key that differs from it in one digit is another key.
    for at in 0..64 {
        let digit = if &KEY[at..=at] == "0" { "1" } else { "0" };
        let other = format!("{}{digit}{}", &KEY[..at], &KEY[at + 1..]);
        assert_ne!(key, PublicKey::new(&other).unwrap(), "{other}");
    }
}

// holds: EV-5
#[test]
fn a_key_is_never_shown_shortened() {
    assert_eq!(
        format!("{:?}", PublicKey::new(KEY).unwrap()),
        format!("PublicKey({KEY})")
    );
    assert_eq!(format!("{:.8}", PublicKey::new(KEY).unwrap()), KEY);
    assert_eq!(format!("{:>80}", PublicKey::new(KEY).unwrap()), KEY);
}
