//! The page of the kinds of work gives the fourteen words of the core list, and no other as a
//! word of it (RFC 002, sections 7.7 and 15).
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

use std::path::Path;

use regn_model::KindOfWork;

/// The page, from the folder of this crate.
const PAGE: &str = "../../docs/src/reference/kinds-of-work.md";

// holds: CAP-2
#[test]
fn the_page_gives_the_words_of_the_core_list_and_no_other() {
    let page = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGE))
        .expect("the page is there");
    // The page has one table: the core list, a word in the first column of each row. A second
    // table would be read here too, and would fail the test.
    let rows: Vec<&str> = page
        .lines()
        .filter(|line| line.starts_with('|'))
        .skip(2)
        .collect();
    let words: Vec<&str> = rows
        .iter()
        .map(|row| {
            let first = row.split('|').nth(1).expect("a first cell").trim();
            first
                .strip_prefix('`')
                .and_then(|word| word.strip_suffix('`'))
                .unwrap_or_else(|| panic!("the first cell is one word in marks of code: {row}"))
        })
        .collect();

    assert_eq!(words, KindOfWork::CORE);
}
