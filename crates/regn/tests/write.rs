//! Tests of the built program: what `regn write` writes and says (RFC 002, sections 6.2, 7.3
//! and 12).
//!
//! A test that the system does not allow says on standard error that it did not run.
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
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use regn_model::{
    About, Contribution, Evidence, KindOfWork, Link, Links, Maintainers, Name, PatchId, Period,
    Pointer, Project, PublicKey, RecordId, Shape, Statement, StatementId, Subject, Withdrawal,
};
use regn_record::{Accepted, Finding, Reading, read_folder};

/// Says that a test did not run. A direct write: the harness keeps what `eprintln!` writes
/// in a test that passes.
#[cfg(not(target_os = "linux"))]
fn did_not_run(what: &str) {
    use std::io::Write as _;
    let line = format!("did not run: {what}\n");
    std::io::stderr().write_all(line.as_bytes()).unwrap();
}

/// A new, empty folder for one test.
fn root(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("write")
        .join(name);
    if path.exists() {
        fs::remove_dir_all(&path).unwrap();
    }
    fs::create_dir_all(&path).unwrap();
    path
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

/// Starts the built program in `root` with these arguments, and waits for it.
fn regn(root: &Path, args: &[&str]) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_regn"))
        .args(args)
        .current_dir(root)
        .stdin(Stdio::null())
        .output()
        .expect("the built program starts");
    no_word_of_judgement(&[&output.stdout, &output.stderr]);
    output
}

fn key(pair: &str) -> String {
    pair.repeat(32)
}

fn id(name: &str) -> String {
    format!("{}/{name}", key("d4"))
}

fn record_id() -> String {
    id("project-0000000000000001")
}

/// The statement files under `root`, by their names.
fn files(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join(".regn/statements")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// A folder that holds a record: a root that was written there.
fn record(name: &str) -> PathBuf {
    let root = root(name);
    let a1 = key("a1");
    let output = regn(
        &root,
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
    );
    assert_eq!(output.status.code(), Some(0));
    root
}

/// Runs a command that must write one file, and returns its output, the path that it names and
/// the text of the file there.
fn wrote(root: &Path, args: &[&str]) -> (String, String, String) {
    let before = files(root);
    let output = regn(root, args);
    let out = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        (
            output.status.code(),
            String::from_utf8(output.stderr).unwrap()
        ),
        (Some(0), String::new()),
        "{args:?}"
    );
    let path = out
        .strip_prefix("regn wrote ")
        .and_then(|rest| rest.split_once(":\n"))
        .map(|(path, _)| path.to_owned())
        .unwrap();
    let new: Vec<String> = files(root)
        .into_iter()
        .filter(|name| !before.contains(name))
        .collect();
    assert_eq!(new.len(), 1, "{args:?}");
    assert_eq!(path, format!(".regn/statements/{}", new[0]));
    let text = fs::read_to_string(root.join(&path)).unwrap();
    (out, path, text)
}

/// The statement of the file at `path`, as regn reads the folder.
fn read(root: &Path, path: &str) -> Statement {
    let Reading::Entries(entries) = read_folder(root) else {
        panic!("there is a file");
    };
    let entry = entries
        .all()
        .iter()
        .find(|entry| entry.path() == path)
        .unwrap();
    match entry.finding() {
        Finding::Accepted(accepted) => match accepted.as_ref() {
            Accepted::Statement(statement) => statement.clone(),
            Accepted::Envelope(_) => panic!("a known format"),
        },
        other => panic!("{path}: {other:?}"),
    }
}

/// Runs a command, and returns the statement that it wrote. The name of the file begins with
/// the kind.
fn statement_of(root: &Path, args: &[&str]) -> Statement {
    let (_, path, _) = wrote(root, args);
    let statement = read(root, &path);
    let start = format!(".regn/statements/{}-", statement.kind());
    assert!(path.starts_with(&start), "{path}");
    statement
}

// holds: CAP-3
#[test]
fn each_form_writes_its_statement() {
    let root = root("forms");
    let (a1, b2, c3, e5) = (key("a1"), key("b2"), key("c3"), key("e5"));
    let record = record_id();
    let other = id("contribution-0000000000000003");
    let speaker = PublicKey::new(&a1).unwrap();
    let second = PublicKey::new(&b2).unwrap();

    assert_eq!(
        statement_of(
            &root,
            &[
                "write",
                "project",
                "--speaker",
                &a1,
                "--name",
                "Example project",
                "--maintainer",
                &b2,
            ],
        ),
        Statement::Project(Project {
            speaker,
            shape: Shape::Root,
            name: Name::new("Example project").unwrap(),
            maintainers: Maintainers::new(vec![second]).unwrap(),
            about: None,
            links: Links::default(),
        })
    );

    // The options stand in any order, and those that repeat keep theirs.
    assert_eq!(
        statement_of(
            &root,
            &[
                "write",
                "project",
                "--maintainer",
                &b2,
                "--link",
                "https://example.org/b",
                "--replaces",
                &other,
                "--about",
                "One line.",
                "--record",
                &record,
                "--maintainer",
                &a1,
                "--name",
                "Example",
                "--link",
                "https://example.org/a",
                "--speaker",
                &a1,
            ],
        ),
        Statement::Project(Project {
            speaker,
            shape: Shape::Successor {
                record: RecordId::new(&record).unwrap(),
                replaces: StatementId::new(&other).unwrap(),
            },
            name: Name::new("Example").unwrap(),
            maintainers: Maintainers::new(vec![second, speaker]).unwrap(),
            about: Some(About::new("One line.").unwrap()),
            links: Links::new(vec![
                Link::new("https://example.org/b").unwrap(),
                Link::new("https://example.org/a").unwrap(),
            ])
            .unwrap(),
        })
    );

    // Each pointer of `evidence` stands at its place, a patch or a link.
    let subject = format!("key:{b2}");
    let contribution = Contribution {
        record: RecordId::new(&record).unwrap(),
        speaker,
        replaces: Some(StatementId::new(&other).unwrap()),
        subject: Subject::Key(second),
        work: KindOfWork::new("review").unwrap(),
        about: Some(About::new("The storage design.").unwrap()),
        period: Some(Period::new("2027-01/2027-03").unwrap()),
        evidence: Evidence::new(vec![
            Pointer::Patch(PatchId::new(&c3).unwrap()),
            Pointer::Link(Link::new("https://example.org/x").unwrap()),
            Pointer::Patch(PatchId::new(&e5).unwrap()),
        ])
        .unwrap(),
    };
    assert_eq!(
        statement_of(
            &root,
            &[
                "write",
                "contribution",
                "--record",
                &record,
                "--speaker",
                &a1,
                "--work",
                "review",
                "--subject",
                &subject,
                "--about",
                "The storage design.",
                "--period",
                "2027-01/2027-03",
                "--patch",
                &c3,
                "--link",
                "https://example.org/x",
                "--patch",
                &e5,
                "--replaces",
                &other,
            ],
        ),
        Statement::Contribution(contribution.clone())
    );

    for (given, subject) in [("speaker", Subject::Speaker), ("unnamed", Subject::Unnamed)] {
        assert_eq!(
            statement_of(
                &root,
                &[
                    "write",
                    "contribution",
                    "--record",
                    &record,
                    "--speaker",
                    &a1,
                    "--work",
                    "gardening-2",
                    "--subject",
                    given,
                ],
            ),
            Statement::Contribution(Contribution {
                replaces: None,
                subject,
                work: KindOfWork::new("gardening-2").unwrap(),
                about: None,
                period: None,
                evidence: Evidence::default(),
                ..contribution.clone()
            })
        );
    }

    assert_eq!(
        statement_of(
            &root,
            &[
                "write",
                "withdrawal",
                "--record",
                &record,
                "--speaker",
                &a1,
                "--of",
                &other,
            ],
        ),
        Statement::Withdrawal(Withdrawal {
            record: RecordId::new(&record).unwrap(),
            speaker,
            of: StatementId::new(&other).unwrap(),
        })
    );
    assert_eq!(files(&root).len(), 6);
    let check = regn(&root, &["check", "--files-only"]);
    assert_eq!(check.status.code(), Some(0));
    let out = String::from_utf8(check.stdout).unwrap();
    assert!(
        out.starts_with(
            "Checked: the form of 6 statement files in this folder.\n  6 follow the form.\n"
        ),
        "{out}"
    );
}

// The sentences of RFC 002, section 6.2, written out here word for word.
const NOT_PUBLISHED: &str = "Nothing has left this machine. The file is not signed.";
const PERMANENT: &str = "When you commit this file and it is sealed, and anyone else has fetched it, everything above is public and cannot be taken back: the text, the file's name, and the message of your commit.";
const TYPED: &str = " The words that you typed are part of it. If they hold a person's name, that name stays for good.";
const NOT_CHECKED: &str =
    "\nregn has not checked that this repository holds the record that you named.";
const ROOT: &str = "This begins a new record. It counts only if one of the maintainer keys above seals it: compare each with the public MAINTAINER key of whoever will seal, before you commit. After you commit and seal, the id of this statement is the id of the record. Publish it where people look for your project: it is how they tell your record from another with the same name.";
const SUCCESSOR: &str = "This changes the keys of the record. From the block after the one that holds it, only the keys above speak for the project. It counts only if a key that the record names today seals it.";
const WITHDRAWAL: &str =
    "In a project's record, readers see a withdrawal when a maintainer has sealed it.";

/// What a run is to say beside the fixed parts.
struct Said {
    kind: &'static str,
    record_named: bool,
    typed_words: bool,
    further: Option<&'static str>,
}

/// Runs the command, and holds its whole output against the five parts.
fn says(root: &Path, args: &[&str], said: &Said) {
    let (out, path, text) = wrote(root, args);
    let speaker = key("a1");
    let not_checked = if said.record_named { NOT_CHECKED } else { "" };
    let typed = if said.typed_words { TYPED } else { "" };
    let further = said
        .further
        .map_or(String::new(), |sentence| format!("{sentence}\n\n"));
    let kind = said.kind;
    let expected = format!(
        "regn wrote {path}:\n\n\
         {text}\n\
         This statement names the key {speaker} as its speaker. It will count only if that is the key that your Prikk signs with. Compare it with the key that this prints:\n  prikk key public --role author{not_checked}\n\n\
         {NOT_PUBLISHED}\n\n\
         {PERMANENT}{typed}\n\n\
         {further}\
         Next, with Prikk:\n  prikk commit -m \"regn: a {kind} statement\"\n\
         That commits what has changed in this working copy, and not this file alone. The message holds no word of yours.\n\
         The guide \"A first record\" shows the steps after it: https://prikk-vcs.github.io/regn/docs/\n"
    );
    assert_eq!(out, expected, "{args:?}");
}

// holds: PRV-1, PRV-5, PRV-7
#[test]
fn what_is_permanent_is_said_in_five_parts_in_their_order() {
    let root = record("notice");
    let (a1, c3, record) = (key("a1"), key("c3"), record_id());
    let other = id("contribution-0000000000000003");

    let new_record = [
        "write",
        "project",
        "--speaker",
        &a1,
        "--name",
        "Example",
        "--maintainer",
        &a1,
    ];
    says(
        &root,
        &new_record,
        &Said {
            kind: "project",
            record_named: false,
            typed_words: true,
            further: Some(ROOT),
        },
    );
    let successor: Vec<&str> = new_record
        .iter()
        .copied()
        .chain(["--record", &record, "--replaces", &other])
        .collect();
    says(
        &root,
        &successor,
        &Said {
            kind: "project",
            record_named: true,
            typed_words: true,
            further: Some(SUCCESSOR),
        },
    );

    let contribution = [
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
    ];
    let with = |more: &[&'static str]| -> Vec<&str> {
        contribution.iter().copied().chain(more.to_vec()).collect()
    };
    let plain = Said {
        kind: "contribution",
        record_named: true,
        typed_words: false,
        further: None,
    };
    let typed = Said {
        typed_words: true,
        ..plain
    };
    // The kind of work `code` is of the core list, and so no word that a person typed.
    says(&root, &contribution, &plain);
    // A kind of work outside the list is one, also where it is the only one.
    let own_work: Vec<&str> = contribution
        .iter()
        .map(|&argument| {
            if argument == "code" {
                "alice"
            } else {
                argument
            }
        })
        .collect();
    says(&root, &own_work, &typed);
    // A period and a patch are no words that a person typed; an `about` and a link are.
    let patch: Vec<&str> = with(&["--period", "2027"])
        .into_iter()
        .chain(["--patch", &c3])
        .collect();
    says(
        &root,
        &patch,
        &Said {
            typed_words: false,
            ..typed
        },
    );
    says(&root, &with(&["--about", "A line."]), &typed);
    says(&root, &with(&["--link", "https://example.org/x"]), &typed);

    says(
        &root,
        &[
            "write",
            "withdrawal",
            "--record",
            &record,
            "--speaker",
            &a1,
            "--of",
            &other,
        ],
        &Said {
            kind: "withdrawal",
            record_named: true,
            typed_words: false,
            further: Some(WITHDRAWAL),
        },
    );
}

/// The first value of the list of RFC 002, section 7.3, "Characters that show nothing".
fn show_nothing() -> Vec<char> {
    [
        '\u{00AD}', '\u{115F}', '\u{1160}', '\u{200B}', '\u{3164}', '\u{FFA0}',
    ]
    .into_iter()
    .chain('\u{2060}'..='\u{2064}')
    .chain('\u{206A}'..='\u{206F}')
    .collect()
}

/// What part 1 says after the text of the file that `regn write` made for this name and about.
fn sayings(root: &Path, name: &str, about: &str) -> String {
    let a1 = key("a1");
    let (out, _, text) = wrote(
        root,
        &[
            "write",
            "project",
            "--speaker",
            &a1,
            "--name",
            name,
            "--maintainer",
            &a1,
            "--about",
            about,
        ],
    );
    // The text is never changed: the file holds it as it was given.
    assert!(text.contains(&format!("\"name\": \"{name}\"")), "{text}");
    assert!(text.contains(&format!("\"about\": \"{about}\"")), "{text}");
    let after = out.split_once(&text).unwrap().1;
    let (said, _) = after.split_once("This statement names the key").unwrap();
    said.to_owned()
}

// holds: PRV-5
#[test]
fn a_character_that_shows_nothing_is_said() {
    let root = root("unseen");
    for character in show_nothing() {
        let point = format!("U+{:04X}", u32::from(character));
        let name = format!("a{character}b");
        let about = format!("{character}x{character}");
        assert_eq!(
            sayings(&root, &name, &about),
            format!(
                "\nThe text of \"name\" holds 1 character that shows nothing: {point}.\n\
                 The text of \"about\" holds 2 characters that show nothing: {point}.\n\n"
            )
        );
    }
    assert_eq!(
        sayings(&root, "plain", "a\u{200B}b\u{00AD}c\u{200B}"),
        "\nThe text of \"about\" holds 3 characters that show nothing: U+200B, U+00AD.\n\n"
    );
    // A joiner and a variation selector are written, and not named: words and signs need them.
    assert_eq!(
        sayings(&root, "a\u{200D}b\u{200C}", "c\u{FE0F}\u{FE00}"),
        "\n"
    );
}

// holds: UX-5
#[test]
fn what_follows_an_option_is_its_value_unless_it_names_an_option() {
    let root = record("values");
    let (a1, record) = (key("a1"), record_id());
    let before = files(&root);
    let base = [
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
        "--about",
    ];
    for value in ["--something", "-", "--", "--About", "write"] {
        let args: Vec<&str> = base.iter().copied().chain([value]).collect();
        let (_, _, text) = wrote(&root, &args);
        assert!(text.contains(&format!("\"about\": \"{value}\"")), "{text}");
    }
    let after = files(&root);
    let args: Vec<&str> = base
        .iter()
        .copied()
        .chain(["--link", "https://example.org"])
        .collect();
    let output = regn(&root, &args);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "regn: the option --about has no value\nTry: regn --help\n"
    );
    assert_eq!(files(&root), after);
    assert_eq!(after.len(), before.len() + 5);
}

// holds: SEC-1
#[cfg(unix)]
#[test]
fn no_form_of_the_command_starts_prikk() {
    use std::os::unix::fs::PermissionsExt;
    let root = root("no-process");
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

    let (a1, record) = (key("a1"), record_id());
    let other = id("contribution-0000000000000003");
    let forms: [&[&str]; 4] = [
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
            "project",
            "--speaker",
            &a1,
            "--name",
            "Example",
            "--maintainer",
            &a1,
            "--record",
            &record,
            "--replaces",
            &other,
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
            &other,
        ],
    ];
    for args in forms {
        let output = Command::new(env!("CARGO_BIN_EXE_regn"))
            .args(args)
            .current_dir(&root)
            .env("PATH", &search)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        no_word_of_judgement(&[&output.stdout, &output.stderr]);
        assert_eq!(output.status.code(), Some(0), "{args:?}");
    }
    assert!(!mark.exists(), "prikk was started");
}

/// The arguments of a root, of a key `a1`.
#[cfg(unix)]
fn a_root(a1: &str) -> [&str; 8] {
    [
        "write",
        "project",
        "--speaker",
        a1,
        "--name",
        "Example",
        "--maintainer",
        a1,
    ]
}

// holds: UX-5, PRV-5
#[cfg(target_os = "linux")]
#[test]
fn where_the_output_cannot_be_written_no_file_stays() {
    let run = |root: &Path, args: &[&str]| {
        let full = fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_regn"))
            .args(args)
            .current_dir(root)
            .stdin(Stdio::null())
            .stdout(full)
            .output()
            .unwrap();
        no_word_of_judgement(&[&output.stderr]);
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            "regn: could not write its output.\n"
        );
    };
    let a1 = key("a1");
    let empty = root("full-root");
    run(&empty, &a_root(&a1));
    assert_eq!(fs::read_dir(&empty).unwrap().count(), 0);

    let held = record("full-record");
    let before = files(&held);
    run(&held, &a_root(&a1));
    assert_eq!(files(&held), before);
}

// holds: UX-5, PRV-5
#[cfg(not(target_os = "linux"))]
#[test]
fn where_the_output_cannot_be_written() {
    did_not_run("an output that cannot be written is tried on Linux only");
}

// holds: SEC-4, PRV-5
#[cfg(unix)]
#[test]
fn where_the_file_cannot_be_written_in_full_nothing_stays() {
    // Under this limit a file can be made, and no byte written into it: the system's signal
    // for that is ignored, so that the write fails.
    let run = |root: &Path, args: &[&str]| {
        let output = Command::new("/bin/sh")
            .args(["-c", "trap '' XFSZ; ulimit -f 0; exec \"$0\" \"$@\""])
            .arg(env!("CARGO_BIN_EXE_regn"))
            .args(args)
            .current_dir(root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        no_word_of_judgement(&[&output.stdout, &output.stderr]);
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(String::from_utf8(output.stdout).unwrap(), "");
        let err = String::from_utf8(output.stderr).unwrap();
        let name = err
            .strip_prefix("regn: could not make .regn/statements/project-")
            .and_then(|rest| rest.strip_suffix(".json.\nNothing was written.\n"));
        assert!(name.is_some_and(|name| name.len() == 16), "{err}");
    };
    let a1 = key("a1");
    let empty = root("limit-root");
    run(&empty, &a_root(&a1));
    assert_eq!(fs::read_dir(&empty).unwrap().count(), 0);

    let held = record("limit-record");
    let before = files(&held);
    run(&held, &a_root(&a1));
    assert_eq!(files(&held), before);
}

// holds: SEC-4, PRV-5
#[cfg(not(unix))]
#[test]
fn a_limit_and_a_stand_in() {
    did_not_run(
        "no start of prikk and no file that cannot be written in full are tried on Unix only",
    );
}
