//! The reference page of the record format names the refusal ids that the type has, and no
//! other (RFC 002, section 15, acceptance criterion 7).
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

use regn_record::RefusalId;

/// The page, from the folder of this crate.
const PAGE: &str = "../../docs/src/reference/record-format.md";

/// The heading of the section whose table holds every id once.
const EVERY_ID: &str = "## Every refusal id";

/// The words in marks of code in a cell of a table.
fn code(cell: &str) -> impl Iterator<Item = &str> {
    cell.split('`').skip(1).step_by(2)
}

/// The cells of a row of a table, or `None` for a line that is no row. No cell of the page
/// holds a `|`.
fn cells(line: &str) -> Option<Vec<&str>> {
    let inner = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    Some(inner.split('|').map(str::trim).collect())
}

/// Every word in marks of code of a column "Refusal id", in the whole page or under one
/// heading. A table of the page is read where the head of a column has that name.
fn ids_of_the_tables<'a>(page: &'a str, under: Option<&str>) -> Vec<&'a str> {
    let mut found = Vec::new();
    let mut heading = "";
    let mut column = None;
    let mut in_a_table = false;
    for line in page.lines() {
        if line.starts_with("## ") {
            heading = line;
        }
        let Some(row) = cells(line) else {
            column = None;
            in_a_table = false;
            continue;
        };
        if in_a_table {
            let wanted = under.is_none_or(|under| under == heading);
            if let Some(column) = column.filter(|_| wanted) {
                found.extend(code(row[column]));
            }
        } else {
            // The first row of a table is its head.
            in_a_table = true;
            column = row.iter().position(|&cell| cell == "Refusal id");
        }
    }
    found
}

// holds: CAP-4
#[test]
fn the_page_names_every_refusal_id_and_no_other() {
    let page = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGE))
        .expect("the page is there");
    let of_the_type: Vec<&str> = RefusalId::ALL.iter().map(|id| id.as_str()).collect();

    assert_eq!(
        ids_of_the_tables(&page, Some(EVERY_ID)),
        of_the_type,
        "the table under {EVERY_ID:?} holds each id once, in the order of the type"
    );
    let everywhere = ids_of_the_tables(&page, None);
    assert!(
        everywhere.len() > of_the_type.len(),
        "the page has more tables of ids than the one: {everywhere:?}"
    );
    for id in everywhere {
        assert!(of_the_type.contains(&id), "the type has no id {id:?}");
    }
}
