//! The output of the check for people (RFC 002, section 6.3). It is ASCII: the sentences are,
//! and a path is shown with every other character as an escape.
//!
//! **regn never says "none", and never counts, where it cannot tell.**

use regn_record::{Entries, Entry, Reading};

use super::{Judged, sentence};
use crate::text::quoted_whole;

/// Where there is no entry at all.
const NOTHING_TO_CHECK: &str = "There is no statement file in this folder. Nothing was checked.";

/// Where regn knows that there is no statement file, and lists an entry that is refused.
const NO_STATEMENT_FILE: &str = "There is no statement file in this folder.";

/// The line under which stands what regn could not read.
const NOT_ALL_READ: &str = "regn could not read all of this folder.";

/// What was not checked, as the RFC words it. It ends the output where the form of at least one
/// statement file was checked.
const NOT_CHECKED: &str =
    "Not checked: who signed them, who sealed them, which keys the record names,
  and whether any was changed after it was written.
  That needs the repository's history. It comes with regn 0.3.0.";

/// What ends the output where the form of no statement file was checked: the lines above speak
/// of files, and there is none that they could mean.
const NONE_CHECKED: &str = "No statement file was checked.";

/// Returns what is printed for what was read.
pub(crate) fn text(reading: &Reading) -> String {
    let mut lines = match reading {
        Reading::NoEntry => vec![NOTHING_TO_CHECK.to_owned()],
        Reading::Entries(entries) => of_the_entries(entries),
    };
    lines.push(String::new());
    lines.join("\n")
}

/// The lines for a folder that has an entry.
fn of_the_entries(entries: &Entries) -> Vec<String> {
    let all = entries.all().iter();
    let (unread, judged): (Vec<&Entry>, Vec<&Entry>) =
        all.partition(|entry| matches!(Judged::of(entry), Judged::NotRead));
    let (files, others): (Vec<&Entry>, Vec<&Entry>) = judged
        .into_iter()
        .partition(|entry| entry.is_statement_file());

    let mut lines = Vec::new();
    if files.is_empty() {
        // What could not be read comes first: nothing stands before it that could be taken
        // for a count of the folder.
        if entries.knows_every_statement_file() {
            lines.push(NO_STATEMENT_FILE.to_owned());
        }
        push_unread(&mut lines, &unread);
        push_others(&mut lines, &others);
        lines.push(NONE_CHECKED.to_owned());
    } else {
        push_files(&mut lines, &files);
        push_others(&mut lines, &others);
        push_unread(&mut lines, &unread);
        lines.push(NOT_CHECKED.to_owned());
    }
    lines
}

/// The two lines that count the statement files, and each that does not follow the form.
fn push_files(lines: &mut Vec<String>, files: &[&Entry]) {
    let noun = if files.len() == 1 {
        "statement file"
    } else {
        "statement files"
    };
    lines.push(format!(
        "Checked: the form of {} {noun} in this folder.",
        files.len()
    ));
    let follow = files
        .iter()
        .filter(|entry| matches!(Judged::of(entry), Judged::Follows(_)))
        .count();
    let verb = if follow == 1 { "follows" } else { "follow" };
    lines.push(format!("  {follow} {verb} the form."));
    for entry in files {
        push_entry(lines, entry);
    }
}

/// The entries that are no statement files and are refused, under a line that counts them.
fn push_others(lines: &mut Vec<String>, others: &[&Entry]) {
    match others.len() {
        0 => return,
        1 => lines.push("1 entry that is no statement file is refused:".to_owned()),
        count => lines.push(format!(
            "{count} entries that are no statement files are refused:"
        )),
    }
    for entry in others {
        push_entry(lines, entry);
    }
}

/// What could not be read, under its line.
fn push_unread(lines: &mut Vec<String>, unread: &[&Entry]) {
    if unread.is_empty() {
        return;
    }
    lines.push(NOT_ALL_READ.to_owned());
    for entry in unread {
        push_entry(lines, entry);
    }
}

/// An entry that does not follow the form: its path, whole, and under it what was found, with
/// the place of a refusal that has one.
fn push_entry(lines: &mut Vec<String>, entry: &Entry) {
    let judged = Judged::of(entry);
    let Some(said) = sentence::of(judged) else {
        return;
    };
    lines.push(format!("  {}", quoted_whole(entry.path())));
    match judged {
        Judged::Refused(refusal) => {
            // A refusal of the entry or of its bytes as a whole has no place.
            let place = refusal.place().map_or_else(String::new, |place| {
                format!(", line {}, column {}", place.line, place.column)
            });
            lines.push(format!("    {}{place}: {said}", refusal.id()));
        }
        _ => lines.push(format!("    {said}")),
    }
}
