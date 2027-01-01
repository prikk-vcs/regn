//! What the pages show of regn under its name and version is what the program prints (RFC 002,
//! section 15, acceptance criteria 7 and 8): the help, the version, and what `regn check` says
//! where it cannot check.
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
use std::process::{Command, Stdio};

/// The pages of this unit, from the folder of this crate.
const PAGES: [&str; 3] = [
    "../../docs/src/reference/record-format.md",
    "../../docs/src/reference/kinds-of-work.md",
    "../../docs/src/guide/a-first-record.md",
];

/// What the built program writes, on the one stream and the other.
fn printed(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_regn"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("the built program starts");
    let mut text = String::from_utf8(output.stdout).expect("standard output is text");
    text.push_str(&String::from_utf8(output.stderr).expect("standard error is text"));
    text
}

/// The blocks of `page` that are marked as text, each with the line feed that ends it.
fn blocks_of_text(page: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut block: Option<String> = None;
    for line in page.lines() {
        match &mut block {
            None if line == "```text" => block = Some(String::new()),
            None => {}
            Some(_) if line == "```" => blocks.extend(block.take()),
            Some(text) => {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    assert!(block.is_none(), "a block of the page does not end");
    blocks
}

/// Says whether a block begins as an output of regn that names its version begins.
fn names_the_version(block: &str) -> bool {
    block
        .strip_prefix("regn ")
        .is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_digit()))
}

// holds: UX-5
#[test]
fn what_the_pages_show_of_the_help_is_what_the_program_prints() {
    let help = printed(&["--help"]);
    let outputs = [help.clone(), printed(&["--version"]), printed(&["check"])];

    let mut help_shown = 0;
    for name in PAGES {
        let page = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name))
            .expect("the page is there");
        for block in blocks_of_text(&page) {
            if names_the_version(&block) {
                assert!(
                    outputs.contains(&block),
                    "{name} shows what the program does not print:\n{block}"
                );
                help_shown += usize::from(block == help);
            }
        }
    }
    assert!(help_shown > 0, "no page shows the help");
}
