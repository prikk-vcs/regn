//! Tests of the putting of a statement file into a working copy (RFC 002, sections 6.2 and
//! 7.1).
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

use regn_model::{
    Links, Maintainers, Name, Project, PublicKey, RecordId, Shape, Statement, StatementId,
    Withdrawal,
};
use regn_record::{
    Accepted, FileName, Finding, PutCause, Reading, RefusalId, put_statement, read_folder,
    write_statement,
};

/// Says that a test did not run. A direct write: the harness keeps what `eprintln!` writes
/// in a test that passes.
fn did_not_run(what: &str) {
    let line = format!("did not run: {what}\n");
    std::io::stderr().write_all(line.as_bytes()).unwrap();
}

/// A new, empty folder for one test.
fn root(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("put")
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

fn key() -> PublicKey {
    PublicKey::new(&"a1".repeat(32)).unwrap()
}

fn id() -> StatementId {
    StatementId::new(&format!("{}/project-0000000000000001", "d4".repeat(32))).unwrap()
}

/// A statement that begins a record.
fn a_root() -> Statement {
    Statement::Project(Project {
        speaker: key(),
        shape: Shape::Root,
        name: Name::new("Example").unwrap(),
        maintainers: Maintainers::new(vec![key()]).unwrap(),
        about: None,
        links: Links::default(),
    })
}

fn record() -> RecordId {
    RecordId::new(&id().to_string()).unwrap()
}

/// A statement that needs a record.
fn a_withdrawal() -> Statement {
    Statement::Withdrawal(Withdrawal {
        record: record(),
        speaker: key(),
        of: id(),
    })
}

fn name() -> FileName {
    FileName::new("a.json").unwrap()
}

/// The cause for which `statement` was not put. Nothing of the call may stay.
fn cause(root: &Path, statement: &Statement) -> PutCause {
    let fault = put_statement(root, &name(), statement).unwrap_err();
    assert_eq!(fault.stays(), None);
    fault.cause().clone()
}

fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

// holds: CAP-3
#[test]
fn a_root_makes_the_folders_and_the_file() {
    let root = root("a-root");
    let put = put_statement(&root, &name(), &a_root()).unwrap();
    assert_eq!(put.path(), ".regn/statements/a.json");
    assert_eq!(put.text(), write_statement(&a_root()).unwrap());
    assert_eq!(
        fs::read(root.join(put.path())).unwrap(),
        put.text().as_bytes()
    );
    let Reading::Entries(entries) = read_folder(&root) else {
        panic!("there is a file");
    };
    assert_eq!(entries.all().len(), 1);
    assert_eq!(
        entries.all()[0].finding(),
        &Finding::Accepted(Box::new(Accepted::Statement(a_root())))
    );
}

// holds: SEC-4
#[test]
fn only_a_statement_that_begins_a_record_makes_a_folder() {
    let root = root("no-record");
    let successor = Statement::Project(Project {
        shape: Shape::Successor {
            record: record(),
            replaces: id(),
        },
        ..match a_root() {
            Statement::Project(project) => project,
            _ => panic!("a project"),
        }
    });
    assert_eq!(cause(&root, &a_withdrawal()), PutCause::NoRecord);
    assert_eq!(cause(&root, &successor), PutCause::NoRecord);
    assert!(names_in(&root).is_empty());
    fs::create_dir(root.join(".regn")).unwrap();
    assert_eq!(cause(&root, &a_withdrawal()), PutCause::NoRecord);
    assert!(names_in(&root.join(".regn")).is_empty());
    // A root finds `.regn` and makes the rest.
    put_statement(&root, &name(), &a_root()).unwrap();
}

// holds: SEC-4
#[test]
fn a_folder_in_another_case_is_no_record() {
    let root = root("upper-case");
    fs::create_dir_all(root.join(".regn/Statements")).unwrap();
    assert_eq!(cause(&root, &a_withdrawal()), PutCause::NoRecord);
    assert_eq!(names_in(&root.join(".regn")), ["Statements"]);
    assert!(names_in(&root.join(".regn/Statements")).is_empty());
}

// holds: SEC-4
#[test]
fn an_entry_of_the_same_name_is_not_replaced() {
    let taken = PutCause::Taken(".regn/statements/a.json".to_owned());

    let file = root("name-of-a-file");
    fs::create_dir_all(file.join(".regn/statements")).unwrap();
    fs::write(file.join(".regn/statements/a.json"), "held").unwrap();
    assert_eq!(cause(&file, &a_withdrawal()), taken);
    let held = fs::read_to_string(file.join(".regn/statements/a.json")).unwrap();
    assert_eq!(held, "held");

    let nothing = root("name-of-a-link");
    fs::create_dir_all(nothing.join(".regn/statements")).unwrap();
    let target = nothing.join("target");
    if !link(&target, nothing.join(".regn/statements/a.json"), false) {
        did_not_run("this run may make no link");
        return;
    }
    assert_eq!(cause(&nothing, &a_withdrawal()), taken);
    assert!(fs::symlink_metadata(&target).is_err(), "written through");
}

// holds: SEC-4
#[test]
fn what_is_no_plain_folder_is_not_written_into() {
    let file = root("regn-is-a-file");
    fs::write(file.join(".regn"), "x").unwrap();
    assert_eq!(
        cause(&file, &a_root()),
        PutCause::NotAPlainFolder(".regn", RefusalId::StrayFile)
    );
    let file = root("statements-is-a-file");
    fs::create_dir(file.join(".regn")).unwrap();
    fs::write(file.join(".regn/statements"), "x").unwrap();
    assert_eq!(
        cause(&file, &a_root()),
        PutCause::NotAPlainFolder(".regn/statements", RefusalId::StrayFile)
    );

    let target = root("link-target");
    fs::create_dir(target.join("statements")).unwrap();
    let at_regn = root("link-at-regn");
    if !link(&target, at_regn.join(".regn"), true) {
        did_not_run("this run may make no link");
        return;
    }
    assert_eq!(
        cause(&at_regn, &a_withdrawal()),
        PutCause::NotAPlainFolder(".regn", RefusalId::NotAPlainFile)
    );
    let at_statements = root("link-at-statements");
    fs::create_dir(at_statements.join(".regn")).unwrap();
    assert!(link(
        target.join("statements"),
        at_statements.join(".regn/statements"),
        true
    ));
    assert_eq!(
        cause(&at_statements, &a_withdrawal()),
        PutCause::NotAPlainFolder(".regn/statements", RefusalId::NotAPlainFile)
    );
    assert!(names_in(&target.join("statements")).is_empty());
}

// holds: CAP-3
#[test]
fn what_has_no_text_makes_nothing() {
    let root = root("no-text");
    // A contribution that names its speaker as a key has no text.
    let contribution = Statement::Contribution(regn_model::Contribution {
        record: record(),
        speaker: key(),
        replaces: None,
        subject: regn_model::Subject::Key(key()),
        work: regn_model::KindOfWork::new("code").unwrap(),
        about: None,
        period: None,
        evidence: regn_model::Evidence::default(),
    });
    assert_eq!(
        cause(&root, &contribution),
        PutCause::Unwritable(RefusalId::BadSubject)
    );
    assert!(names_in(&root).is_empty());
}

// holds: PRV-5
#[test]
fn what_was_put_is_taken_back_and_nothing_else() {
    let whole = root("take-back");
    let put = put_statement(&whole, &name(), &a_root()).unwrap();
    assert_eq!(put.take_back(), Ok(()));
    assert!(names_in(&whole).is_empty());

    let there = root("take-back-beside");
    fs::create_dir_all(there.join(".regn")).unwrap();
    fs::write(there.join(".regn/notes"), "x").unwrap();
    let put = put_statement(&there, &name(), &a_root()).unwrap();
    assert_eq!(put.take_back(), Ok(()));
    assert_eq!(names_in(&there.join(".regn")), ["notes"]);

    // What another program put into a folder that this call made stays, and the folder with it.
    let theirs = root("take-back-theirs");
    let put = put_statement(&theirs, &name(), &a_root()).unwrap();
    fs::write(theirs.join(".regn/statements/b.json"), "theirs").unwrap();
    assert_eq!(put.take_back(), Err(".regn/statements".to_owned()));
    assert_eq!(names_in(&theirs.join(".regn/statements")), ["b.json"]);
}

// holds: SEC-4, PRV-5
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn a_root_whose_file_cannot_be_made_leaves_no_folder() {
    // A system bounds the length of a path. In a folder whose path is a little shorter than
    // that bound, both folders can be made, and no file under them.
    const BOUND: usize = if cfg!(target_os = "macos") {
        1024
    } else {
        4096
    };
    let long = |start: &str| {
        let mut path = root(start);
        while path.as_os_str().len() + 1 < BOUND - 40 {
            let more = BOUND - 40 - path.as_os_str().len() - 1;
            path.push("d".repeat(more.min(200)));
        }
        fs::create_dir_all(&path).unwrap();
        path
    };
    let long_name = FileName::new(&format!("{}.json", "n".repeat(64))).unwrap();
    let not_made = PutCause::NotMade(format!(".regn/statements/{long_name}"));

    let empty = long("long-empty");
    let fault = put_statement(&empty, &long_name, &a_root()).unwrap_err();
    assert_eq!((fault.cause(), fault.stays()), (&not_made, None));
    assert!(names_in(&empty).is_empty());

    let held = long("long-held");
    fs::create_dir(held.join(".regn")).unwrap();
    fs::write(held.join(".regn/notes"), "x").unwrap();
    let fault = put_statement(&held, &long_name, &a_root()).unwrap_err();
    assert_eq!((fault.cause(), fault.stays()), (&not_made, None));
    assert_eq!(names_in(&held.join(".regn")), ["notes"]);
}

// holds: SEC-4, PRV-5
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[test]
fn a_root_whose_file_cannot_be_made() {
    did_not_run("a path that is too long for a file is tried on Linux and macOS only");
}

// holds: SEC-4
#[cfg(unix)]
#[test]
fn what_cannot_be_read_is_not_written_into() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &Path, mode: u32| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    };
    let whole = root("root-not-to-list");
    mode(&whole, 0o300);
    if fs::read_dir(&whole).is_ok() {
        did_not_run("the rights of this run read everything");
        open_again(&whole);
        return;
    }
    assert_eq!(cause(&whole, &a_root()), PutCause::NotRead("."));
    open_again(&whole);
    assert!(names_in(&whole).is_empty());

    let regn = root("regn-not-to-list");
    fs::create_dir(regn.join(".regn")).unwrap();
    mode(&regn.join(".regn"), 0o300);
    assert_eq!(cause(&regn, &a_root()), PutCause::NotRead(".regn"));
    open_again(&regn);
    assert!(names_in(&regn.join(".regn")).is_empty());

    // A folder that may not be written: nothing is made, and the cause is said.
    let shut = root("root-not-to-write");
    mode(&shut, 0o500);
    assert_eq!(
        cause(&shut, &a_root()),
        PutCause::NotMade(".regn".to_owned())
    );
    open_again(&shut);
}

// holds: SEC-4
#[cfg(not(unix))]
#[test]
fn rights() {
    did_not_run("the rights of a folder are tried on Unix only");
}
