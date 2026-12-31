//! Tests of the writer and of the names of files (RFC 002, sections 6.2, 7.2, 7.3, 7.12 and
//! 12).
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

use regn_model::{
    About, Contribution, Evidence, KindOfStatement, KindOfWork, Link, Links, Maintainers, Name,
    PatchId, Period, Pointer, Project, PublicKey, RecordId, Shape, Statement, StatementId, Subject,
    Withdrawal,
};
use regn_record::{Accepted, FileName, RefusalId, read_file, write_statement};

/// A generator of numbers from a fixed start, so that a failure can be run again.
struct Numbers(u64);

impl Numbers {
    fn new() -> Self {
        Self(0x9E37_79B9_7F4A_7C15)
    }

    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }

    fn yes(&mut self) -> bool {
        self.below(2) == 0
    }

    /// A text of 1 to `most` bytes, of characters that a string may hold and that a writer
    /// could get wrong.
    fn text(&mut self, most: usize) -> String {
        const PIECES: [char; 20] = [
            'a',
            'Z',
            '7',
            ' ',
            '"',
            '\\',
            '/',
            '\'',
            '{',
            '}',
            '[',
            ':',
            ',',
            'é',
            '漢',
            '\u{1F600}',
            '\u{200B}',
            '\u{200D}',
            '\u{FE0F}',
            '\u{00AD}',
        ];
        // Short most of the time, and at its bound now and then.
        let wanted = match self.below(8) {
            0 => most,
            _ => 1 + self.below(24.min(most)),
        };
        let mut text = String::new();
        loop {
            let piece = PIECES[self.below(PIECES.len())];
            if text.len() + piece.len_utf8() > wanted {
                break;
            }
            text.push(piece);
        }
        if text.is_empty() {
            text.push('x');
        }
        text
    }

    fn hex(&mut self) -> String {
        (0..64)
            .map(|_| char::from_digit(self.below(16) as u32, 16).unwrap())
            .collect()
    }

    fn key(&mut self) -> PublicKey {
        PublicKey::new(&self.hex()).unwrap()
    }

    fn id(&mut self) -> StatementId {
        let name = format!("contribution-{:016x}", self.below(1 << 30));
        StatementId::new(&format!("{}/{name}", self.hex())).unwrap()
    }

    fn record(&mut self) -> RecordId {
        RecordId::new(&self.id().to_string()).unwrap()
    }

    fn link(&mut self) -> Link {
        const PIECES: [char; 8] = ['a', '.', '/', '?', '"', '\\', '%', '~'];
        let rest: String = (0..1 + self.below(40))
            .map(|_| PIECES[self.below(PIECES.len())])
            .collect();
        Link::new(&format!("https://{rest}")).unwrap()
    }

    fn about(&mut self) -> Option<About> {
        self.yes()
            .then(|| About::new(&self.text(About::MOST_BYTES)).unwrap())
    }

    fn statement(&mut self) -> Statement {
        match self.below(3) {
            0 => self.project(),
            1 => self.contribution(),
            _ => Statement::Withdrawal(Withdrawal {
                record: self.record(),
                speaker: self.key(),
                of: self.id(),
            }),
        }
    }

    fn project(&mut self) -> Statement {
        let shape = if self.yes() {
            Shape::Root
        } else {
            Shape::Successor {
                record: self.record(),
                replaces: self.id(),
            }
        };
        let maintainers = (0..1 + self.below(8)).map(|_| self.key()).collect();
        let links = (0..self.below(5)).map(|_| self.link()).collect();
        Statement::Project(Project {
            speaker: self.key(),
            shape,
            name: Name::new(&self.text(Name::MOST_BYTES)).unwrap(),
            maintainers: Maintainers::new(maintainers).unwrap(),
            about: self.about(),
            links: Links::new(links).unwrap(),
        })
    }

    fn contribution(&mut self) -> Statement {
        let subject = match self.below(3) {
            0 => Subject::Speaker,
            1 => Subject::Unnamed,
            _ => Subject::Key(self.key()),
        };
        let pointers = (0..self.below(Evidence::MOST + 1))
            .map(|_| {
                if self.yes() {
                    Pointer::Patch(PatchId::new(&self.hex()).unwrap())
                } else {
                    Pointer::Link(self.link())
                }
            })
            .collect();
        let period = ["2027", "2027-02", "2027-01/2027-03"][self.below(3)];
        Statement::Contribution(Contribution {
            record: self.record(),
            speaker: self.key(),
            replaces: self.yes().then(|| self.id()),
            subject,
            work: KindOfWork::new(["code", "review", "gardening-2"][self.below(3)]).unwrap(),
            about: self.about(),
            period: self.yes().then(|| Period::new(period).unwrap()),
            evidence: Evidence::new(pointers).unwrap(),
        })
    }
}

// holds: CAP-3
#[test]
fn what_is_written_is_accepted_and_is_the_same_statement() {
    let mut numbers = Numbers::new();
    for _ in 0..3_000 {
        let statement = numbers.statement();
        let text = write_statement(&statement).unwrap();
        assert_eq!(
            read_file("a.json", text.as_bytes()),
            Ok(Accepted::Statement(statement)),
            "{text}"
        );
    }
}

/// A character that stands in a string of a text.
struct Written {
    /// Where it is written.
    at: usize,
    /// How many bytes it takes there.
    length: usize,
    /// Which it is.
    character: char,
    /// Whether the string is a key.
    in_a_key: bool,
}

/// The characters of the strings of a text.
fn characters_of_strings(text: &str) -> Vec<Written> {
    let mut held: Vec<Written> = Vec::new();
    let written = |at, length, character| Written {
        at,
        length,
        character,
        in_a_key: false,
    };
    // Whether a string is open, and where its characters begin in `held`.
    let mut inside = false;
    let mut opened = 0;
    let mut characters = text.char_indices();
    while let Some((at, character)) = characters.next() {
        match character {
            '"' => {
                // A colon follows a key, and nothing else.
                if inside && text[at + 1..].starts_with(':') {
                    held[opened..]
                        .iter_mut()
                        .for_each(|one| one.in_a_key = true);
                }
                inside = !inside;
                opened = held.len();
            }
            '\\' if inside => {
                let (_, escaped) = characters.next().unwrap();
                held.push(written(at, 2, escaped));
            }
            _ if inside => held.push(written(at, character.len_utf8(), character)),
            _ => {}
        }
    }
    held
}

/// Every other spelling of a character that JSON has in a string.
fn other_spellings(character: char) -> Vec<String> {
    let units = |digits: fn(u16) -> String| -> String {
        character
            .encode_utf16(&mut [0; 2])
            .iter()
            .map(|&unit| format!("\\u{}", digits(unit)))
            .collect()
    };
    let mut spellings = vec![
        units(|unit| format!("{unit:04x}")),
        units(|unit| format!("{unit:04X}")),
    ];
    if character == '/' {
        spellings.push("\\/".to_owned());
    }
    spellings
}

// holds: SEC-4
#[test]
fn a_text_has_one_spelling() {
    let mut numbers = Numbers::new();
    for _ in 0..150 {
        let text = write_statement(&numbers.statement()).unwrap();
        assert!(read_file("a.json", text.as_bytes()).is_ok(), "{text}");
        // Each character once in a key and once in a value, where it first stands.
        let mut tried = BTreeSet::new();
        for written in characters_of_strings(&text) {
            if !tried.insert((written.in_a_key, written.character)) {
                continue;
            }
            // In a key the row on keys stands above the row on escapes.
            let id = if written.in_a_key {
                RefusalId::BadKey
            } else {
                RefusalId::BadEscape
            };
            for spelling in other_spellings(written.character) {
                let (before, after) = (&text[..written.at], &text[written.at + written.length..]);
                let other = format!("{before}{spelling}{after}");
                let refusal = read_file("a.json", other.as_bytes()).map_err(|refusal| refusal.id());
                assert_eq!(refusal, Err(id), "{other}");
            }
        }
    }
}

fn key(pair: &str) -> PublicKey {
    PublicKey::new(&pair.repeat(32)).unwrap()
}

fn id(name: &str) -> StatementId {
    StatementId::new(&format!("{}/{name}", "d4".repeat(32))).unwrap()
}

fn record() -> RecordId {
    RecordId::new(&id("project-0000000000000001").to_string()).unwrap()
}

// holds: CAP-3
#[test]
fn the_layout_of_each_kind_is_the_one_of_the_rfc() {
    let a1 = "a1".repeat(32);
    let b2 = "b2".repeat(32);
    let c3 = "c3".repeat(32);
    let d4 = "d4".repeat(32);

    let project = Statement::Project(Project {
        speaker: key("a1"),
        shape: Shape::Successor {
            record: record(),
            replaces: id("project-0000000000000002"),
        },
        name: Name::new("A \"name\"").unwrap(),
        maintainers: Maintainers::new(vec![key("b2"), key("a1")]).unwrap(),
        about: Some(About::new("a\\b").unwrap()),
        links: Links::new(vec![Link::new("https://example.org").unwrap()]).unwrap(),
    });
    assert_eq!(
        write_statement(&project).unwrap(),
        format!(
            r#"{{
  "format": "regn-statement-v0",
  "kind": "project",
  "record": "{d4}/project-0000000000000001",
  "speaker": "{a1}",
  "replaces": "{d4}/project-0000000000000002",
  "name": "A \"name\"",
  "maintainers": [
    "{b2}",
    "{a1}"
  ],
  "about": "a\\b",
  "links": [
    "https://example.org"
  ]
}}
"#
        )
    );

    let contribution = Statement::Contribution(Contribution {
        record: record(),
        speaker: key("a1"),
        replaces: Some(id("contribution-0000000000000003")),
        subject: Subject::Key(key("b2")),
        work: KindOfWork::new("review").unwrap(),
        about: Some(About::new("The storage design.").unwrap()),
        period: Some(Period::new("2027-02").unwrap()),
        evidence: Evidence::new(vec![
            Pointer::Patch(PatchId::new(&c3).unwrap()),
            Pointer::Link(Link::new("https://example.org/x").unwrap()),
        ])
        .unwrap(),
    });
    assert_eq!(
        write_statement(&contribution).unwrap(),
        format!(
            r#"{{
  "format": "regn-statement-v0",
  "kind": "contribution",
  "record": "{d4}/project-0000000000000001",
  "speaker": "{a1}",
  "replaces": "{d4}/contribution-0000000000000003",
  "subject": {{
    "is": "key",
    "public_key": "{b2}"
  }},
  "work": "review",
  "about": "The storage design.",
  "period": "2027-02",
  "evidence": [
    {{
      "is": "patch",
      "patch_id": "{c3}"
    }},
    {{
      "is": "link",
      "to": "https://example.org/x"
    }}
  ]
}}
"#
        )
    );

    let withdrawal = Statement::Withdrawal(Withdrawal {
        record: record(),
        speaker: key("a1"),
        of: id("contribution-0000000000000003"),
    });
    assert_eq!(
        write_statement(&withdrawal).unwrap(),
        format!(
            r#"{{
  "format": "regn-statement-v0",
  "kind": "withdrawal",
  "record": "{d4}/project-0000000000000001",
  "speaker": "{a1}",
  "of": "{d4}/contribution-0000000000000003"
}}
"#
        )
    );
}

/// A contribution with `links` links, each of 512 bytes, all but `https://` of them a `"`.
fn with_long_links(links: usize) -> Statement {
    let link = Link::new(&format!("https://{}", "\"".repeat(504))).unwrap();
    Statement::Contribution(Contribution {
        record: record(),
        speaker: key("a1"),
        replaces: None,
        subject: Subject::Speaker,
        work: KindOfWork::new("code").unwrap(),
        about: None,
        period: None,
        evidence: Evidence::new(vec![Pointer::Link(link); links]).unwrap(),
    })
}

// holds: CAP-3
#[test]
fn what_would_be_too_large_is_not_written() {
    assert_eq!(
        write_statement(&with_long_links(16)),
        Err(RefusalId::TooLarge)
    );
    let below = with_long_links(15);
    let text = write_statement(&below).unwrap();
    assert_eq!(
        read_file("a.json", text.as_bytes()),
        Ok(Accepted::Statement(below))
    );
}

// holds: CAP-3
#[test]
fn a_contribution_that_names_its_speaker_as_a_key_is_not_written() {
    let Statement::Contribution(mut contribution) = with_long_links(0) else {
        panic!("a contribution");
    };
    contribution.subject = Subject::Key(key("a1"));
    assert_eq!(
        write_statement(&Statement::Contribution(contribution)),
        Err(RefusalId::BadSubject)
    );
}

// holds: CAP-3
#[test]
fn a_name_has_sixteen_digits_and_does_not_come_twice() {
    for kind in [
        KindOfStatement::Project,
        KindOfStatement::Contribution,
        KindOfStatement::Withdrawal,
    ] {
        let mut names = BTreeSet::new();
        for _ in 0..1_000 {
            let name = FileName::random(kind).to_string();
            let digits = name
                .strip_prefix(&format!("{kind}-"))
                .and_then(|rest| rest.strip_suffix(".json"))
                .unwrap();
            assert_eq!(digits.len(), 16, "{name}");
            assert!(
                digits
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
                "{name}"
            );
            assert_eq!(FileName::new(&name).unwrap().as_str(), name);
            assert!(names.insert(name), "a name came twice");
        }
    }
}

// holds: SEC-4
#[test]
fn a_name_that_the_format_does_not_permit_is_no_name() {
    for text in [
        "a/b.json",
        "../a.json",
        "A.json",
        "a.txt",
        ".json",
        "a",
        "",
        "a.json/",
    ] {
        assert_eq!(FileName::new(text), None, "{text}");
    }
    assert!(FileName::new(&format!("{}.json", "a".repeat(64))).is_some());
    assert!(FileName::new(&format!("{}.json", "a".repeat(65))).is_none());
}
