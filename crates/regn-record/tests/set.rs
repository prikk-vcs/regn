//! Tests of the prepared set of files (RFC 002, section 12).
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

use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use regn_model::{
    About, Contribution, Envelope, Evidence, KindOfWork, Link, Links, Maintainers, Name, PatchId,
    Period, Pointer, Project, PublicKey, RecordId, Shape, Statement, StatementId, Subject,
    Withdrawal,
};
use regn_record::{Accepted, Finding, Reading, RefusalId, read_file, read_folder};

/// The folders of the set, one for each format.
const FORMATS: [&str; 2] = ["regn-statement-v0", "regn-statement-v999"];

/// One file of the set, and what its row says of it.
struct Case {
    /// The path of the file in the set.
    path: String,
    /// The name under which it is read.
    name: String,
    /// Its bytes, the written form turned into bytes.
    bytes: Vec<u8>,
    /// What the row expects, its words parted by one space.
    expected: String,
}

fn set() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("set")
}

/// Turns the written form into bytes: `<<e2 80 ae>>` names bytes, `<<20*9>>` one byte often.
fn bytes_of(written: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut rest = written;
    while let Some(open) = rest.windows(2).position(|pair| pair == b"<<") {
        let inside = &rest[open + 2..];
        let close = inside
            .windows(2)
            .position(|pair| pair == b">>")
            .expect("`<<` is closed");
        bytes.extend_from_slice(&rest[..open]);
        for token in std::str::from_utf8(&inside[..close])
            .unwrap()
            .split_whitespace()
        {
            let (byte, count) = token.split_once('*').unwrap_or((token, "1"));
            let byte = u8::from_str_radix(byte, 16).expect("a byte in hexadecimal");
            bytes.extend(std::iter::repeat_n(byte, count.parse().expect("a count")));
        }
        rest = &inside[close + 2..];
    }
    bytes.extend_from_slice(rest);
    bytes
}

fn case(format: &str, path: &str, expected: &str) -> Case {
    let held = fs::read(set().join(format).join(path))
        .unwrap_or_else(|error| panic!("{format}/{path}: {error}"));
    let file = path.rsplit('/').next().unwrap();
    let (name, bytes) = match file.strip_suffix(".written") {
        Some(name) => (name, bytes_of(&held)),
        None => (file, held),
    };
    Case {
        path: format!("{format}/{path}"),
        name: name.to_owned(),
        bytes,
        expected: expected.to_owned(),
    }
}

fn cases(format: &str) -> Vec<Case> {
    let table = fs::read_to_string(set().join(format).join("expected.txt")).unwrap();
    table
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let mut words = line.split_whitespace();
            let path = words.next().unwrap();
            case(format, path, &words.collect::<Vec<_>>().join(" "))
        })
        .collect()
}

fn all_cases() -> Vec<Case> {
    FORMATS.iter().flat_map(|format| cases(format)).collect()
}

/// What regn reads the file as, in the words of a row.
fn read_as(case: &Case) -> String {
    match read_file(&case.name, &case.bytes) {
        Ok(Accepted::Statement(statement)) => statement.kind().word().to_owned(),
        Ok(Accepted::Envelope(envelope)) => format!("envelope {}", envelope.kind()),
        Err(refusal) => match refusal.place() {
            Some(place) => format!("{} {} {}", refusal.id(), place.line, place.column),
            None => format!("{} no-place", refusal.id()),
        },
    }
}

// holds: CAP-4, SEC-4, INT-6
#[test]
fn every_file_of_the_set_is_read_as_its_row_says() {
    let wrong: Vec<String> = all_cases()
        .iter()
        .filter(|case| read_as(case) != case.expected)
        .map(|case| {
            format!(
                "{}: expected `{}`, read as `{}`",
                case.path,
                case.expected,
                read_as(case)
            )
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn files_below(folder: &Path, prefix: &str, held: &mut BTreeSet<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type().unwrap().is_dir() {
            files_below(&entry.path(), &format!("{name}/"), held);
        } else {
            held.insert(name);
        }
    }
}

// holds: CAP-4
#[test]
fn every_file_of_the_set_has_a_row() {
    for format in FORMATS {
        let mut held = BTreeSet::new();
        files_below(&set().join(format), &format!("{format}/"), &mut held);
        held.remove(&format!("{format}/expected.txt"));
        let named: BTreeSet<String> = cases(format).into_iter().map(|case| case.path).collect();
        assert_eq!(held, named);
    }
}

/// The ids that the entries of a made folder get, and whether a link was among the entries:
/// Windows asks for a right that not every run has.
fn ids_of_made_entries() -> (BTreeSet<RefusalId>, bool) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("set-made-entries");
    let _ = fs::remove_dir_all(&root);
    let statements = root.join(".regn").join("statements");
    fs::create_dir_all(statements.join("a-folder.json")).unwrap();
    let link = statements.join("a-link.json");
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink("nowhere", &link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file("nowhere", &link).is_ok();
    let Reading::Entries(entries) = read_folder(&root) else {
        panic!("the made entries are entries");
    };
    let ids = entries
        .all()
        .iter()
        .filter_map(|entry| match entry.finding() {
            Finding::Refused(refusal) => Some(refusal.id()),
            _ => None,
        })
        .collect();
    (ids, linked)
}

// holds: CAP-4, SEC-4
#[test]
fn every_refusal_id_has_a_file_or_a_made_entry() {
    let (mut got, linked) = ids_of_made_entries();
    if !linked {
        // No file of the set can be a link: without one, this id has nothing to get it.
        let line = b"did not run: no link, so nothing gets `not-a-plain-file`\n";
        std::io::stderr().write_all(line).unwrap();
        got.insert(RefusalId::NotAPlainFile);
    }
    for case in all_cases() {
        if let Some(id) = case.expected.split(' ').next() {
            got.extend(RefusalId::ALL.iter().find(|known| known.as_str() == id));
        }
    }
    let without: Vec<&str> = RefusalId::ALL
        .iter()
        .filter(|id| !got.contains(id))
        .map(|id| id.as_str())
        .collect();
    assert!(without.is_empty(), "no file and no entry gets {without:?}");
}

fn statement(format: &str, path: &str) -> Statement {
    let case = case(format, path, "");
    match read_file(&case.name, &case.bytes) {
        Ok(Accepted::Statement(statement)) => statement,
        other => panic!("{path}: {other:?}"),
    }
}

fn key(pair: &str) -> PublicKey {
    PublicKey::new(&pair.repeat(32)).unwrap()
}

fn patch(pair: &str) -> PatchId {
    PatchId::new(&pair.repeat(32)).unwrap()
}

fn record() -> RecordId {
    RecordId::new(&format!("{}/project-0000000000000001", "d4".repeat(32))).unwrap()
}

fn id(name: &str) -> StatementId {
    StatementId::new(&format!("{}/{name}", "d4".repeat(32))).unwrap()
}

// holds: CAP-4
#[test]
fn each_value_of_a_file_is_read_into_its_own_place() {
    let v0 = "regn-statement-v0";
    assert_eq!(
        statement(v0, "accepted/successor.json"),
        Statement::Project(Project {
            speaker: key("a1"),
            shape: Shape::Successor {
                record: record(),
                replaces: id("project-0000000000000002"),
            },
            name: Name::new("Example project").unwrap(),
            maintainers: Maintainers::new(vec![key("b2")]).unwrap(),
            about: Some(About::new("One line.").unwrap()),
            links: Links::new(vec![
                Link::new("https://example.org/a").unwrap(),
                Link::new("https://example.org/b").unwrap(),
            ])
            .unwrap(),
        })
    );
    // Another key than the speaker's as a subject is accepted. The two escapes are read, and
    // a joiner and a character that shows nothing stand as they were written.
    assert_eq!(
        statement(v0, "accepted/full-contribution.json.written"),
        Statement::Contribution(Contribution {
            record: record(),
            speaker: key("a1"),
            replaces: Some(id("contribution-0000000000000003")),
            subject: Subject::Key(key("b2")),
            work: KindOfWork::new("gardening-2").unwrap(),
            about: Some(
                About::new(
                    "A \"quoted\" word, a back\\slash, a joiner a\u{200D}b, a \
                     space\u{200B}that shows nothing."
                )
                .unwrap()
            ),
            period: Some(Period::new("2027-01/2027-03").unwrap()),
            evidence: Evidence::new(vec![
                Pointer::Patch(patch("c3")),
                Pointer::Link(Link::new("https://example.org/x").unwrap()),
            ])
            .unwrap(),
        })
    );
    let Statement::Contribution(unnamed) = statement(v0, "accepted/unnamed.json") else {
        panic!("a contribution");
    };
    assert_eq!(unnamed.subject, Subject::Unnamed);
    assert_eq!(unnamed.replaces, None);
    assert_eq!(unnamed.evidence, Evidence::default());
    assert_eq!(
        statement(v0, "accepted/withdrawal.json"),
        Statement::Withdrawal(Withdrawal {
            record: record(),
            speaker: key("a1"),
            of: id("contribution-0000000000000003"),
        })
    );
}

// holds: CAP-4
#[test]
fn the_layout_of_a_file_and_the_order_of_its_keys_mean_nothing() {
    let v0 = "regn-statement-v0";
    let other = statement(v0, "accepted/other-layout.json");
    let laid_out = format!(
        "{{\n  \"format\": \"regn-statement-v0\",\n  \"kind\": \"contribution\",\n  \
         \"record\": \"{}\",\n  \"speaker\": \"{}\",\n  \"subject\": {{\n    \
         \"is\": \"speaker\"\n  }},\n  \"work\": \"review\"\n}}\n",
        record(),
        "a1".repeat(32)
    );
    assert_eq!(
        read_file("a.json", laid_out.as_bytes()),
        Ok(Accepted::Statement(other))
    );
}

fn envelope(path: &str) -> Envelope {
    let case = case("regn-statement-v999", path, "");
    match read_file(&case.name, &case.bytes) {
        Ok(Accepted::Envelope(envelope)) => envelope,
        other => panic!("{path}: {other:?}"),
    }
}

// holds: OPS-5, PRV-7
#[test]
fn the_envelope_of_a_later_format_is_read_and_nothing_more() {
    let withdrawal = envelope("accepted/withdrawal.json");
    assert_eq!(withdrawal.format().to_string(), "regn-statement-v999");
    assert_eq!(withdrawal.record, Some(record()));
    assert_eq!(withdrawal.speaker, Some(key("a1")));
    assert_eq!(withdrawal.of, Some(id("contribution-0000000000000003")));
    assert_eq!(withdrawal.replaces, None);
    let replacement = envelope("accepted/replacement.json");
    assert_eq!(
        replacement.replaces,
        Some(id("contribution-0000000000000003"))
    );
    assert_eq!(replacement.of, None);
    let bare = envelope("accepted/bare.json");
    assert_eq!(
        (bare.record, bare.speaker, bare.replaces, bare.of),
        (None, None, None, None)
    );
}

/// The rows of the fields, in the order of the table of RFC 002, section 7.11. Written out
/// here, so that what is expected of a pair is not taken from the code under test.
const ROWS: [&str; 17] = [
    "bad-format",
    "unknown-kind",
    "bad-statement-id",
    "bad-public-key",
    "names-what-prikk-knows",
    "neither-root-nor-successor",
    "missing-key",
    "unknown-key",
    "bad-maintainers",
    "bad-text",
    "bad-link",
    "bad-links",
    "bad-subject",
    "bad-work",
    "bad-period",
    "bad-patch-id",
    "bad-evidence",
];

/// A change to a file that follows the form.
#[derive(Clone)]
enum Change {
    /// The key is taken out.
    Without(&'static str),
    /// The key gets this value.
    Is(&'static str, String),
    /// The list of this key gets these members at its end.
    More(&'static str, Vec<String>),
}

/// A file as its keys and their values, each a text of JSON or the members of a list.
type File = Vec<(&'static str, Result<String, Vec<String>>)>;

fn quoted(text: &str) -> String {
    format!("\"{text}\"")
}

/// Says whether both changes can stand in one file: neither takes away or replaces what the
/// other put there.
fn can_stand_together(one: &[Change], two: &[Change]) -> bool {
    let key = |change: &Change| match change {
        Change::Without(key) | Change::Is(key, _) | Change::More(key, _) => *key,
    };
    one.iter().all(|one| {
        two.iter().all(|two| {
            key(one) != key(two) || matches!((one, two), (Change::More(..), Change::More(..)))
        })
    })
}

fn changed(file: &File, changes: &[Change]) -> String {
    let mut file = file.clone();
    for change in changes {
        match change {
            Change::Without(key) => file.retain(|(held, _)| held != key),
            Change::Is(key, value) => {
                file.retain(|(held, _)| held != key);
                file.push((key, Ok(value.clone())));
            }
            Change::More(key, members) => {
                if !file.iter().any(|(held, _)| held == key) {
                    file.push((key, Err(Vec::new())));
                }
                for (held, value) in &mut file {
                    if let (true, Err(list)) = (held == key, value) {
                        list.extend(members.iter().cloned());
                    }
                }
            }
        }
    }
    let members: Vec<String> = file
        .iter()
        .map(|(key, value)| match value {
            Ok(value) => format!("\"{key}\": {value}"),
            Err(list) => format!("\"{key}\": [{}]", list.join(", ")),
        })
        .collect();
    format!("{{{}}}\n", members.join(", "))
}

fn id_of(text: &str) -> String {
    match read_file("a.json", text.as_bytes()) {
        Ok(_) => "accepted".to_owned(),
        Err(refusal) => refusal.id().to_string(),
    }
}

/// The ways to break each row in a file of one kind: for each row, one way at least.
fn ways(kind: &str) -> Vec<(&'static str, Vec<Change>)> {
    use Change::{Is, More, Without};
    let x = || quoted("x");
    let mut ways = vec![
        ("bad-format", vec![Is("format", x())]),
        ("unknown-kind", vec![Is("kind", x())]),
        ("bad-statement-id", vec![Is("record", x())]),
        ("bad-statement-id", vec![Is("replaces", x())]),
        ("bad-public-key", vec![Is("speaker", x())]),
        ("names-what-prikk-knows", vec![Is("signature", x())]),
        ("unknown-key", vec![Is("extra", x())]),
        ("bad-text", vec![Is("about", quoted(""))]),
    ];
    if kind == "project" {
        ways.extend([
            ("neither-root-nor-successor", vec![Without("replaces")]),
            ("neither-root-nor-successor", vec![Without("record")]),
            ("missing-key", vec![Without("name")]),
            ("missing-key", vec![Without("maintainers")]),
            ("bad-public-key", vec![More("maintainers", vec![x()])]),
            (
                "bad-maintainers",
                vec![More("maintainers", vec![quoted(&"b2".repeat(32))])],
            ),
            ("bad-link", vec![More("links", vec![x()])]),
            (
                "bad-links",
                vec![More("links", vec![quoted("https://a"); 5])],
            ),
        ]);
    } else {
        let key_of = |key: &str| format!("{{\"is\": \"key\", \"public_key\": \"{key}\"}}");
        let pointer = |form: &str, key: &str| format!("{{\"is\": \"{form}\", \"{key}\": \"x\"}}");
        ways.extend([
            ("missing-key", vec![Without("work")]),
            ("missing-key", vec![Without("subject")]),
            ("bad-public-key", vec![Is("subject", key_of("x"))]),
            ("bad-subject", vec![Is("subject", x())]),
            ("bad-work", vec![Is("work", quoted("X"))]),
            ("bad-period", vec![Is("period", x())]),
            (
                "bad-link",
                vec![More("evidence", vec![pointer("link", "to")])],
            ),
            (
                "bad-patch-id",
                vec![More("evidence", vec![pointer("patch", "patch_id")])],
            ),
            ("bad-evidence", vec![More("evidence", vec![x()])]),
        ]);
    }
    ways
}

fn good_file(kind: &str) -> File {
    let text = |key: &'static str, value: &str| (key, Ok(quoted(value)));
    let mut file = vec![
        text("format", "regn-statement-v0"),
        text("kind", kind),
        text("record", &record().to_string()),
        text("speaker", &"a1".repeat(32)),
    ];
    if kind == "project" {
        file.extend([
            text("replaces", &record().to_string()),
            text("name", "n"),
            ("maintainers", Err(vec![quoted(&"b2".repeat(32))])),
        ]);
    } else {
        file.extend([
            ("subject", Ok("{\"is\": \"speaker\"}".to_owned())),
            text("work", "code"),
        ]);
    }
    file
}

// holds: SEC-4
#[test]
fn of_two_broken_rows_the_file_gets_the_one_that_stands_first() {
    let mut pinned = BTreeSet::new();
    for kind in ["project", "contribution"] {
        let good = good_file(kind);
        assert_eq!(id_of(&changed(&good, &[])), "accepted");
        let ways = ways(kind);
        // Each way breaks its own row: without that, a pair could pass for the wrong reason.
        for (row, changes) in &ways {
            assert_eq!(id_of(&changed(&good, changes)), *row, "{kind}: {row} alone");
        }
        let rank = |row: &str| ROWS.iter().position(|&known| known == row).unwrap();
        for (one, first) in &ways {
            for (two, second) in &ways {
                if rank(one) < rank(two) && can_stand_together(first, second) {
                    let both: Vec<Change> = first.iter().chain(second).cloned().collect();
                    let text = changed(&good, &both);
                    assert_eq!(id_of(&text), *one, "{one} before {two}: {text}");
                    pinned.insert((rank(one), rank(two)));
                }
            }
        }
    }
    // The rows of a `project` statement alone and those of a contribution alone break no one
    // file together. Every other pair was made.
    let project = ["neither-root-nor-successor", "bad-maintainers", "bad-links"];
    let contribution = [
        "bad-subject",
        "bad-work",
        "bad-period",
        "bad-patch-id",
        "bad-evidence",
    ];
    for (at, one) in ROWS.iter().enumerate() {
        for (after, two) in ROWS.iter().enumerate().skip(at + 1) {
            let apart = (project.contains(one) && contribution.contains(two))
                || (contribution.contains(one) && project.contains(two));
            assert_eq!(pinned.contains(&(at, after)), !apart, "{one} and {two}");
        }
    }
}

// holds: SEC-4
#[test]
fn an_object_where_a_text_or_a_list_belongs_has_the_id_of_its_field() {
    use Change::Is;
    let object = "{\"x\": \"y\"}";
    let value = || object.to_owned();
    let listed = || format!("[{object}]");
    let subject = |is: &str| format!("{{\"is\": {is}, \"public_key\": {object}}}");
    let pointer = |is: &str, key: &str| format!("[{{\"is\": \"{is}\", \"{key}\": {object}}}]");
    let both = [
        ("format", value(), "bad-format"),
        ("kind", value(), "unknown-kind"),
        ("record", value(), "bad-statement-id"),
        ("speaker", value(), "bad-public-key"),
        ("replaces", value(), "bad-statement-id"),
        ("about", value(), "bad-text"),
    ];
    let project = [
        ("name", value(), "bad-text"),
        ("maintainers", value(), "bad-maintainers"),
        ("maintainers", listed(), "bad-public-key"),
        ("links", value(), "bad-links"),
        ("links", listed(), "bad-link"),
    ];
    let contribution = [
        ("work", value(), "bad-work"),
        ("period", value(), "bad-period"),
        ("subject", listed(), "bad-subject"),
        ("subject", subject(object), "bad-subject"),
        ("subject", subject("\"key\""), "bad-public-key"),
        ("evidence", value(), "bad-evidence"),
        ("evidence", format!("[{}]", listed()), "bad-evidence"),
        ("evidence", pointer("patch", "patch_id"), "bad-patch-id"),
        ("evidence", pointer("link", "to"), "bad-link"),
    ];
    for (kind, own) in [("project", &project[..]), ("contribution", &contribution)] {
        for (key, value, id) in both.iter().chain(own) {
            let text = changed(&good_file(kind), &[Is(key, value.clone())]);
            assert_eq!(id_of(&text), *id, "{text}");
        }
    }
    // A withdrawal has one key of its own.
    let mut withdrawal = good_file("contribution");
    withdrawal.retain(|(key, _)| !["subject", "work"].contains(key));
    withdrawal[1].1 = Ok(quoted("withdrawal"));
    withdrawal.push(("of", Ok(value())));
    let text = changed(&withdrawal, &[]);
    assert_eq!(id_of(&text), "bad-statement-id", "{text}");
}

/// A generator of numbers from a fixed start, so that a failure can be run again.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }
}

// holds: SEC-4
#[test]
fn no_cut_and_no_change_of_a_file_stops_the_reader() {
    let cases = all_cases();
    let accepted: Vec<&Case> = cases
        .iter()
        .filter(|case| case.path.contains("/accepted/"))
        .collect();
    for case in &accepted {
        for length in 0..case.bytes.len() {
            let _ = read_file(&case.name, &case.bytes[..length]);
        }
    }
    let pieces: [&[u8]; 16] = [
        b"{",
        b"}",
        b"[",
        b"]",
        b"\"",
        b":",
        b",",
        b"\\",
        b" ",
        b"\n",
        b"5",
        b"u",
        b"\xff",
        b"\xe2\x80\xae",
        b"\"id\":\"",
        b"{\"a\":",
    ];
    let mut numbers = Numbers(0x9E37_79B9_7F4A_7C15);
    for _ in 0..30_000 {
        let case = accepted[numbers.below(accepted.len())];
        let mut bytes = case.bytes.clone();
        for _ in 0..=numbers.below(6) {
            let at = numbers.below(bytes.len() + 1);
            let until = (at + numbers.below(8)).min(bytes.len());
            let piece = pieces[numbers.below(pieces.len())];
            match numbers.below(4) {
                0 => drop(bytes.splice(at..at, piece.iter().copied())),
                1 => drop(bytes.splice(at..until, piece.iter().copied())),
                2 => drop(bytes.drain(at..until)),
                _ => {
                    let copy = bytes[at..until].to_vec();
                    drop(bytes.splice(at..at, copy));
                }
            }
        }
        let _ = read_file(&case.name, &bytes);
    }
}
