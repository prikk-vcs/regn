//! Tests of a kind of work.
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

use super::KindOfWork;

// holds: CAP-2
#[test]
fn the_fourteen_words_of_the_core_list_are_core() {
    // Typed here a second time, from RFC 002, section 7.7.
    let core = "code review design documentation translation testing triage support security operations community mentoring research accessibility";
    let words: Vec<&str> = core.split(' ').collect();
    assert_eq!(words.len(), 14);
    assert_eq!(KindOfWork::CORE.as_slice(), words.as_slice());
    for word in words {
        let work = KindOfWork::new(word).unwrap();
        assert!(work.is_core(), "{word}");
        assert_eq!(work.to_string(), word);
    }
}

// holds: CAP-2
#[test]
fn another_word_is_kept_and_is_not_core() {
    for word in [
        "code-review",
        "codes",
        "cod",
        "release-2",
        "3d",
        "-",
        "c",
        "reviews",
        "documentation-",
    ] {
        let work = KindOfWork::new(word).unwrap();
        assert!(!work.is_core(), "{word}");
        assert_eq!(work.to_string(), word);
    }
}

// holds: CAP-1
#[test]
fn a_kind_of_work_is_a_word_of_one_to_thirty_two_bytes() {
    assert!(KindOfWork::new(&"w".repeat(32)).is_some());
    assert!(KindOfWork::new(&"w".repeat(33)).is_none());
    for text in [
        "",
        "Code",
        "CODE",
        "code review",
        "code_review",
        "code.review",
        "code/review",
        "café",
        "code\n",
        " code",
        "コード",
    ] {
        assert!(KindOfWork::new(text).is_none(), "{text:?}");
    }
}
