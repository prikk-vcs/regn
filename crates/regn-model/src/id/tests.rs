//! Tests of the identifiers.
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

use super::{PatchId, RecordId, StatementId};

/// A patch id of the measurement.
const PATCH: &str = "5057ef3ebf4c4654b8482faee0dd5a9dcd8c9efee2e53a1f1779afd23335fe6a";

/// The two examples of RFC 002, section 7.9.
const STATEMENT: &str = "5057ef3ebf4c4654b8482faee0dd5a9dcd8c9efee2e53a1f1779afd23335fe6a/contribution-0000000000000003";
const RECORD: &str =
    "ddf4de42ed8b7580fcd35717aae6f128bcf399357a3784d3a889c8045dcd66c4/project-0000000000000001";

// holds: CAP-1
#[test]
fn a_patch_id_is_sixty_four_lower_case_digits() {
    assert_eq!(PatchId::new(PATCH).unwrap().to_string(), PATCH);
    assert_eq!(
        format!("{:?}", PatchId::new(PATCH).unwrap()),
        format!("PatchId({PATCH})")
    );
    assert!(PatchId::new(&PATCH[..63]).is_none());
    assert!(PatchId::new(&format!("{PATCH}0")).is_none());
    assert!(PatchId::new(&PATCH.to_uppercase()).is_none());
    assert!(PatchId::new(&PATCH.replacen('5', "g", 1)).is_none());
    assert!(PatchId::new("").is_none());
    assert_ne!(
        PatchId::new(PATCH).unwrap(),
        PatchId::new(&PATCH.replacen('5', "6", 1)).unwrap()
    );
}

// holds: CAP-1
#[test]
fn a_statement_id_is_a_patch_id_a_slash_and_a_name() {
    let id = StatementId::new(STATEMENT).unwrap();
    assert_eq!(id.to_string(), STATEMENT);
    assert_eq!(id.patch(), PatchId::new(PATCH).unwrap());
    assert_eq!(id.name(), "contribution-0000000000000003");
    assert_eq!(format!("{id:?}"), format!("StatementId({STATEMENT})"));
    // The name: 1 to 64 lower-case ASCII letters, digits and `-`.
    for name in ["a", "0", "-", "az09-", &"n".repeat(64)] {
        let text = format!("{PATCH}/{name}");
        assert_eq!(StatementId::new(&text).unwrap().to_string(), text);
    }
}

// holds: CAP-1
#[test]
fn anything_else_is_no_statement_id() {
    let long = "n".repeat(65);
    for name in [
        "",
        long.as_str(),
        "A",
        "a_b",
        "a.json",
        "a b",
        "a/b",
        "é",
        "a\n",
        "a/",
    ] {
        assert!(
            StatementId::new(&format!("{PATCH}/{name}")).is_none(),
            "{name:?}"
        );
    }
    assert!(StatementId::new(PATCH).is_none());
    assert!(StatementId::new("").is_none());
    assert!(StatementId::new("/a").is_none());
    assert!(StatementId::new(&format!("{}/a", &PATCH[..63])).is_none());
    assert!(StatementId::new(&format!("{}/a", PATCH.to_uppercase())).is_none());
    assert!(StatementId::new(&format!("{PATCH} /a")).is_none());
    assert!(StatementId::new(&format!("{PATCH}\\a")).is_none());
    assert!(StatementId::new(&format!("a/{PATCH}")).is_none());
}

// holds: CAP-1
#[test]
fn two_statements_of_one_patch_have_two_ids() {
    let one = StatementId::new(&format!("{PATCH}/a")).unwrap();
    let other = StatementId::new(&format!("{PATCH}/b")).unwrap();
    assert_ne!(one, other);
    assert_eq!(one.patch(), other.patch());
}

// holds: SEC-12
#[test]
fn a_record_id_is_the_statement_id_of_the_root() {
    let record = RecordId::new(RECORD).unwrap();
    assert_eq!(record.to_string(), RECORD);
    assert_eq!(record.root(), &StatementId::new(RECORD).unwrap());
    assert_eq!(format!("{record:?}"), format!("RecordId({RECORD})"));
    assert_ne!(record, RecordId::new(STATEMENT).unwrap());
    assert!(RecordId::new(PATCH).is_none());
    assert!(RecordId::new(&format!("{PATCH}/")).is_none());
    assert!(RecordId::new(&RECORD.to_uppercase()).is_none());
}
