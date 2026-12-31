//! Tests of the look at a working copy's `.regn` (RFC 002, sections 7.1 and 12).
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

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use regn_record::{Accepted, Finding, Reading, read_folder};

/// Says that a test did not run. A direct write: the harness keeps what `eprintln!` writes
/// in a test that passes.
fn did_not_run(what: &str) {
    let line = format!("did not run: {what}\n");
    std::io::stderr().write_all(line.as_bytes()).unwrap();
}

/// A new, empty folder for one test.
fn root(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("folder")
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

fn record_id() -> String {
    format!("{}/project-0000000000000001", "d4".repeat(32))
}

/// A withdrawal that follows the form.
fn good() -> String {
    format!(
        "{{\"format\": \"regn-statement-v0\", \"kind\": \"withdrawal\", \"record\": \"{0}\", \
         \"speaker\": \"{1}\", \"of\": \"{0}\"}}\n",
        record_id(),
        "a1".repeat(32)
    )
}

/// Writes a file below `root`, with the folders that it needs.
fn put(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn folder(root: &Path, path: &str) {
    fs::create_dir_all(root.join(path)).unwrap();
}

/// The entries as `path: what`, or `None` where there is no entry to give.
fn found(root: &Path) -> Option<Vec<String>> {
    let Reading::Entries(entries) = read_folder(root) else {
        return None;
    };
    assert!(!entries.all().is_empty());
    let line = |entry: &regn_record::Entry| {
        let what = match entry.finding() {
            Finding::Accepted(accepted) => match accepted.as_ref() {
                Accepted::Statement(statement) => statement.kind().word().to_owned(),
                Accepted::Envelope(_) => "envelope".to_owned(),
            },
            Finding::Refused(refusal) => refusal.id().to_string(),
            Finding::NotRead => "not-read".to_owned(),
        };
        format!("{}: {what}", entry.path())
    };
    Some(entries.all().iter().map(line).collect())
}

fn knows_every_statement_file(root: &Path) -> bool {
    match read_folder(root) {
        Reading::NoEntry => true,
        Reading::Entries(entries) => entries.knows_every_statement_file(),
    }
}

fn lines(lines: &[&str]) -> Option<Vec<String>> {
    Some(lines.iter().map(|&line| line.to_owned()).collect())
}

// holds: CAP-4
#[test]
fn where_there_is_nothing_to_check_that_is_said() {
    let none = root("no-regn");
    put(&none, "source.txt", "x");
    assert_eq!(read_folder(&none), Reading::NoEntry);
    let empty = root("empty-regn");
    folder(&empty, ".regn");
    assert_eq!(read_folder(&empty), Reading::NoEntry);
    let empty = root("empty-statements");
    folder(&empty, ".regn/statements");
    assert_eq!(read_folder(&empty), Reading::NoEntry);
    // A folder in another case is no record, on any system: the name is compared as it is.
    let other = root("upper-case-regn");
    put(&other, ".REGN/statements/a.json", &good());
    assert_eq!(read_folder(&other), Reading::NoEntry);
    // And a record whose files follow the form is told apart from all of these.
    let one = root("one-file");
    put(&one, ".regn/statements/a.json", &good());
    assert_eq!(found(&one), lines(&[".regn/statements/a.json: withdrawal"]));
}

// holds: CAP-4
#[test]
fn the_entries_stand_in_the_order_of_their_paths() {
    let root = root("order");
    put(&root, ".regn/statements/b.json", &good());
    put(&root, ".regn/statements/a.json", &good());
    // `-` is before `/`: the order is that of the whole path, and not of its parts.
    put(&root, ".regn/statements-old", "x");
    put(&root, ".regn/aaa", "x");
    put(&root, ".regn/zzz", "x");
    assert_eq!(
        found(&root),
        lines(&[
            ".regn/aaa: stray-file",
            ".regn/statements-old: stray-file",
            ".regn/statements/a.json: withdrawal",
            ".regn/statements/b.json: withdrawal",
            ".regn/zzz: stray-file",
        ])
    );
    let Reading::Entries(entries) = read_folder(&root) else {
        panic!("there are entries");
    };
    assert!(entries.knows_every_statement_file());
    let statement_files: Vec<bool> = entries
        .all()
        .iter()
        .map(regn_record::Entry::is_statement_file)
        .collect();
    assert_eq!(statement_files, [false, false, true, true, false]);
}

// holds: SEC-4
#[test]
fn what_may_not_be_there_is_refused_and_nothing_below_it_is_read() {
    let root = root("refused");
    put(&root, ".regn/notes", "x");
    put(&root, ".regn/other/a.json", &good());
    put(&root, ".regn/statements/folder.json/a.json", &good());
    put(&root, ".regn/statements/Capital.json", &good());
    let largest = format!("{:<16384}", good());
    put(&root, ".regn/statements/at-the-bound.json", &largest);
    put(&root, ".regn/statements/over.json", &format!("{largest} "));
    put(
        &root,
        ".regn/statements/far-over.json",
        &" ".repeat(1_000_000),
    );
    assert_eq!(
        found(&root),
        lines(&[
            ".regn/notes: stray-file",
            ".regn/other: stray-file",
            ".regn/statements/Capital.json: bad-file-name",
            ".regn/statements/at-the-bound.json: withdrawal",
            ".regn/statements/far-over.json: too-large",
            ".regn/statements/folder.json: stray-file",
            ".regn/statements/over.json: too-large",
        ])
    );
}

// holds: SEC-4
#[test]
fn of_an_entry_that_breaks_two_rows_of_the_first_step_the_earlier_is_named() {
    let root = root("first-step");
    // A folder whose name is not permitted either: it is stray before its name is judged.
    folder(&root, ".regn/statements/Folder");
    // A name that is not permitted, on a file that is too large and on one that is no
    // statement: the name is judged before anything of the file is read.
    put(&root, ".regn/statements/Large.json", &" ".repeat(20_000));
    put(&root, ".regn/statements/Text.json", "no statement");
    let mut expected = vec![
        ".regn/statements/Folder: stray-file",
        ".regn/statements/Large.json: bad-file-name",
    ];
    // A link whose name is not permitted either: it is no plain file before it is anything.
    if link("nowhere", root.join(".regn/statements/Link"), false) {
        expected.push(".regn/statements/Link: not-a-plain-file");
    } else {
        did_not_run("this run may make no link");
    }
    expected.push(".regn/statements/Text.json: bad-file-name");
    assert_eq!(found(&root), lines(&expected));
}

// holds: SEC-4
#[test]
fn a_plain_file_in_the_place_of_a_folder_is_stray() {
    let file = root("regn-is-a-file");
    put(&file, ".regn", "x");
    assert_eq!(found(&file), lines(&[".regn: stray-file"]));
    let file = root("statements-is-a-file");
    put(&file, ".regn/statements", "x");
    assert_eq!(found(&file), lines(&[".regn/statements: stray-file"]));
}

// holds: SEC-4
#[test]
fn an_entry_gives_the_format_of_a_file_that_got_as_far_as_its_fields() {
    let root = root("formats");
    put(&root, ".regn/statements/a.json", &good());
    put(
        &root,
        ".regn/statements/b.json",
        "{\"format\": \"regn-statement-v999\", \"kind\": \"withdrawal\"}\n",
    );
    put(
        &root,
        ".regn/statements/c.json",
        "{\"format\": \"regn-statement-v7\"}\n",
    );
    put(&root, ".regn/statements/d.json", "{\"format\": \"x\"}\n");
    put(&root, ".regn/statements/e.json", "{\"format\": 5}\n");
    let Reading::Entries(entries) = read_folder(&root) else {
        panic!("there are entries");
    };
    let formats: Vec<Option<String>> = entries
        .all()
        .iter()
        .map(|entry| entry.format().map(ToString::to_string))
        .collect();
    let named = |name: &str| Some(name.to_owned());
    assert_eq!(
        formats,
        [
            named("regn-statement-v0"),
            named("regn-statement-v999"),
            // Refused for its kind, and its format is known.
            named("regn-statement-v7"),
            None,
            None,
        ]
    );
}

// holds: CAP-4, SEC-4
#[test]
fn a_refused_entry_and_no_statement_file_is_not_nothing() {
    let beside = root("notes-beside-empty-statements");
    folder(&beside, ".regn/statements");
    put(&beside, ".regn/notes", "x");
    assert_eq!(found(&beside), lines(&[".regn/notes: stray-file"]));
    let only = root("only-a-folder");
    folder(&only, ".regn/statements/a.json");
    assert_eq!(
        found(&only),
        lines(&[".regn/statements/a.json: stray-file"])
    );
    assert!(knows_every_statement_file(&only));
    let link_only = root("only-a-link");
    folder(&link_only, ".regn/statements");
    if link("nowhere", link_only.join(".regn/statements/a.json"), false) {
        assert_eq!(
            found(&link_only),
            lines(&[".regn/statements/a.json: not-a-plain-file"])
        );
    } else {
        did_not_run("this run may make no link");
    }
}

// holds: SEC-4
#[test]
fn a_folder_in_another_case_is_a_stray_entry_on_every_system() {
    let root = root("upper-case-statements");
    put(&root, ".regn/Statements/a.json", &good());
    assert_eq!(found(&root), lines(&[".regn/Statements: stray-file"]));
}

/// Makes a link at `at` that leads to `target`, a folder or not. Says whether the system
/// made it: Windows asks for a right that not every run has.
fn link(target: impl AsRef<Path>, at: impl AsRef<Path>, to_a_folder: bool) -> bool {
    #[cfg(unix)]
    let made = {
        let _ = to_a_folder;
        std::os::unix::fs::symlink(target, at)
    };
    #[cfg(windows)]
    let made = if to_a_folder {
        std::os::windows::fs::symlink_dir(target, at)
    } else {
        std::os::windows::fs::symlink_file(target, at)
    };
    made.is_ok()
}

// holds: SEC-4
#[test]
fn a_link_is_refused_and_not_followed() {
    if !link("nowhere", root("can-a-link-be-made").join("a"), false) {
        did_not_run("this run may make no link");
        return;
    }
    // The links lead to a record that follows the form: a followed link would show it.
    let target = root("link-target");
    put(&target, ".regn/statements/a.json", &good());
    let file = target.join(".regn/statements/a.json");

    let at_a_file = root("link-at-a-file");
    folder(&at_a_file, ".regn/statements");
    assert!(link(
        &file,
        at_a_file.join(".regn/statements/a.json"),
        false
    ));
    assert!(link(
        "nowhere",
        at_a_file.join(".regn/statements/b.json"),
        false
    ));
    assert!(link(&file, at_a_file.join(".regn/c"), false));
    assert_eq!(
        found(&at_a_file),
        lines(&[
            ".regn/c: not-a-plain-file",
            ".regn/statements/a.json: not-a-plain-file",
            ".regn/statements/b.json: not-a-plain-file",
        ])
    );

    let at_regn = root("link-at-regn");
    assert!(link(target.join(".regn"), at_regn.join(".regn"), true));
    assert_eq!(found(&at_regn), lines(&[".regn: not-a-plain-file"]));

    let at_statements = root("link-at-statements");
    folder(&at_statements, ".regn");
    assert!(link(
        target.join(".regn").join("statements"),
        at_statements.join(".regn").join("statements"),
        true
    ));
    assert_eq!(
        found(&at_statements),
        lines(&[".regn/statements: not-a-plain-file"])
    );
    assert!(knows_every_statement_file(&at_statements));
}

// holds: SEC-4
#[cfg(unix)]
#[test]
fn a_socket_is_refused_and_not_opened() {
    use std::os::unix::net::UnixListener;
    let root = root("socket");
    folder(&root, ".regn/statements");
    // The path of a socket has a short bound: it is bound under a short path and moved.
    let short = Path::new(env!("CARGO_TARGET_TMPDIR")).join("s");
    let _ = fs::remove_file(&short);
    let Ok(_listener) = UnixListener::bind(&short) else {
        did_not_run("no socket can be made under the folder of the tests");
        return;
    };
    fs::rename(&short, root.join(".regn/statements/a.json")).unwrap();
    assert_eq!(
        found(&root),
        lines(&[".regn/statements/a.json: not-a-plain-file"])
    );
}

// holds: SEC-4
#[cfg(unix)]
#[test]
fn what_cannot_be_read_is_neither_refused_nor_passed() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: PathBuf, mode: u32| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    let not_known = |root: &Path, expected: &[&str]| {
        assert_eq!(found(root), lines(expected));
        assert!(!knows_every_statement_file(root), "{expected:?}");
    };

    let file = root("file-without-the-right");
    put(&file, ".regn/statements/a.json", &good());
    put(&file, ".regn/statements/b.json", &good());
    mode(file.join(".regn/statements/a.json"), 0);
    if fs::read(file.join(".regn/statements/a.json")).is_ok() {
        did_not_run("the rights of this run read everything");
        return;
    }
    not_known(
        &file,
        &[
            ".regn/statements/a.json: not-read",
            ".regn/statements/b.json: withdrawal",
        ],
    );

    // A folder that may not be listed: no entry of it is given.
    let shut = root("statements-not-to-list");
    put(&shut, ".regn/statements/a.json", &good());
    mode(shut.join(".regn/statements"), 0);
    not_known(&shut, &[".regn/statements: not-read"]);

    // A folder that may be listed and not entered: one for each of its entries, whatever
    // the listing said of its kind.
    let listed = root("statements-not-to-enter");
    put(&listed, ".regn/statements/a.json", &good());
    folder(&listed, ".regn/statements/b");
    mode(listed.join(".regn/statements"), 0o400);
    not_known(
        &listed,
        &[
            ".regn/statements/a.json: not-read",
            ".regn/statements/b: not-read",
        ],
    );

    let unlisted = root("regn-not-to-list");
    put(&unlisted, ".regn/statements/a.json", &good());
    mode(unlisted.join(".regn"), 0);
    not_known(&unlisted, &[".regn: not-read"]);

    let unentered = root("regn-not-to-enter");
    put(&unentered, ".regn/statements/a.json", &good());
    mode(unentered.join(".regn"), 0o400);
    not_known(&unentered, &[".regn/statements: not-read"]);

    let whole = root("root-not-to-list");
    put(&whole, ".regn/statements/a.json", &good());
    mode(whole.clone(), 0);
    not_known(&whole, &[".: not-read"]);

    for root in [file, shut, listed, unlisted, unentered, whole] {
        open_again(&root);
    }
}

// holds: SEC-4
#[cfg(target_os = "linux")]
#[test]
fn a_name_that_is_no_text_is_refused_and_given_with_a_mark() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let root = root("name-that-is-no-text");
    folder(&root, ".regn/statements");
    let name = OsStr::from_bytes(b"a\xff.json");
    fs::write(root.join(".regn/statements").join(name), good()).unwrap();
    assert_eq!(
        found(&root),
        lines(&[".regn/statements/a\u{FFFD}.json: bad-file-name"])
    );
}

// holds: SEC-4
#[cfg(not(target_os = "linux"))]
#[test]
fn a_name_that_is_no_text() {
    did_not_run("a name that is no text is tried on Linux only");
}

// holds: SEC-4
#[cfg(not(unix))]
#[test]
fn sockets_and_rights() {
    did_not_run("sockets and the rights of a file are tried on Unix only");
}
