//! Tests of the refusal ids.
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

use super::RefusalId;

/// The ids of RFC 002 as its tables spell them, in the order of section 7.11: the entry and
/// its bytes, the strict form in the order of the table of section 7.3, and the fields in the
/// order of the table of section 7.11.
const AS_THE_RFC_HAS_THEM: [&str; 34] = [
    "not-a-plain-file",
    "stray-file",
    "bad-file-name",
    "too-large",
    "not-utf-8",
    "byte-order-mark",
    "not-json",
    "not-an-object",
    "text-after-the-end",
    "not-a-text-value",
    "duplicate-key",
    "bad-key",
    "bad-escape",
    "hidden-character",
    "too-deep",
    "too-many",
    "too-long",
    "bad-format",
    "unknown-kind",
    "bad-statement-id",
    "bad-public-key",
    "names-what-prikk-knows",
    "neither-root-nor-successor",
    "missing-key",
    "unknown-key",
    "bad-maintainers",
    "bad-text",
    "bad-link",
    "bad-links",
    "bad-subject",
    "bad-work",
    "bad-period",
    "bad-patch-id",
    "bad-evidence",
];

// holds: CAP-4
#[test]
fn every_id_is_spelled_as_the_rfc_has_it_and_stands_in_its_order() {
    let spelled: Vec<&str> = RefusalId::ALL.iter().map(|id| id.as_str()).collect();
    assert_eq!(spelled, AS_THE_RFC_HAS_THEM);
    assert!(RefusalId::ALL.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(RefusalId::BadEvidence.to_string(), "bad-evidence");
}
