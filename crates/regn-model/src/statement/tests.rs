//! Tests of the statements and of the envelope.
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

use super::{
    Contribution, Envelope, Evidence, Format, KindOfStatement, Links, Maintainers, Pointer,
    Project, Shape, Statement, Subject, Withdrawal,
};
use crate::{KindOfWork, Link, Name, PatchId, PublicKey, RecordId, StatementId};

/// The key whose 32 bytes are all `byte`.
fn key(byte: u8) -> PublicKey {
    PublicKey::new(&format!("{byte:02x}").repeat(32)).unwrap()
}

/// A statement id of the patch whose 32 bytes are all `byte`.
fn id(byte: u8, name: &str) -> StatementId {
    StatementId::new(&format!("{}/{name}", format!("{byte:02x}").repeat(32))).unwrap()
}

/// The record whose root the patch of all `byte` created.
fn record(byte: u8) -> RecordId {
    RecordId::new(&id(byte, "project-root").to_string()).unwrap()
}

/// A root that names one key.
fn a_root() -> Project {
    Project {
        speaker: key(0xa1),
        shape: Shape::Root,
        name: Name::new("Example project").unwrap(),
        maintainers: Maintainers::new(vec![key(1)]).unwrap(),
        about: None,
        links: Links::default(),
    }
}

// holds: CAP-1
#[test]
fn the_name_of_a_format_is_the_fixed_word_and_digits() {
    for text in [
        "regn-statement-v0",
        "regn-statement-v1",
        "regn-statement-v999",
        "regn-statement-v00",
        "regn-statement-v18446744073709551616",
    ] {
        assert_eq!(Format::new(text).unwrap().to_string(), text);
    }
    assert_eq!(Format::v0(), Format::new("regn-statement-v0").unwrap());
    assert_ne!(Format::v0(), Format::new("regn-statement-v00").unwrap());
    assert_ne!(Format::v0(), Format::new("regn-statement-v1").unwrap());
    for text in [
        "",
        "regn-statement-v",
        "regn-statement-v1a",
        "regn-statement-va",
        "regn-statement-v-1",
        "regn-statement-v+1",
        "regn-statement-v1 ",
        " regn-statement-v1",
        "Regn-statement-v1",
        "regn-statement-V1",
        "regn-statement-1",
        "regn-statement-v1.0",
        "regn-statement-v\u{0661}",
        "regn-statement-v1\n",
        "regn-check-files-v0",
    ] {
        assert!(Format::new(text).is_none(), "{text:?}");
    }
}

// holds: CAP-1
#[test]
fn the_format_defines_three_kinds_of_statement() {
    for (kind, word) in [
        (KindOfStatement::Project, "project"),
        (KindOfStatement::Contribution, "contribution"),
        (KindOfStatement::Withdrawal, "withdrawal"),
    ] {
        assert_eq!(kind.word(), word);
        assert_eq!(kind.to_string(), word);
        assert_eq!(KindOfStatement::new(word), Some(kind));
    }
    for word in [
        "",
        "Project",
        "projects",
        "actor",
        "binding",
        "acceptance",
        "project ",
        "withdraw",
    ] {
        assert_eq!(KindOfStatement::new(word), None, "{word:?}");
    }
}

// holds: CAP-1
#[test]
fn the_maintainers_are_one_to_eight_keys_and_none_twice() {
    let one = Maintainers::new(vec![key(1)]).unwrap();
    assert_eq!(one.keys(), [key(1)]);
    let eight: Vec<PublicKey> = (1..=8).map(key).collect();
    assert_eq!(
        Maintainers::new(eight.clone()).unwrap().keys(),
        eight.as_slice()
    );
    assert!(Maintainers::new(Vec::new()).is_none());
    assert!(Maintainers::new((1..=9).map(key).collect()).is_none());
    assert!(Maintainers::new(vec![key(1), key(1)]).is_none());
    assert!(Maintainers::new(vec![key(1), key(2), key(1)]).is_none());
    assert!(Maintainers::new(vec![key(3), key(2), key(1), key(2)]).is_none());
    // The order given is kept, and is no order of the bytes.
    let given = vec![key(7), key(2), key(9)];
    assert_eq!(
        Maintainers::new(given.clone()).unwrap().keys(),
        given.as_slice()
    );
}

// holds: SEC-13
#[test]
fn the_maintainers_hold_exactly_their_keys() {
    let maintainers = Maintainers::new(vec![key(7), key(2)]).unwrap();
    assert!(maintainers.holds(key(7)));
    assert!(maintainers.holds(key(2)));
    assert!(!maintainers.holds(key(1)));
    assert!(!maintainers.holds(key(0x72)));
}

// holds: CAP-1
#[test]
fn a_statement_holds_at_most_four_links_and_sixteen_pointers() {
    let link = Link::new("https://example.org/").unwrap();
    assert!(Links::default().links().is_empty());
    assert!(Links::new(Vec::new()).unwrap().links().is_empty());
    assert_eq!(Links::new(vec![link.clone(); 4]).unwrap().links().len(), 4);
    assert!(Links::new(vec![link.clone(); 5]).is_none());
    let patch = Pointer::Patch(PatchId::new(&"5f".repeat(32)).unwrap());
    assert!(Evidence::default().pointers().is_empty());
    assert_eq!(
        Evidence::new(vec![patch.clone(); 16])
            .unwrap()
            .pointers()
            .len(),
        16
    );
    assert!(Evidence::new(vec![patch.clone(); 17]).is_none());
    // A patch and a link stand each at its place.
    let mixed = vec![
        Pointer::Link(link.clone()),
        patch.clone(),
        Pointer::Link(link),
    ];
    assert_eq!(
        Evidence::new(mixed.clone()).unwrap().pointers(),
        mixed.as_slice()
    );
}

// holds: SEC-12
#[test]
fn every_statement_but_a_root_names_its_record() {
    let root = Statement::Project(a_root());
    assert_eq!(root.kind(), KindOfStatement::Project);
    assert_eq!(root.speaker(), key(0xa1));
    assert_eq!(root.record(), None);

    let successor = Statement::Project(Project {
        shape: Shape::Successor {
            record: record(1),
            replaces: id(1, "project-root"),
        },
        ..a_root()
    });
    assert_eq!(successor.kind(), KindOfStatement::Project);
    assert_eq!(successor.record(), Some(&record(1)));

    let contribution = Statement::Contribution(Contribution {
        record: record(2),
        speaker: key(0xa2),
        replaces: None,
        subject: Subject::Key(key(0xa3)),
        work: KindOfWork::new("review").unwrap(),
        about: None,
        period: None,
        evidence: Evidence::default(),
    });
    assert_eq!(contribution.kind(), KindOfStatement::Contribution);
    assert_eq!(contribution.speaker(), key(0xa2));
    assert_eq!(contribution.record(), Some(&record(2)));

    let withdrawal = Statement::Withdrawal(Withdrawal {
        record: record(3),
        speaker: key(0xa4),
        of: id(9, "contribution-1"),
    });
    assert_eq!(withdrawal.kind(), KindOfStatement::Withdrawal);
    assert_eq!(withdrawal.speaker(), key(0xa4));
    assert_eq!(withdrawal.record(), Some(&record(3)));
}

// holds: CAP-1
#[test]
fn the_speakers_own_key_as_a_subject_is_told_apart() {
    let about = |subject| Contribution {
        record: record(2),
        speaker: key(0xa2),
        replaces: None,
        subject,
        work: KindOfWork::new("review").unwrap(),
        about: None,
        period: None,
        evidence: Evidence::default(),
    };
    assert!(about(Subject::Key(key(0xa2))).names_its_speaker_as_a_key());
    assert!(!about(Subject::Key(key(0xa3))).names_its_speaker_as_a_key());
    assert!(!about(Subject::Speaker).names_its_speaker_as_a_key());
    assert!(!about(Subject::Unnamed).names_its_speaker_as_a_key());
    // A reader asks the subject, before it has a whole contribution.
    assert!(Subject::Key(key(0xa2)).is_given_as_the_key_of(key(0xa2)));
    assert!(!Subject::Key(key(0xa2)).is_given_as_the_key_of(key(0xa3)));
    assert!(!Subject::Speaker.is_given_as_the_key_of(key(0xa2)));
    assert!(!Subject::Unnamed.is_given_as_the_key_of(key(0xa2)));
}

// holds: CAP-1
#[test]
fn an_envelope_holds_a_format_a_kind_and_what_the_file_has() {
    let format = Format::new("regn-statement-v999").unwrap();
    let mut envelope = Envelope::new(format.clone(), "withdrawal").unwrap();
    assert_eq!(envelope.format(), &format);
    assert_eq!(envelope.kind(), "withdrawal");
    assert_eq!(
        (
            &envelope.record,
            &envelope.speaker,
            &envelope.replaces,
            &envelope.of
        ),
        (&None, &None, &None, &None)
    );
    envelope.of = Some(id(9, "contribution-1"));
    envelope.record = Some(record(1));
    assert_eq!(envelope.of, Some(id(9, "contribution-1")));
    assert_eq!(envelope.replaces, None);
    // A later format may define a kind that this regn does not know: it is kept as a text.
    assert_eq!(
        Envelope::new(format.clone(), "acceptance").unwrap().kind(),
        "acceptance"
    );
    assert_eq!(Envelope::new(format.clone(), "").unwrap().kind(), "");
    assert_eq!(
        Envelope::new(format.clone(), "雨 \u{200D}").unwrap().kind(),
        "雨 \u{200D}"
    );
    // But it holds no character that no string of a statement file may hold.
    assert!(Envelope::new(format.clone(), "with\u{202E}drawal").is_none());
    assert!(Envelope::new(format, "withdrawal\n").is_none());
}

// holds: SEC-13
#[test]
fn an_envelope_of_the_kind_project_says_its_shape() {
    let format = Format::new("regn-statement-v999").unwrap();
    let project = || Envelope::new(format.clone(), "project").unwrap();
    // Neither key: a root.
    assert_eq!(project().shape_of_a_project(), Some(Shape::Root));
    // Both keys: a successor, with exactly what the envelope has.
    let mut successor = project();
    successor.record = Some(record(1));
    successor.replaces = Some(id(2, "project-1"));
    assert_eq!(
        successor.shape_of_a_project(),
        Some(Shape::Successor {
            record: record(1),
            replaces: id(2, "project-1")
        })
    );
    // One of the two: no shape.
    let mut only_the_record = project();
    only_the_record.record = Some(record(1));
    assert_eq!(only_the_record.shape_of_a_project(), None);
    let mut only_replaces = project();
    only_replaces.replaces = Some(id(2, "project-1"));
    assert_eq!(only_replaces.shape_of_a_project(), None);
    // The speaker and `of` say nothing of the shape.
    let mut with_more = project();
    with_more.speaker = Some(key(7));
    with_more.of = Some(id(9, "contribution-1"));
    assert_eq!(with_more.shape_of_a_project(), Some(Shape::Root));
    // Another kind has no shape of a `project` statement, whatever keys it has.
    for kind in ["contribution", "withdrawal", "Project", "project ", ""] {
        let mut other = Envelope::new(format.clone(), kind).unwrap();
        assert_eq!(other.shape_of_a_project(), None, "{kind:?}");
        other.record = Some(record(1));
        other.replaces = Some(id(2, "project-1"));
        assert_eq!(other.shape_of_a_project(), None, "{kind:?}");
    }
}
