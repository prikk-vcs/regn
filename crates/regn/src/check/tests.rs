//! Tests of the sentences of `regn check`, each of them, whether or not a run gives it.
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

use std::collections::BTreeSet;

use regn_record::RefusalId;

use super::sentence::of_the_id;
use super::{CANNOT_CHECK_MORE, Judged, sentence};

// holds: EV-4, SEC-4, UX-5
#[test]
fn each_refusal_id_has_one_sentence_of_its_own() {
    let mut seen = BTreeSet::new();
    for id in RefusalId::ALL {
        let said = of_the_id(id);
        assert!(seen.insert(said), "{id}: {said}");
        assert!(said.ends_with('.'), "{id}: {said}");
        assert!(said.chars().all(|c| matches!(c, ' '..='~')), "{id}: {said}");
        for word in ["sound", "valid", "verified"] {
            assert!(!said.to_lowercase().contains(word), "{id}: {said}");
        }
    }
    assert_eq!(seen.len(), 34);
}

// holds: UX-5
#[test]
fn what_could_not_be_read_is_not_said_to_be_refused() {
    assert_eq!(
        sentence::of(Judged::NotRead).as_deref(),
        Some("regn could not read it.")
    );
}

// holds: EV-4
#[test]
fn the_command_that_checks_the_form_stands_on_a_line_of_its_own() {
    let lines: Vec<&str> = CANNOT_CHECK_MORE.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].ends_with("This checks the form of the files:"));
    assert_eq!(lines[1], "  regn check --files-only");
}
