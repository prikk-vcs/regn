//! The report for programs (RFC 002, section 6.3): one object of JSON, in ASCII.
//!
//! Every field is always there, and one that has no value is `null`. It holds no text of a
//! statement, and no path of the machine.

use regn_json::{Member, Node, Number, Value, write_in_ascii};
use regn_record::Entry;

use super::{Judged, Outcome, sentence};

/// The version of the report. Within it, changes only add.
const SCHEMA_VERSION: &str = "regn-check-files-v0";

/// The one thing that this command checks. The report holds it in a list, as it holds what is
/// not checked.
const CHECKED: &str = "form";

/// What it does not check.
const NOT_CHECKED: [&str; 4] = ["signatures", "seals", "keys-of-the-record", "history"];

/// Returns the report, or `None` where the writer gives no text for it.
pub(crate) fn text(entries: &[Entry], outcome: Outcome) -> Option<String> {
    let not_checked = NOT_CHECKED.iter().map(|word| Node::of(string(word)));
    let report = Value::Object(vec![
        Member::of("schema_version", string(SCHEMA_VERSION)),
        Member::of("result", string(outcome.word())),
        Member::of("checked", Value::Array(vec![Node::of(string(CHECKED))])),
        Member::of("not_checked", Value::Array(not_checked.collect())),
        Member::of(
            "files",
            Value::Array(entries.iter().map(|entry| Node::of(file(entry))).collect()),
        ),
        Member::of("counts", counts(entries)),
    ]);
    write_in_ascii(&report).ok()
}

/// The object of one entry.
fn file(entry: &Entry) -> Value {
    let judged = Judged::of(entry);
    let (result, kind, refusal) = match judged {
        Judged::Follows(statement) => ("follows-the-form", Some(statement.kind().word()), None),
        Judged::UnknownFormat(_) => ("unknown-format", None, None),
        Judged::Refused(refusal) => ("refused", None, Some(refusal)),
        Judged::NotRead => ("not-read", None, None),
    };
    let place = refusal.and_then(regn_record::Refusal::place);
    let format = entry.format().map(ToString::to_string);
    Value::Object(vec![
        Member::of("path", string(entry.path())),
        Member::of("result", string(result)),
        Member::of("format", or_null(format.as_deref().map(string))),
        Member::of("kind", or_null(kind.map(string))),
        Member::of(
            "refusal",
            or_null(refusal.map(|refusal| string(refusal.id().as_str()))),
        ),
        Member::of("line", or_null(place.map(|place| number(place.line)))),
        Member::of("column", or_null(place.map(|place| number(place.column)))),
        Member::of("sentence", or_null(sentence::of(judged).map(Value::String))),
    ])
}

/// The four numbers, which add up to the number of entries.
fn counts(entries: &[Entry]) -> Value {
    let count = |of_this_kind: fn(Judged<'_>) -> bool| {
        number(
            entries
                .iter()
                .map(Judged::of)
                .filter(|&judged| of_this_kind(judged))
                .count(),
        )
    };
    Value::Object(vec![
        Member::of(
            "follows_the_form",
            count(|judged| matches!(judged, Judged::Follows(_))),
        ),
        Member::of(
            "refused",
            count(|judged| matches!(judged, Judged::Refused(_))),
        ),
        Member::of(
            "unknown_format",
            count(|judged| matches!(judged, Judged::UnknownFormat(_))),
        ),
        Member::of(
            "not_read",
            count(|judged| matches!(judged, Judged::NotRead)),
        ),
    ])
}

/// A string of the report.
fn string(text: &str) -> Value {
    Value::String(text.to_owned())
}

/// A number of the report.
fn number(number: usize) -> Value {
    Value::Number(Number::from(number))
}

/// The value, or `null` where there is none.
fn or_null(value: Option<Value>) -> Value {
    value.unwrap_or(Value::Null)
}
