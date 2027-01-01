//! Tests of the built program: what `regn write` does not understand and what it refuses, and
//! that it then writes nothing (RFC 002, sections 6.2, 7.1 and 7.11).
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

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use regn_record::read_file;

/// Says that a test did not run. A direct write: the harness keeps what `eprintln!` writes
/// in a test that passes.
fn did_not_run(what: &str) {
    let line = format!("did not run: {what}\n");
    std::io::stderr().write_all(line.as_bytes()).unwrap();
}

/// A new, empty folder for one test.
fn root(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("refusals")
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
        if entry.file_type().unwrap().is_dir() {
            open_again(&entry.path());
        }
    }
}

/// A folder that holds a record: `.regn/statements/`, with one file.
fn record(name: &str) -> PathBuf {
    let root = root(name);
    fs::create_dir_all(root.join(".regn/statements")).unwrap();
    fs::write(root.join(".regn/statements/held.json"), "held").unwrap();
    root
}

/// All that is under a folder, without following a link: each path, and the bytes of a file.
fn holds(folder: &Path) -> BTreeMap<String, String> {
    fn below(folder: &Path, prefix: &str, held: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let entry = entry.unwrap();
            let path = format!("{prefix}{}", entry.file_name().to_string_lossy());
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                held.insert(path.clone(), "a folder".to_owned());
                below(&entry.path(), &format!("{path}/"), held);
            } else if kind.is_file() {
                let bytes = fs::read(entry.path()).unwrap();
                held.insert(path, String::from_utf8_lossy(&bytes).into_owned());
            } else {
                held.insert(path, "a link".to_owned());
            }
        }
    }
    let mut held = BTreeMap::new();
    below(folder, "", &mut held);
    held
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

/// Runs the built program in `root`. It must write nothing on standard output and leave the
/// folder as it was. Returns the exit code and what stands on standard error.
fn refused(root: &Path, args: &[OsString]) -> (i32, String) {
    let before = holds(root);
    let output = Command::new(env!("CARGO_BIN_EXE_regn"))
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .expect("the built program starts");
    no_word_of_judgement(&[&output.stdout, &output.stderr]);
    assert_eq!(holds(root), before, "{args:?}");
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "", "{args:?}");
    (
        output.status.code().unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

fn key(pair: &str) -> String {
    pair.repeat(32)
}

fn id(name: &str) -> String {
    format!("{}/{name}", key("d4"))
}

/// The arguments `write`, the kind, and each option with its value.
fn command(kind: &str, options: &[(&str, String)]) -> Vec<OsString> {
    let mut args = vec![OsString::from("write"), OsString::from(kind)];
    for (option, value) in options {
        args.push(option.into());
        args.push(value.into());
    }
    args
}

/// The required options of a form, with values that are not refused.
fn required(kind: &str) -> Vec<(&'static str, String)> {
    let record = ("--record", id("project-0000000000000001"));
    let speaker = ("--speaker", key("a1"));
    match kind {
        "project" => vec![
            speaker,
            ("--name", "Example".to_owned()),
            ("--maintainer", key("b2")),
        ],
        "contribution" => vec![
            record,
            speaker,
            ("--work", "code".to_owned()),
            ("--subject", "speaker".to_owned()),
        ],
        _ => vec![
            record,
            speaker,
            ("--of", id("contribution-0000000000000003")),
        ],
    }
}

/// The options of a form with `changes`: each value replaces those of its option, and stands
/// after the others. `None` takes the option out.
fn changed(kind: &str, changes: &[(&'static str, Option<String>)]) -> Vec<(&'static str, String)> {
    let mut options = required(kind);
    for (option, _) in changes {
        options.retain(|(held, _)| held != option);
    }
    let more = changes
        .iter()
        .filter_map(|(option, value)| Some((*option, value.clone()?)));
    options.extend(more);
    options
}

// holds: UX-5
#[test]
fn each_way_of_not_being_understood_writes_nothing() {
    let strings = |args: &[&str]| args.iter().map(OsString::from).collect::<Vec<_>>();
    let mut cases: Vec<(Vec<OsString>, String)> = [
        (
            &["write"][..],
            "regn: regn write needs a kind of statement: project, contribution or withdrawal",
        ),
        (
            &["write", "projekt"],
            "regn: regn write needs a kind of statement: project, contribution or withdrawal, not \"projekt\"",
        ),
        (
            &["write", "--help"],
            "regn: regn write needs a kind of statement: project, contribution or withdrawal, not \"--help\"",
        ),
        (
            &["write", "\u{1b}[31m"],
            "regn: regn write needs a kind of statement: project, contribution or withdrawal, not \"\\u{1b}[31m\"",
        ),
        (
            &["write", "project", "--help"],
            "regn: regn write project has no option --help",
        ),
        (
            &["write", "withdrawal", "--name", "x"],
            "regn: regn write withdrawal has no option --name",
        ),
        (
            &["write", "contribution", "--maintainer", "x"],
            "regn: regn write contribution has no option --maintainer",
        ),
        (
            &["write", "project", "--files-only"],
            "regn: regn write project has no option --files-only",
        ),
        (
            &["write", "withdrawal", "--frob", "x"],
            "regn: unknown argument: \"--frob\"",
        ),
        (
            &["write", "withdrawal", "extra"],
            "regn: unknown argument: \"extra\"",
        ),
        (
            &["write", "withdrawal", "\u{1b}[31m"],
            "regn: unknown argument: \"\\u{1b}[31m\"",
        ),
        (
            &["write", "contribution", "--about"],
            "regn: the option --about has no value",
        ),
        (
            &["write", "contribution", "--about", "--link"],
            "regn: the option --about has no value",
        ),
        (
            &["write", "contribution", "--about", "--format"],
            "regn: the option --about has no value",
        ),
        (
            &["write", "contribution", "--about", "--version"],
            "regn: the option --about has no value",
        ),
        (
            &["write", "contribution", "--work", "a", "--work", "b"],
            "regn: the option --work is given twice",
        ),
        (
            &["write", "project", "--name", "a", "--name", "a"],
            "regn: the option --name is given twice",
        ),
    ]
    .into_iter()
    .map(|(args, sentence)| (strings(args), sentence.to_owned()))
    .collect();
    for kind in ["project", "contribution", "withdrawal"] {
        for (option, _) in required(kind) {
            let args = command(kind, &changed(kind, &[(option, None)]));
            let sentence = format!("regn: regn write {kind} needs the option {option}");
            cases.push((args, sentence));
        }
    }
    for (folder, root) in [("empty", root("usage-empty")), ("record", record("usage"))] {
        for (args, sentence) in &cases {
            let expected = format!("{sentence}\nTry: regn --help\n");
            assert_eq!(refused(&root, args), (2, expected), "{folder}: {args:?}");
        }
    }
}

/// One value that is refused.
struct Case {
    /// The kind of statement.
    kind: &'static str,
    /// What is changed in the options of the form.
    changes: Vec<(&'static str, Option<String>)>,
    /// The refusal id and the sentence.
    said: (&'static str, String),
}

fn case(
    kind: &'static str,
    changes: &[(&'static str, &str)],
    id: &'static str,
    said: &str,
) -> Case {
    let changes = changes
        .iter()
        .map(|&(option, value)| (option, Some(value.to_owned())))
        .collect();
    Case {
        kind,
        changes,
        said: (id, said.to_owned()),
    }
}

/// A case of an option that is given `count` times with one value.
fn many(
    kind: &'static str,
    option: &'static str,
    values: Vec<String>,
    id: &'static str,
    said: &str,
) -> Case {
    let changes = values
        .into_iter()
        .map(|value| (option, Some(value)))
        .collect();
    Case {
        kind,
        changes,
        said: (id, said.to_owned()),
    }
}

fn keys(count: usize) -> Vec<String> {
    (0..count).map(|number| format!("{number:064x}")).collect()
}

/// One case at least for each option that can be refused, and for each way.
fn refused_values() -> Vec<Case> {
    let links = |count: usize| vec!["https://example.org".to_owned(); count];
    let patches = |count: usize| vec![key("c3"); count];
    let own = format!("key:{}", key("a1"));
    let no_key = "64 lower-case hexadecimal digits.";
    let record_id = "--record is not a record id: 64 lower-case hexadecimal digits, a \"/\" and the name of a statement file without \".json\".";
    let replaces_id = "--replaces is not a statement id: 64 lower-case hexadecimal digits, a \"/\" and the name of a statement file without \".json\".";
    let of_id = "--of is not a statement id: 64 lower-case hexadecimal digits, a \"/\" and the name of a statement file without \".json\".";
    let neither = "--record and --replaces go together: give both to replace a project statement, or neither to begin a record.";
    let link_form = "--link is not a link: \"https://\" and more, at most 512 bytes, in printable ASCII without a space.";
    let other = id("contribution-0000000000000003");
    vec![
        case(
            "project",
            &[("--speaker", "A1")],
            "bad-public-key",
            &format!("--speaker is not a public key: {no_key}"),
        ),
        case(
            "withdrawal",
            &[("--speaker", "")],
            "bad-public-key",
            &format!("--speaker is not a public key: {no_key}"),
        ),
        case(
            "project",
            &[("--maintainer", "x")],
            "bad-public-key",
            &format!("--maintainer is not a public key: {no_key}"),
        ),
        many(
            "project",
            "--maintainer",
            vec![key("c3"), key("b2"), key("b2")],
            "bad-maintainers",
            "--maintainer number 3 gives the key that --maintainer number 2 gives.",
        ),
        many(
            "project",
            "--maintainer",
            vec![key("b2"), key("c3"), "x".to_owned()],
            "bad-public-key",
            &format!("--maintainer number 3 is not a public key: {no_key}"),
        ),
        many(
            "project",
            "--maintainer",
            vec![key("b2"), "a\nb".to_owned()],
            "hidden-character",
            "--maintainer number 2 holds the character U+000A, which no statement may hold.",
        ),
        many(
            "project",
            "--link",
            vec!["https://example.org".to_owned(), "a".repeat(1_025)],
            "too-long",
            "--link number 2 is longer than 1,024 bytes.",
        ),
        many(
            "project",
            "--link",
            vec!["https://example.org".to_owned(), "x".to_owned()],
            "bad-link",
            &link_form.replacen("--link", "--link number 2", 1),
        ),
        // The place is among the options of one name, whatever stands between them.
        case(
            "contribution",
            &[
                ("--patch", &key("c3")),
                ("--link", "https://example.org"),
                ("--patch", "x"),
            ],
            "bad-patch-id",
            "--patch number 2 is not a patch id: 64 lower-case hexadecimal digits.",
        ),
        case(
            "contribution",
            &[
                ("--link", "https://example.org"),
                ("--patch", &key("c3")),
                ("--link", "x"),
            ],
            "bad-link",
            &link_form.replacen("--link", "--link number 2", 1),
        ),
        case(
            "contribution",
            &[("--subject", &format!("key:{}", "a".repeat(1_025)))],
            "too-long",
            "The key that --subject gives is longer than 1,024 bytes.",
        ),
        case(
            "contribution",
            &[("--subject", "key:a\nb")],
            "hidden-character",
            "The key that --subject gives holds the character U+000A, which no statement may hold.",
        ),
        many(
            "project",
            "--maintainer",
            keys(9),
            "bad-maintainers",
            "--maintainer is given more than 8 times.",
        ),
        many(
            "project",
            "--maintainer",
            keys(65),
            "too-many",
            "--maintainer is given more than 64 times.",
        ),
        case(
            "project",
            &[("--name", "")],
            "bad-text",
            "--name must hold 1 to 128 bytes.",
        ),
        case(
            "project",
            &[("--name", &"n".repeat(129))],
            "bad-text",
            "--name must hold 1 to 128 bytes.",
        ),
        case(
            "project",
            &[("--name", "a\nb")],
            "hidden-character",
            "--name holds the character U+000A, which no statement may hold.",
        ),
        case(
            "project",
            &[("--about", &"a".repeat(513))],
            "bad-text",
            "--about must hold 1 to 512 bytes.",
        ),
        case(
            "contribution",
            &[("--about", &"a".repeat(2_000))],
            "too-long",
            "--about is longer than 1,024 bytes.",
        ),
        case(
            "contribution",
            &[("--about", "a\u{202E}b")],
            "hidden-character",
            "--about holds the character U+202E, which no statement may hold.",
        ),
        case(
            "project",
            &[("--link", "http://example.org")],
            "bad-link",
            link_form,
        ),
        case(
            "contribution",
            &[("--link", "https://a b")],
            "bad-link",
            link_form,
        ),
        many(
            "project",
            "--link",
            links(5),
            "bad-links",
            "--link is given more than 4 times.",
        ),
        many(
            "project",
            "--link",
            links(65),
            "too-many",
            "--link is given more than 64 times.",
        ),
        case(
            "project",
            &[("--record", "x"), ("--replaces", &other)],
            "bad-statement-id",
            record_id,
        ),
        case(
            "contribution",
            &[("--record", "x")],
            "bad-statement-id",
            record_id,
        ),
        case(
            "contribution",
            &[("--replaces", "x")],
            "bad-statement-id",
            replaces_id,
        ),
        case(
            "project",
            &[
                ("--record", &id("project-0000000000000001")),
                ("--replaces", "x"),
            ],
            "bad-statement-id",
            replaces_id,
        ),
        case("withdrawal", &[("--of", "x")], "bad-statement-id", of_id),
        case(
            "project",
            &[("--record", &id("project-0000000000000001"))],
            "neither-root-nor-successor",
            neither,
        ),
        case(
            "project",
            &[("--replaces", &other)],
            "neither-root-nor-successor",
            neither,
        ),
        case(
            "contribution",
            &[("--work", "Code")],
            "bad-work",
            "--work is not a kind of work: 1 to 32 lower-case letters, digits and \"-\".",
        ),
        case(
            "contribution",
            &[("--period", "2027-13")],
            "bad-period",
            "--period is not a period: YYYY, YYYY-MM or YYYY-MM/YYYY-MM, the last month not before the first.",
        ),
        case(
            "contribution",
            &[("--subject", "friend")],
            "bad-subject",
            "--subject is none of \"speaker\", \"unnamed\" and \"key:\" with a public key.",
        ),
        case(
            "contribution",
            &[("--subject", "key:x")],
            "bad-public-key",
            &format!("The key that --subject gives is not a public key: {no_key}"),
        ),
        case(
            "contribution",
            &[("--subject", &own)],
            "bad-subject",
            "--subject gives the key of --speaker. Write --subject speaker for your own work.",
        ),
        case(
            "contribution",
            &[("--patch", "x")],
            "bad-patch-id",
            "--patch is not a patch id: 64 lower-case hexadecimal digits.",
        ),
        many(
            "contribution",
            "--patch",
            patches(17),
            "bad-evidence",
            "--patch and --link are given more than 16 times together.",
        ),
        many(
            "contribution",
            "--patch",
            patches(65),
            "too-many",
            "--patch and --link are given more than 64 times.",
        ),
    ]
}

// holds: SEC-4, UX-5
#[test]
fn each_refused_value_is_named_and_writes_nothing() {
    let empty = root("values-empty");
    let held = record("values");
    for case in refused_values() {
        let args = command(case.kind, &changed(case.kind, &case.changes));
        let (id, sentence) = &case.said;
        let expected = format!("regn: {id}: {sentence}\nNothing was written.\n");
        // In a folder with no record, a root would make the folders.
        for root in [&empty, &held] {
            assert_eq!(refused(root, &args), (1, expected.clone()), "{args:?}");
        }
    }
}

// holds: SEC-4, UX-5
#[test]
fn a_statement_that_would_be_too_large_writes_nothing() {
    let link = format!("https://{}", "\"".repeat(504));
    let changes: Vec<_> = vec![("--link", Some(link)); 16];
    let args = command("contribution", &changed("contribution", &changes));
    let said =
        "regn: too-large: the statement would be longer than 16,384 bytes.\nNothing was written.\n";
    for root in [root("large-empty"), record("large")] {
        assert_eq!(refused(&root, &args), (1, said.to_owned()));
    }
}

/// The text of a file that holds what these options give, each value as a string of JSON.
fn file_of(kind: &str, options: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let string = |value: &[u8]| -> Vec<u8> {
        let mut string = vec![b'"'];
        for &byte in value {
            if byte == b'"' || byte == b'\\' {
                string.push(b'\\');
            }
            string.push(byte);
        }
        string.push(b'"');
        string
    };
    let all = |names: &[&str]| -> Vec<(String, Vec<u8>)> {
        options
            .iter()
            .filter(|(option, _)| names.contains(option))
            .map(|(option, value)| ((*option).to_owned(), value.clone()))
            .collect()
    };
    let joined =
        |members: Vec<Vec<u8>>| [b"[".to_vec(), members.join(&b", "[..]), b"]".to_vec()].concat();
    let pair = |key: &str, value: Vec<u8>| [format!("\"{key}\": ").into_bytes(), value].concat();
    let mut members = vec![
        pair("format", string(b"regn-statement-v0")),
        pair("kind", string(kind.as_bytes())),
    ];
    for name in [
        "speaker", "name", "about", "record", "replaces", "of", "work", "period",
    ] {
        if let Some((_, value)) = all(&[&format!("--{name}")]).first() {
            members.push(pair(name, string(value)));
        }
    }
    if let Some((_, value)) = all(&["--subject"]).first() {
        let object = match value.strip_prefix(b"key:") {
            Some(key) => [
                b"{\"is\": \"key\", \"public_key\": ".to_vec(),
                string(key),
                b"}".to_vec(),
            ]
            .concat(),
            None => [b"{\"is\": ".to_vec(), string(value), b"}".to_vec()].concat(),
        };
        members.push(pair("subject", object));
    }
    let maintainers: Vec<_> = all(&["--maintainer"])
        .iter()
        .map(|(_, value)| string(value))
        .collect();
    if !maintainers.is_empty() {
        members.push(pair("maintainers", joined(maintainers)));
    }
    if kind == "project" {
        let links: Vec<_> = all(&["--link"])
            .iter()
            .map(|(_, value)| string(value))
            .collect();
        if !links.is_empty() {
            members.push(pair("links", joined(links)));
        }
    } else {
        let pointers: Vec<_> = all(&["--patch", "--link"])
            .iter()
            .map(|(option, value)| {
                let start: &[u8] = if option == "--patch" {
                    b"{\"is\": \"patch\", \"patch_id\": "
                } else {
                    b"{\"is\": \"link\", \"to\": "
                };
                [start.to_vec(), string(value), b"}".to_vec()].concat()
            })
            .collect();
        if !pointers.is_empty() {
            members.push(pair("evidence", joined(pointers)));
        }
    }
    [b"{".to_vec(), members.join(&b", "[..]), b"}\n".to_vec()].concat()
}

/// Says that the command gives the id that the reader gives a file which holds the value.
fn one_id(root: &Path, kind: &str, changes: &[(&'static str, Option<String>)], expected: &str) {
    let options = changed(kind, changes);
    let args = command(kind, &options);
    let (code, err) = refused(root, &args);
    let said = err
        .strip_prefix("regn: ")
        .and_then(|rest| rest.split_once(": "));
    assert_eq!(
        (code, said.map(|(id, _)| id)),
        (1, Some(expected)),
        "{args:?}"
    );
    let bytes: Vec<(&str, Vec<u8>)> = options
        .iter()
        .map(|(option, value)| (*option, value.clone().into_bytes()))
        .collect();
    let text = file_of(kind, &bytes);
    let refusal = read_file("a.json", &text).unwrap_err();
    assert_eq!(
        refusal.id().as_str(),
        expected,
        "{}",
        String::from_utf8_lossy(&text)
    );
}

// holds: UX-5
#[test]
fn one_id_means_one_thing_whichever_command_says_it() {
    let root = record("one-id");
    for case in refused_values() {
        one_id(&root, case.kind, &case.changes, case.said.0);
    }
    // At the bound of a string, the first fault in the text decides: a character of the list
    // is named where it begins, also where it is the one that goes beyond the bound.
    for (value, id) in [
        (format!("{}\u{202E}", "a".repeat(1_023)), "hidden-character"),
        (format!("{}\u{202E}", "a".repeat(1_024)), "hidden-character"),
        (format!("{}\u{202E}", "a".repeat(1_025)), "too-long"),
        (format!("{}é", "a".repeat(1_023)), "too-long"),
        (format!("{}é", "a".repeat(1_022)), "bad-text"),
        ("\u{FEFF}a".to_owned(), "hidden-character"),
    ] {
        one_id(&root, "contribution", &[("--about", Some(value))], id);
    }
    // Of `key:` and a key, the file holds the key: it is what the bound is for.
    for (length, id) in [(1_024, "bad-public-key"), (1_025, "too-long")] {
        let value = format!("key:{}", "a".repeat(length));
        one_id(&root, "contribution", &[("--subject", Some(value))], id);
    }
}

// holds: SEC-4, UX-5
#[cfg(unix)]
#[test]
fn a_value_that_is_no_text_is_not_utf_8() {
    use std::os::unix::ffi::OsStringExt;
    let root = record("not-utf-8");
    for option in ["--about", "--speaker", "--subject", "--patch"] {
        let kind = "contribution";
        let mut args = command(kind, &changed(kind, &[(option, None)]));
        args.push(option.into());
        args.push(OsString::from_vec(b"a\xff".to_vec()));
        let said = format!("regn: not-utf-8: {option} is not UTF-8.\nNothing was written.\n");
        assert_eq!(refused(&root, &args), (1, said));
        let text = file_of(kind, &[(option, b"a\xff".to_vec())]);
        let refusal = read_file("a.json", &text).unwrap_err();
        assert_eq!(refusal.id().as_str(), "not-utf-8");
    }
    // Of an option that is given twice, the sentence says which value it is.
    let kind = "contribution";
    let mut args = command(kind, &changed(kind, &[("--patch", Some(key("c3")))]));
    args.push("--patch".into());
    args.push(OsString::from_vec(b"a\xff".to_vec()));
    let said = "regn: not-utf-8: --patch number 2 is not UTF-8.\nNothing was written.\n";
    assert_eq!(refused(&root, &args), (1, said.to_owned()));
}

// holds: SEC-4, UX-5
#[cfg(not(unix))]
#[test]
fn a_value_that_is_no_text() {
    did_not_run("a value that is not UTF-8 is tried on Unix only");
}

/// Makes a link at `at` that leads to a folder. Says whether the system made it.
fn link(target: &Path, at: &Path) -> bool {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, at);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(target, at);
    made.is_ok()
}

/// What a command of a folder must say, where the folder refuses it.
fn says(root: &Path, kind: &str, sentence: &str) {
    let args = command(kind, &required(kind));
    let expected = format!("{sentence}\nNothing was written.\n");
    assert_eq!(refused(root, &args), (1, expected), "{kind}");
}

const NO_RECORD: &str = "regn: there is no record here: this folder has no .regn/statements/. Run regn write at the root of the working copy. Only regn write project without --record begins a record.";

// holds: SEC-4, UX-5
#[test]
fn a_folder_that_holds_no_record_takes_a_root_only() {
    let empty = root("no-record");
    let part = root("no-statements");
    fs::create_dir(part.join(".regn")).unwrap();
    let other = root("other-case");
    fs::create_dir_all(other.join(".regn/Statements")).unwrap();
    for root in [&empty, &part, &other] {
        says(root, "contribution", NO_RECORD);
        says(root, "withdrawal", NO_RECORD);
        let successor = changed(
            "project",
            &[
                ("--record", Some(id("project-0000000000000001"))),
                ("--replaces", Some(id("project-0000000000000002"))),
            ],
        );
        let args = command("project", &successor);
        let expected = format!("{NO_RECORD}\nNothing was written.\n");
        assert_eq!(refused(root, &args), (1, expected));
    }
}

// holds: SEC-4, UX-5
#[test]
fn what_is_no_plain_folder_takes_nothing() {
    let file = root("regn-a-file");
    fs::write(file.join(".regn"), "x").unwrap();
    let statements = root("statements-a-file");
    fs::create_dir(statements.join(".regn")).unwrap();
    fs::write(statements.join(".regn/statements"), "x").unwrap();
    for kind in ["project", "contribution", "withdrawal"] {
        says(
            &file,
            kind,
            "regn: stray-file: .regn is not a plain folder.",
        );
        says(
            &statements,
            kind,
            "regn: stray-file: .regn/statements is not a plain folder.",
        );
    }

    // Behind each link lies a record: a followed link would take a file.
    let target = record("link-target");
    let before = holds(&target);
    let at_regn = root("link-at-regn");
    if !link(&target.join(".regn"), &at_regn.join(".regn")) {
        did_not_run("this run may make no link");
        return;
    }
    let at_statements = root("link-at-statements");
    fs::create_dir(at_statements.join(".regn")).unwrap();
    let behind = target.join(".regn").join("statements");
    assert!(link(
        &behind,
        &at_statements.join(".regn").join("statements")
    ));
    for kind in ["project", "contribution", "withdrawal"] {
        says(
            &at_regn,
            kind,
            "regn: not-a-plain-file: .regn is not a plain folder.",
        );
        says(
            &at_statements,
            kind,
            "regn: not-a-plain-file: .regn/statements is not a plain folder.",
        );
    }
    assert_eq!(holds(&target), before);
}

// holds: SEC-4, UX-5
#[cfg(unix)]
#[test]
fn what_cannot_be_read_takes_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &Path, mode: u32| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    let regn = record("not-to-list");
    mode(&regn.join(".regn"), 0o300);
    if fs::read_dir(regn.join(".regn")).is_ok() {
        did_not_run("the rights of this run read everything");
        open_again(&regn);
        return;
    }
    let says = |root: &Path, sentence: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_regn"))
            .args(command("withdrawal", &required("withdrawal")))
            .current_dir(root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        no_word_of_judgement(&[&output.stdout, &output.stderr]);
        open_again(root);
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            format!("{sentence}\nNothing was written.\n")
        );
        assert_eq!(holds(root).len(), 3);
    };
    says(&regn, "regn: could not read .regn.");

    let whole = record("root-not-to-list");
    mode(&whole, 0o300);
    says(
        &whole,
        "regn: could not read the folder in which it was run.",
    );
}

// holds: SEC-4, UX-5
#[cfg(not(unix))]
#[test]
fn rights() {
    did_not_run("the rights of a folder are tried on Unix only");
}
