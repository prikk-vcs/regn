//! Tests of the reader and the writer over generated values and texts.
//!
//! The generator is this file's own and starts from a fixed number, so that a failure can be
//! run again.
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

use regn_json::{Member, Node, Number, Options, Place, Value, read, write};

/// The fixed number that every generated test starts from.
const START: u64 = 0x2026_1230_0002_0001;

/// How many values, and how many changed texts, each test makes.
const ROUNDS: usize = 20_000;

/// A source of numbers that gives the same numbers on every run.
struct Dice(u64);

impl Dice {
    /// Returns the next number.
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Returns a number below `bound`.
    fn below(&mut self, bound: usize) -> usize {
        (self.roll() % bound as u64) as usize
    }

    /// Returns one of `choices`.
    fn one_of<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.below(choices.len())]
    }
}

/// Characters that a reader of JSON must take care with.
const CHARACTERS: &[char] = &[
    '{',
    '}',
    '[',
    ']',
    '"',
    '\\',
    ',',
    ':',
    ' ',
    '\n',
    '\t',
    '\r',
    '/',
    'a',
    'z',
    'A',
    '_',
    '-',
    '+',
    '.',
    'e',
    'E',
    '0',
    '1',
    '9',
    'u',
    't',
    'r',
    'f',
    'n',
    'l',
    's',
    'd',
    '8',
    '3',
    '\u{0000}',
    '\u{001F}',
    '\u{007F}',
    '\u{00E9}',
    '\u{200B}',
    '\u{202E}',
    '\u{FEFF}',
    '\u{96E8}',
    '\u{1F600}',
];

/// Refuses no character.
fn none(_: char) -> bool {
    false
}

/// Refuses the characters of a list of these tests.
fn listed(character: char) -> bool {
    matches!(character, '\u{0000}'..='\u{001F}' | '\u{202E}' | '\u{FEFF}')
}

/// Ordinary JSON, with bounds that the generated values stay within.
const ORDINARY: Options = Options {
    whole_text_is_an_object: false,
    only_text_values: false,
    only_the_two_escapes: false,
    keys_of_regns_shape: false,
    refused: none,
    deepest_level: 8,
    most_members: 64,
    most_bytes: 1024,
};

/// Everything narrowed, as a statement file is read.
const STRICT: Options = Options {
    whole_text_is_an_object: true,
    only_text_values: true,
    only_the_two_escapes: true,
    keys_of_regns_shape: true,
    refused: listed,
    deepest_level: 8,
    most_members: 64,
    most_bytes: 1024,
};

/// Makes a text of up to seven characters.
fn a_text(dice: &mut Dice) -> String {
    (0..dice.below(8))
        .map(|_| dice.one_of(CHARACTERS))
        .collect()
}

/// Makes a value that stands at `level`, and opens no level beyond the eighth.
fn a_value(dice: &mut Dice, level: usize) -> Value {
    // Half of the values above the eighth level are objects and arrays, so that deep values
    // are common.
    let kinds = if level < 8 { 10 } else { 5 };
    match dice.below(kinds) {
        0 => Value::String(a_text(dice)),
        1 => Value::Number(
            Number::new(dice.one_of(&["0", "-0", "7", "-12", "1.5", "1e5", "1E-5", "12.50e+10"]))
                .unwrap(),
        ),
        2 => Value::True,
        3 => Value::False,
        4 => Value::Null,
        5..=7 => Value::Array(
            (0..dice.below(4))
                .map(|_| Node::of(a_value(dice, level + 1)))
                .collect(),
        ),
        _ => {
            let mut members: Vec<Member> = Vec::new();
            for _ in 0..dice.below(4) {
                let key = a_text(dice);
                if members.iter().all(|member| member.key != key) {
                    members.push(Member::of(&key, a_value(dice, level + 1)));
                }
            }
            Value::Object(members)
        }
    }
}

/// Returns a value without the places that a reader gave it.
fn without_places(value: Value) -> Value {
    match value {
        Value::Object(members) => Value::Object(
            members
                .into_iter()
                .map(|member| Member {
                    key: member.key,
                    key_place: Place::NONE,
                    value: Node::of(without_places(member.value.value)),
                })
                .collect(),
        ),
        Value::Array(members) => Value::Array(
            members
                .into_iter()
                .map(|member| Node::of(without_places(member.value)))
                .collect(),
        ),
        other => other,
    }
}

// holds: CAP-4
#[test]
fn what_the_writer_wrote_is_read_back_as_the_same_value() {
    let mut dice = Dice(START);
    for _ in 0..ROUNDS {
        let value = a_value(&mut dice, 0);
        let text = write(&value);
        let read_back =
            read(&text, &ORDINARY).unwrap_or_else(|fault| panic!("{fault:?} in {text:?}"));
        assert_eq!(without_places(read_back.value), value, "{text:?}");
        assert!(text.ends_with('\n') && !text.contains('\r') && !text.contains('\t'));
    }
}

// holds: SEC-4
#[test]
fn a_text_that_was_cut_off_or_changed_gives_a_value_or_a_fault() {
    let mut dice = Dice(START);
    let mut faults = 0;
    let mut values = 0;
    for _ in 0..ROUNDS {
        let mut characters: Vec<char> = write(&a_value(&mut dice, 0)).chars().collect();
        for _ in 0..=dice.below(3) {
            let at = dice.below(characters.len() + 1);
            match dice.below(4) {
                0 => characters.truncate(at),
                1 => characters.insert(at, dice.one_of(CHARACTERS)),
                2 if at < characters.len() => characters[at] = dice.one_of(CHARACTERS),
                _ if at < characters.len() => drop(characters.remove(at)),
                _ => {}
            }
        }
        let text: String = characters.into_iter().collect();
        for options in [&ORDINARY, &STRICT] {
            match read(&text, options) {
                Ok(_) => values += 1,
                Err(fault) => {
                    // A fault lies inside the text, or directly behind its end.
                    assert!(fault.place.offset <= text.len(), "{fault:?} in {text:?}");
                    assert!(
                        fault.place.line >= 1 && fault.place.column >= 1,
                        "{fault:?} in {text:?}"
                    );
                    faults += 1;
                }
            }
        }
    }
    // The changes are real: most texts are broken by them, and some are not.
    assert!(
        faults > ROUNDS && values > ROUNDS / 20,
        "{faults} faults, {values} values"
    );
}

// holds: SEC-4
#[test]
fn every_text_cut_off_at_every_length_gives_a_value_or_a_fault() {
    let mut dice = Dice(START);
    for _ in 0..200 {
        let text = write(&a_value(&mut dice, 0));
        for (at, _) in text.char_indices() {
            let cut = &text[..at];
            let _ = read(cut, &ORDINARY);
            let _ = read(cut, &STRICT);
        }
    }
}
