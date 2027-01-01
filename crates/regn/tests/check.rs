//! Tests of the built program: what `regn check` says of a folder, for people and for
//! programs (RFC 002, sections 6.3, 7.1 and 12).
//!
//! A test that the system or the rights of the run do not allow says on standard error that
//! it did not run.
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

use std::ffi::OsStr;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use regn_json::{Options, Value, read};

/// Says that a test did not run. A direct write: the harness keeps what `eprintln!` writes
/// in a test that passes.
fn did_not_run(what: &str) {
    let line = format!("did not run: {what}\n");
    std::io::stderr().write_all(line.as_bytes()).unwrap();
}

/// Holds one output of this release against the words that none holds (RFC 002, section 12).
fn no_word_of_judgement(streams: &[&[u8]]) {
    for stream in streams {
        let text = String::from_utf8_lossy(stream).to_lowercase();
        for word in ["sound", "valid", "verified"] {
            assert!(!text.contains(word), "{word}: {text}");
        }
    }
}

/// A new, empty folder for one test.
fn root(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("check")
        .join(name);
    if path.exists() {
        #[cfg(unix)]
        open_again(&path);
        fs::remove_dir_all(&path).unwrap();
    }
    fs::create_dir_all(&path).unwrap();
    path
}

/// Gives back the rights that a test took away, also after a run that failed half way.
#[cfg(unix)]
fn open_again(folder: &Path) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).unwrap();
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            open_again(&entry.path());
        } else if kind.is_file() {
            fs::set_permissions(entry.path(), fs::Permissions::from_mode(0o600)).unwrap();
        }
    }
}

/// A folder with `.regn/statements/` and these statement files.
fn record(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = root(name);
    fs::create_dir_all(root.join(".regn/statements")).unwrap();
    for (file, text) in files {
        fs::write(root.join(".regn/statements").join(file), text).unwrap();
    }
    root
}

/// Starts the built program in `root` with these arguments, and waits for it.
fn regn<S: AsRef<OsStr>>(root: &Path, args: &[S]) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_regn"))
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .expect("the built program starts");
    no_word_of_judgement(&[&output.stdout, &output.stderr]);
    output
}

/// Runs `regn check --files-only`: its exit code and its output. Nothing stands on standard
/// error, and every byte of the output is ASCII that a terminal obeys nothing of.
fn check(root: &Path) -> (i32, String) {
    let output = regn(root, &["check", "--files-only"]);
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "");
    assert!(is_plain(&output.stdout), "{:?}", output.stdout);
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stdout).unwrap(),
    )
}

/// Every byte is a line feed or lies within 0x20 to 0x7E.
fn is_plain(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .all(|&byte| byte == b'\n' || (0x20..=0x7E).contains(&byte))
}

/// Reads the report as ordinary JSON: every kind of value, and every escape.
const ORDINARY: Options = Options {
    whole_text_is_an_object: true,
    only_text_values: false,
    only_the_two_escapes: false,
    keys_of_regns_shape: false,
    refused: |_| false,
    deepest_level: 8,
    most_members_of_an_array: 10_000,
    most_bytes_of_a_string: 10_000,
};

/// The members of an object, which has exactly these keys in this order.
fn members<'a>(value: &'a Value, keys: &[&str]) -> Vec<&'a Value> {
    let Value::Object(members) = value else {
        panic!("no object: {value:?}");
    };
    let held: Vec<&str> = members.iter().map(|member| member.key.as_str()).collect();
    assert_eq!(held, keys);
    members.iter().map(|member| &member.value.value).collect()
}

/// A string, or `None` for `null`.
fn text(value: &Value) -> Option<&str> {
    match value {
        Value::String(text) => Some(text),
        Value::Null => None,
        other => panic!("neither a string nor null: {other:?}"),
    }
}

/// A number, or `None` for `null`.
fn number(value: &Value) -> Option<usize> {
    match value {
        Value::Number(number) => Some(number.spelling().parse().unwrap()),
        Value::Null => None,
        other => panic!("neither a number nor null: {other:?}"),
    }
}

/// One object of `files`.
#[derive(Debug, PartialEq, Eq)]
struct Reported {
    path: String,
    result: String,
    format: Option<String>,
    kind: Option<String>,
    refusal: Option<String>,
    place: Option<(usize, usize)>,
    sentence: Option<String>,
}

/// A report, once it has the shape of the table of section 6.3.
#[derive(Debug)]
struct Report {
    result: String,
    files: Vec<Reported>,
    /// `follows_the_form`, `refused`, `unknown_format`, `not_read`.
    counts: [usize; 4],
}

/// Holds a report against the table: every field is there, `null` stands exactly where the
/// table says, and the counts add up.
fn held(root: &Path, code: i32, raw: &str) -> Report {
    assert!(is_plain(raw.as_bytes()), "{raw}");
    // No path of the machine.
    let here = root.to_str().unwrap();
    assert!(!raw.contains(here), "{raw}");
    let whole = read(raw, &ORDINARY).unwrap_or_else(|fault| panic!("{fault:?}: {raw}"));
    let [schema, result, checked, not_checked, files, counts] = members(
        &whole.value,
        &[
            "schema_version",
            "result",
            "checked",
            "not_checked",
            "files",
            "counts",
        ],
    )[..] else {
        panic!("six members");
    };
    assert_eq!(text(schema), Some("regn-check-files-v0"));
    let Value::Array(checked) = checked else {
        panic!("a list");
    };
    let checked: Vec<_> = checked.iter().map(|node| text(&node.value)).collect();
    assert_eq!(checked, [Some("form")]);
    let Value::Array(not_checked) = not_checked else {
        panic!("a list");
    };
    let not_checked: Vec<_> = not_checked.iter().map(|node| text(&node.value)).collect();
    assert_eq!(
        not_checked,
        ["signatures", "seals", "keys-of-the-record", "history"].map(Some)
    );
    let Value::Array(files) = files else {
        panic!("a list");
    };
    let files: Vec<Reported> = files.iter().map(|node| reported(&node.value)).collect();
    let counts: Vec<usize> = members(
        counts,
        &["follows_the_form", "refused", "unknown_format", "not_read"],
    )
    .into_iter()
    .map(|value| number(value).unwrap())
    .collect();
    let counts: [usize; 4] = counts.try_into().unwrap();
    let of = |result: &str| files.iter().filter(|file| file.result == result).count();
    assert_eq!(
        counts,
        [
            of("follows-the-form"),
            of("refused"),
            of("unknown-format"),
            of("not-read")
        ]
    );
    assert_eq!(counts.iter().sum::<usize>(), files.len(), "{raw}");
    let expected = if files.is_empty() {
        "nothing-checked"
    } else if counts[1] + counts[2] > 0 {
        "not-in-order"
    } else if counts[3] > 0 {
        "not-read"
    } else {
        "in-order"
    };
    let result = text(result).unwrap();
    assert_eq!(result, expected, "{raw}");
    assert_eq!(code, i32::from(result != "in-order"), "{raw}");
    let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    assert_eq!(paths, sorted);
    Report {
        result: result.to_owned(),
        files,
        counts,
    }
}

/// Holds one object of `files` against the table.
fn reported(value: &Value) -> Reported {
    let [path, result, format, kind, refusal, line, column, sentence] = members(
        value,
        &[
            "path", "result", "format", "kind", "refusal", "line", "column", "sentence",
        ],
    )[..] else {
        panic!("eight members");
    };
    let result = text(result).unwrap();
    assert!(["follows-the-form", "refused", "unknown-format", "not-read"].contains(&result));
    let follows = result == "follows-the-form";
    assert_eq!(text(kind).is_some(), follows);
    assert_eq!(text(refusal).is_some(), result == "refused");
    assert_eq!(text(sentence).is_none(), follows);
    assert_eq!(number(line).is_some(), number(column).is_some());
    assert!(number(line).is_none() || result == "refused");
    assert!(text(format).is_none() || result != "not-read");
    assert!(text(format).is_some() || !["follows-the-form", "unknown-format"].contains(&result));
    Reported {
        path: text(path).unwrap().to_owned(),
        result: result.to_owned(),
        format: text(format).map(str::to_owned),
        kind: text(kind).map(str::to_owned),
        refusal: text(refusal).map(str::to_owned),
        place: number(line).zip(number(column)),
        sentence: text(sentence).map(str::to_owned),
    }
}

/// Runs `regn check --files-only --format json`, and holds the report against the table.
fn report(root: &Path) -> (Report, String) {
    let output = regn(root, &["check", "--files-only", "--format", "json"]);
    assert_eq!(String::from_utf8(output.stderr).unwrap(), "");
    let raw = String::from_utf8(output.stdout).unwrap();
    (held(root, output.status.code().unwrap(), &raw), raw)
}

fn key(pair: &str) -> String {
    pair.repeat(32)
}

/// A withdrawal that follows the form, with this speaker and this format.
fn withdrawal_of(format: &str, speaker: &str) -> String {
    format!(
        "{{\n  \"format\": \"{format}\",\n  \"kind\": \"withdrawal\",\n  \"record\": \"{d4}/project-0000000000000001\",\n  \"speaker\": \"{speaker}\",\n  \"of\": \"{d4}/contribution-0000000000000003\"\n}}\n",
        d4 = key("d4")
    )
}

/// A file that follows the form.
fn good() -> String {
    withdrawal_of("regn-statement-v0", &key("a1"))
}

/// A file that is `bad-public-key` at line 5, column 14.
fn refused() -> String {
    withdrawal_of("regn-statement-v0", "x")
}

/// A file in a format that no regn knows.
fn later() -> String {
    withdrawal_of("regn-statement-v999", &key("a1"))
}

// The texts of RFC 002, section 6.3, and the sentences of four ids, word for word.
const NOT_CHECKED: &str = "Not checked: who signed them, who sealed them, which keys the record names,\n  and whether any was changed after it was written.\n  That needs the repository's history. It comes with regn 0.3.0.\n";
const NONE_CHECKED: &str = "No statement file was checked.\n";
const NOTHING: &str = "There is no statement file in this folder. Nothing was checked.\n";
const NO_STATEMENT_FILE: &str = "There is no statement file in this folder.\n";
const NOT_ALL_READ: &str = "regn could not read all of this folder.\n";
const BAD_KEY: &str =
    "bad-public-key, line 5, column 14: A public key is not 64 lower-case hexadecimal digits.";
const BAD_NAME: &str = "bad-file-name: A statement file's name is 1 to 64 lower-case letters, digits and \"-\", then \".json\".";
const STRAY: &str = "stray-file: \".regn\" is a folder that may hold nothing but the folder \"statements\", which may hold nothing but plain files.";
const NO_PLAIN: &str = "not-a-plain-file: It is neither a plain file nor a plain folder; it may be a link. It was not opened.";

// holds: CAP-4, EV-4
#[test]
fn a_folder_whose_files_all_follow_the_form_is_a_pass() {
    let root = root("all-follow");
    let a1 = key("a1");
    let record = format!("{}/project-0000000000000001", key("d4"));
    let of = format!("{}/contribution-0000000000000003", key("d4"));
    let written: [&[&str]; 3] = [
        &[
            "write",
            "project",
            "--speaker",
            &a1,
            "--name",
            "Example",
            "--maintainer",
            &a1,
        ],
        &[
            "write",
            "contribution",
            "--record",
            &record,
            "--speaker",
            &a1,
            "--work",
            "code",
            "--subject",
            "speaker",
        ],
        &[
            "write",
            "withdrawal",
            "--record",
            &record,
            "--speaker",
            &a1,
            "--of",
            &of,
        ],
    ];
    for args in written {
        assert_eq!(regn(&root, args).status.code(), Some(0));
    }
    let expected = format!(
        "Checked: the form of 3 statement files in this folder.\n  3 follow the form.\n{NOT_CHECKED}"
    );
    assert_eq!(check(&root), (0, expected));
    let (report, _) = report(&root);
    assert_eq!(report.result, "in-order");
    assert_eq!(report.counts, [3, 0, 0, 0]);
    let kinds: Vec<_> = report
        .files
        .iter()
        .map(|file| file.kind.as_deref())
        .collect();
    assert_eq!(kinds, ["contribution", "project", "withdrawal"].map(Some));
}

// holds: CAP-4, INT-6
#[test]
fn the_report_has_its_fields_in_the_order_of_the_table() {
    let root = record("layout", &[("a.json", &good()), ("b.json", &refused())]);
    let expected = r#"{
  "schema_version": "regn-check-files-v0",
  "result": "not-in-order",
  "checked": [
    "form"
  ],
  "not_checked": [
    "signatures",
    "seals",
    "keys-of-the-record",
    "history"
  ],
  "files": [
    {
      "path": ".regn/statements/a.json",
      "result": "follows-the-form",
      "format": "regn-statement-v0",
      "kind": "withdrawal",
      "refusal": null,
      "line": null,
      "column": null,
      "sentence": null
    },
    {
      "path": ".regn/statements/b.json",
      "result": "refused",
      "format": "regn-statement-v0",
      "kind": null,
      "refusal": "bad-public-key",
      "line": 5,
      "column": 14,
      "sentence": "A public key is not 64 lower-case hexadecimal digits."
    }
  ],
  "counts": {
    "follows_the_form": 1,
    "refused": 1,
    "unknown_format": 0,
    "not_read": 0
  }
}
"#;
    assert_eq!(report(&root).1, expected);
}

// holds: UX-5
#[test]
fn a_refused_file_and_one_of_an_unknown_format_are_each_no_pass() {
    let unknown = "It is written in a format that this regn does not know, \"regn-statement-v999\". Only its strict form and its envelope were checked.";
    let one_refused = record(
        "one-refused",
        &[
            ("a.json", &good()),
            ("b.json", &refused()),
            ("c.json", &good()),
        ],
    );
    let expected = format!(
        "Checked: the form of 3 statement files in this folder.\n  2 follow the form.\n  \".regn/statements/b.json\"\n    {BAD_KEY}\n{NOT_CHECKED}"
    );
    assert_eq!(check(&one_refused), (1, expected));
    assert_eq!(report(&one_refused).0.counts, [2, 1, 0, 0]);

    let one_unknown = record("one-unknown", &[("a.json", &good()), ("b.json", &later())]);
    let expected = format!(
        "Checked: the form of 2 statement files in this folder.\n  1 follows the form.\n  \".regn/statements/b.json\"\n    {unknown}\n{NOT_CHECKED}"
    );
    assert_eq!(check(&one_unknown), (1, expected));
    let (report_of_it, _) = report(&one_unknown);
    assert_eq!(report_of_it.counts, [1, 0, 1, 0]);
    assert_eq!(
        report_of_it.files[1].format.as_deref(),
        Some("regn-statement-v999")
    );
    assert_eq!(report_of_it.files[1].sentence.as_deref(), Some(unknown));

    // Each alone.
    for (name, text, said, counts) in [
        ("only-refused", refused(), BAD_KEY, [0, 1, 0, 0]),
        ("only-unknown", later(), unknown, [0, 0, 1, 0]),
    ] {
        let root = record(name, &[("a.json", &text)]);
        let expected = format!(
            "Checked: the form of 1 statement file in this folder.\n  0 follow the form.\n  \".regn/statements/a.json\"\n    {said}\n{NOT_CHECKED}"
        );
        assert_eq!(check(&root), (1, expected));
        assert_eq!(report(&root).0.counts, counts);
    }

    let one = record("one-good", &[("a.json", &good())]);
    let expected = format!(
        "Checked: the form of 1 statement file in this folder.\n  1 follows the form.\n{NOT_CHECKED}"
    );
    assert_eq!(check(&one), (0, expected));

    // A file that is `bad-format` has no format to give.
    let bad = record("bad-format", &[("a.json", "{\"kind\": \"withdrawal\"}\n")]);
    let file = &report(&bad).0.files[0];
    assert_eq!(file.refusal.as_deref(), Some("bad-format"));
    assert_eq!(file.format, None);
}

// holds: UX-5
#[test]
fn nothing_to_check_is_no_pass() {
    let none = root("no-regn");
    let empty = root("empty-regn");
    fs::create_dir(empty.join(".regn")).unwrap();
    let statements = record("empty-statements", &[]);
    for root in [&none, &empty, &statements] {
        assert_eq!(check(root), (1, NOTHING.to_owned()));
        let (report, raw) = report(root);
        assert_eq!(report.result, "nothing-checked");
        assert_eq!(report.counts, [0, 0, 0, 0]);
        assert!(raw.contains("\"files\": [],"), "{raw}");
    }
}

/// Makes a link at `at` that leads to a folder. Says whether the system made it.
fn link(target: &Path, at: &Path) -> bool {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, at);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(target, at);
    made.is_ok()
}

// holds: UX-5
#[test]
fn a_refused_entry_and_no_statement_file_is_not_nothing() {
    let notes = record("notes-beside", &[]);
    fs::write(notes.join(".regn/notes"), "x").unwrap();
    let expected = format!(
        "{NO_STATEMENT_FILE}1 entry that is no statement file is refused:\n  \".regn/notes\"\n    {STRAY}\n{NONE_CHECKED}"
    );
    assert_eq!(check(&notes), (1, expected));
    let (report_of_it, _) = report(&notes);
    assert_eq!(report_of_it.result, "not-in-order");
    assert_eq!(report_of_it.counts, [0, 1, 0, 0]);
    assert_eq!(report_of_it.files[0].path, ".regn/notes");
    assert_eq!(report_of_it.files[0].place, None);

    // Two of them, beside a statement file: they stand after the files and are counted by
    // themselves.
    fs::create_dir(notes.join(".regn/statements/folder")).unwrap();
    fs::write(notes.join(".regn/statements/a.json"), good()).unwrap();
    let expected = format!(
        "Checked: the form of 1 statement file in this folder.\n  1 follows the form.\n2 entries that are no statement files are refused:\n  \".regn/notes\"\n    {STRAY}\n  \".regn/statements/folder\"\n    {STRAY}\n{NOT_CHECKED}"
    );
    assert_eq!(check(&notes), (1, expected));

    let linked = root("regn-is-a-link");
    let target = record("behind-the-link", &[("a.json", &good())]);
    if !link(&target.join(".regn"), &linked.join(".regn")) {
        did_not_run("this run may make no link");
        return;
    }
    let expected = format!(
        "{NO_STATEMENT_FILE}1 entry that is no statement file is refused:\n  \".regn\"\n    {NO_PLAIN}\n{NONE_CHECKED}"
    );
    assert_eq!(check(&linked), (1, expected));
    assert_eq!(report(&linked).0.result, "not-in-order");
}

// holds: UX-5
#[test]
fn a_file_with_a_name_that_is_not_permitted_is_among_the_files() {
    let root = record("bad-name", &[("Upper.json", &good())]);
    let expected = format!(
        "Checked: the form of 1 statement file in this folder.\n  0 follow the form.\n  \".regn/statements/Upper.json\"\n    {BAD_NAME}\n{NOT_CHECKED}"
    );
    assert_eq!(check(&root), (1, expected));
}

// holds: UX-5
#[test]
fn a_path_is_never_cut() {
    let name = format!("{}.json", "a".repeat(64));
    let root = record("long-name", &[(&name, &refused())]);
    let path = format!(".regn/statements/{name}");
    assert!(path.len() > 80);
    let (_, out) = check(&root);
    assert!(out.contains(&format!("\n  \"{path}\"\n")), "{out}");
    assert_eq!(report(&root).0.files[0].path, path);
}

// holds: UX-5
#[test]
fn a_refusal_with_a_place_gives_it_to_people() {
    let root = record("place", &[("a.json", &refused()), ("Upper.json", &good())]);
    let (report_of_it, _) = report(&root);
    // In the order of their paths, compared as bytes: the capital letter stands first. A file
    // that is refused for its name has no place.
    assert_eq!(report_of_it.files[0].place, None);
    assert_eq!(report_of_it.files[1].place, Some((5, 14)));
    let expected = format!(
        "Checked: the form of 2 statement files in this folder.\n  0 follow the form.\n  \".regn/statements/Upper.json\"\n    {BAD_NAME}\n  \".regn/statements/a.json\"\n    {BAD_KEY}\n{NOT_CHECKED}"
    );
    assert_eq!(check(&root), (1, expected));
}

// holds: SEC-4
#[test]
fn the_name_of_a_format_is_shown_whole() {
    let format = format!("regn-statement-v{}", "9".repeat(100));
    let text = withdrawal_of(&format, &key("a1"));
    let root = record("long-format", &[("a.json", &text)]);
    // Both calls hold their output to ASCII.
    let (_, out) = check(&root);
    let said = format!("does not know, \"{format}\". Only");
    assert!(out.contains(&said), "{out}");
    let (report_of_it, _) = report(&root);
    let file = &report_of_it.files[0];
    assert_eq!(file.format.as_deref(), Some(format.as_str()));
    let sentence = file.sentence.as_deref().unwrap();
    assert!(sentence.contains(&said), "{sentence}");
}

// holds: SEC-4, UX-5
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_read_is_not_counted() {
    use std::os::unix::fs::PermissionsExt;
    let root = record(
        "unreadable",
        &[
            ("a.json", &good()),
            ("b.json", &good()),
            ("c.json", &good()),
        ],
    );
    let closed = root.join(".regn/statements/b.json");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&closed).is_ok() {
        did_not_run("the rights of this run read everything");
        return;
    }
    let unread = format!(
        "{NOT_ALL_READ}  \".regn/statements/b.json\"\n    regn could not read it.\n{NOT_CHECKED}"
    );
    let expected = format!(
        "Checked: the form of 2 statement files in this folder.\n  2 follow the form.\n{unread}"
    );
    assert_eq!(check(&root), (1, expected));
    let (report_of_it, _) = report(&root);
    assert_eq!(report_of_it.result, "not-read");
    assert_eq!(report_of_it.counts, [2, 0, 0, 1]);
    assert_eq!(report_of_it.files[1].result, "not-read");
    assert_eq!(report_of_it.files[1].refusal, None);
    assert_eq!(
        report_of_it.files[1].sentence.as_deref(),
        Some("regn could not read it.")
    );

    fs::write(root.join(".regn/statements/d.json"), refused()).unwrap();
    let expected = format!(
        "Checked: the form of 3 statement files in this folder.\n  2 follow the form.\n  \".regn/statements/d.json\"\n    {BAD_KEY}\n{unread}"
    );
    assert_eq!(check(&root), (1, expected));
    assert_eq!(report(&root).0.result, "not-in-order");
    open_again(&root);
}

// holds: UX-5, EV-4
#[cfg(unix)]
#[test]
fn where_regn_cannot_tell_it_says_neither_none_nor_a_number() {
    use std::os::unix::fs::PermissionsExt;
    let closed = |name: &str, folder: &str, mode: u32| {
        let root = record(name, &[("a.json", &good()), ("b.json", &good())]);
        fs::set_permissions(root.join(folder), fs::Permissions::from_mode(mode)).unwrap();
        root
    };
    let not_listed = closed("not-to-list", ".regn/statements", 0o300);
    if fs::read_dir(not_listed.join(".regn/statements")).is_ok() {
        did_not_run("the rights of this run read everything");
        open_again(&not_listed);
        return;
    }
    let not_entered = closed("not-to-enter", ".regn/statements", 0o600);
    let regn_not_listed = closed("regn-not-to-list", ".regn", 0o300);
    let whole = closed("root-not-to-list", "", 0o300);
    // A refused entry beside it stands after what could not be read.
    let beside = record("not-to-list-beside-notes", &[("a.json", &good())]);
    fs::write(beside.join(".regn/notes"), "x").unwrap();
    fs::set_permissions(
        beside.join(".regn/statements"),
        fs::Permissions::from_mode(0o300),
    )
    .unwrap();

    let one = |path: &str| format!("  \"{path}\"\n    regn could not read it.\n");
    let cases = [
        (&not_listed, one(".regn/statements")),
        (
            &not_entered,
            one(".regn/statements/a.json") + &one(".regn/statements/b.json"),
        ),
        (&regn_not_listed, one(".regn")),
        (&whole, one(".")),
        (
            &beside,
            one(".regn/statements")
                + &format!(
                    "1 entry that is no statement file is refused:\n  \".regn/notes\"\n    {STRAY}\n"
                ),
        ),
    ];
    for (root, listed) in cases {
        let expected = format!("{NOT_ALL_READ}{listed}{NONE_CHECKED}");
        let (code, out) = check(root);
        let (report_of_it, raw) = report(root);
        open_again(root);
        assert_eq!((code, out.as_str()), (1, expected.as_str()));
        for output in [&out, &raw] {
            assert!(!output.contains("There is no statement file"), "{output}");
            assert!(!output.contains("Checked:"), "{output}");
            assert!(!output.contains("who signed them"), "{output}");
        }
        let expected = if report_of_it.counts[1] > 0 {
            "not-in-order"
        } else {
            "not-read"
        };
        assert_eq!(report_of_it.result, expected);
    }
}

// holds: UX-5, SEC-4
#[cfg(not(unix))]
#[test]
fn rights() {
    did_not_run("the rights of a file and of a folder are tried on Unix only");
}

// holds: EV-4
#[test]
fn a_check_without_files_only_says_that_it_cannot() {
    let root = record("whole", &[("a.json", &good())]);
    let expected = format!(
        "regn {} cannot check who signed and who sealed. Nothing was checked. This checks the form of the files:\n  regn check --files-only\n",
        env!("CARGO_PKG_VERSION")
    );
    for args in [&["check"][..], &["check", "--format", "json"]] {
        let output = regn(&root, args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "", "{args:?}");
        assert_eq!(String::from_utf8(output.stderr).unwrap(), expected);
    }
}

// holds: UX-5
#[test]
fn each_way_of_not_being_understood_ends_with_two() {
    let root = record("not-understood", &[("a.json", &good())]);
    let cases: [(&[&str], &str); 14] = [
        (&["--help"], "regn check has no option --help"),
        (&["--version"], "regn check has no option --version"),
        (&["--speaker", "x"], "regn check has no option --speaker"),
        (&["extra"], "unknown argument: \"extra\""),
        (&["json"], "unknown argument: \"json\""),
        (&["--files-only", "--frob"], "unknown argument: \"--frob\""),
        (
            &["--files-only", "\u{200b}"],
            "unknown argument: \"\\u{200b}\"",
        ),
        (&["--format"], "the option --format has no value"),
        (
            &["--files-only", "--format"],
            "the option --format has no value",
        ),
        (
            &["--format", "--files-only"],
            "the option --format has no value",
        ),
        (
            &["--files-only", "--files-only"],
            "the option --files-only is given twice",
        ),
        (
            &["--files-only", "--format", "json", "--format", "json"],
            "the option --format is given twice",
        ),
        (
            &["--files-only", "--format", "xml"],
            "--format takes the one value json, not \"xml\"",
        ),
        (
            &["--format", "JSON"],
            "--format takes the one value json, not \"JSON\"",
        ),
    ];
    for (rest, sentence) in cases {
        let args: Vec<&str> = ["check"].iter().chain(rest).copied().collect();
        let output = regn(&root, &args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "", "{args:?}");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            format!("regn: {sentence}\nTry: regn --help\n"),
            "{args:?}"
        );
    }
    // The two options stand in any order.
    let one = regn(&root, &["check", "--format", "json", "--files-only"]);
    assert_eq!(one.status.code(), Some(0));
    assert_eq!(String::from_utf8(one.stdout).unwrap(), report(&root).1);
}

/// Names that a terminal would obey, or that are not ASCII.
const ODD: [&str; 6] = [
    "a\u{1b}[31m",
    "b\u{7f}",
    "c\u{9b}",
    "d\u{202e}",
    "e\u{2028}",
    "bl\u{e5}b\u{e6}r",
];

// holds: SEC-4
#[test]
fn both_outputs_are_ascii_whatever_the_names_are() {
    let root = record("odd-names", &[]);
    let mut paths = Vec::new();
    for name in ODD {
        for folder in [".regn/statements", ".regn"] {
            // A system may not allow such a name.
            if fs::write(root.join(folder).join(name), "x").is_ok() {
                paths.push(format!("{folder}/{name}"));
            } else {
                did_not_run("a system that does not allow every odd name");
            }
        }
    }
    assert!(!paths.is_empty());
    let (code, out) = check(&root);
    assert_eq!(code, 1);
    let (report_of_it, _) = report(&root);
    let mut given: Vec<&str> = report_of_it
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    given.sort_unstable();
    paths.sort();
    assert_eq!(given, paths);
    if paths.iter().any(|path| path.contains('\u{1b}')) {
        assert!(out.contains("/a\\u{1b}[31m\""), "{out}");
    }
}

// holds: SEC-4
#[cfg(target_os = "linux")]
#[test]
fn a_name_that_is_no_text_is_given_with_a_mark() {
    use std::os::unix::ffi::OsStrExt;
    let root = record("no-text", &[]);
    let name = OsStr::from_bytes(b"a\xffb");
    fs::write(root.join(".regn/statements").join(name), "x").unwrap();
    let (code, out) = check(&root);
    assert_eq!(code, 1);
    assert!(out.contains("\".regn/statements/a\\u{fffd}b\""), "{out}");
    assert_eq!(report(&root).0.files[0].path, ".regn/statements/a\u{fffd}b");
}

// holds: SEC-4
#[cfg(not(target_os = "linux"))]
#[test]
fn a_name_that_is_no_text() {
    did_not_run("a name that is no text is tried on Linux only");
}

/// The rows of one folder of the prepared set, each for a file that is stored as it is: the
/// path of the file and what its row expects.
fn rows(format: &str) -> Vec<(PathBuf, Vec<String>)> {
    let set = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../regn-record/set")
        .join(format);
    fs::read_to_string(set.join("expected.txt"))
        .unwrap()
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let mut words = line.split_whitespace().map(str::to_owned);
            let path = words.next().unwrap();
            (!path.ends_with(".written")).then(|| (set.join(&path), words.collect()))
        })
        .collect()
}

// holds: CAP-4, INT-6
#[test]
fn the_report_says_of_each_prepared_file_what_its_row_says() {
    let mut cases = 0;
    for format in ["regn-statement-v0", "regn-statement-v999"] {
        for (path, expected) in rows(format) {
            let bytes = fs::read(&path).unwrap();
            let name = path.file_name().unwrap().to_str().unwrap();
            let root = record("set", &[]);
            fs::write(root.join(".regn/statements").join(name), &bytes).unwrap();
            let (report_of_it, raw) = report(&root);
            let file = &report_of_it.files[0];
            let expected: Vec<&str> = expected.iter().map(String::as_str).collect();
            match expected[..] {
                ["envelope", _] => assert_eq!(file.result, "unknown-format", "{name}: {raw}"),
                [kind] => assert_eq!(file.kind.as_deref(), Some(kind), "{name}: {raw}"),
                [id, "no-place"] => {
                    assert_eq!(file.refusal.as_deref(), Some(id), "{name}: {raw}");
                    assert_eq!(file.place, None, "{name}: {raw}");
                }
                [id, line, column] => {
                    assert_eq!(file.refusal.as_deref(), Some(id), "{name}: {raw}");
                    let place = (line.parse().unwrap(), column.parse().unwrap());
                    assert_eq!(file.place, Some(place), "{name}: {raw}");
                }
                _ => panic!("{name}: {expected:?}"),
            }
            // The text for people names the same id.
            let (_, out) = check(&root);
            if let Some(id) = &file.refusal {
                let place = file.place.map_or_else(String::new, |(line, column)| {
                    format!(", line {line}, column {column}")
                });
                assert!(
                    out.contains(&format!("\n    {id}{place}: ")),
                    "{name}: {out}"
                );
            }
            cases += 1;
        }
    }
    assert!(cases > 100, "{cases}");
}

// holds: EV-4, INT-6
#[test]
fn no_output_holds_a_text_of_a_statement() {
    let (a1, record_id) = (key("a1"), key("d4"));
    let text = format!(
        "{{\"format\": \"regn-statement-v0\", \"kind\": \"contribution\", \"record\": \"{record_id}/project-0000000000000001\", \"speaker\": \"{a1}\", \"subject\": {{\"is\": \"speaker\"}}, \"work\": \"gardening\", \"about\": \"PRIVATE-WORDS\"}}\n"
    );
    let bad = text.replace("gardening", "PRIVATE-WORK");
    let root = record("texts", &[("a.json", &text), ("b.json", &bad)]);
    for output in [check(&root).1, report(&root).1] {
        for held in ["PRIVATE", "gardening", &a1, &record_id] {
            assert!(!output.contains(held), "{held}: {output}");
        }
    }
}

// holds: SEC-1
#[cfg(unix)]
#[test]
fn no_form_of_the_check_starts_prikk() {
    use std::os::unix::fs::PermissionsExt;
    let root = record("no-process", &[("a.json", &good())]);
    let search = root.join("search");
    fs::create_dir(&search).unwrap();
    let stand_in = search.join("prikk");
    fs::write(&stand_in, "#!/bin/sh\n: > \"$0.mark\"\n").unwrap();
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o700)).unwrap();
    let mark = search.join("prikk.mark");
    // The stand-in leaves its mark where it is started. A file that was just written can be
    // busy for a moment, while another test starts a program.
    let started = (0..50).any(|_| {
        let run = Command::new("prikk").env("PATH", &search).status();
        if run.is_err() {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        run.is_ok_and(|status| status.success())
    });
    assert!(started && mark.exists(), "the stand-in does not work");
    fs::remove_file(&mark).unwrap();

    let forms: [(&[&str], i32); 3] = [
        (&["check", "--files-only"], 0),
        (&["check", "--files-only", "--format", "json"], 0),
        (&["check"], 1),
    ];
    for (args, code) in forms {
        let output = Command::new(env!("CARGO_BIN_EXE_regn"))
            .args(args)
            .current_dir(&root)
            .env("PATH", &search)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        no_word_of_judgement(&[&output.stdout, &output.stderr]);
        assert_eq!(output.status.code(), Some(code), "{args:?}");
    }
    assert!(!mark.exists(), "prikk was started");
}

// holds: SEC-1
#[cfg(not(unix))]
#[test]
fn a_stand_in() {
    did_not_run("no start of prikk is tried on Unix only");
}

// holds: UX-5
#[cfg(target_os = "linux")]
#[test]
fn a_check_whose_output_cannot_be_written_is_no_pass() {
    let root = record("full", &[("a.json", &good())]);
    for args in [
        &["check", "--files-only"][..],
        &["check", "--files-only", "--format", "json"],
    ] {
        let full = fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_regn"))
            .args(args)
            .current_dir(&root)
            .stdin(Stdio::null())
            .stdout(full)
            .output()
            .unwrap();
        no_word_of_judgement(&[&output.stderr]);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            "regn: could not write its output.\n"
        );
    }
}

// holds: UX-5
#[cfg(not(target_os = "linux"))]
#[test]
fn a_check_whose_output_cannot_be_written() {
    did_not_run("an output that cannot be written is tried on Linux only");
}
