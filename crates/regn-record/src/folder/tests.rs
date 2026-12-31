//! Tests of the bounded reading of a file. What needs a file system is under `tests/`.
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

use std::io::{self, Read};

use super::bounded;

/// A file far larger than a statement may be, which counts what was taken from it.
struct Counted {
    /// What is left of it.
    left: usize,
    /// How many bytes were taken.
    taken: usize,
}

impl Read for Counted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = buffer.len().min(self.left);
        buffer[..count].fill(b' ');
        self.left -= count;
        self.taken += count;
        Ok(count)
    }
}

// holds: SEC-4
#[test]
fn of_a_large_file_no_more_is_read_than_shows_that_it_is_too_large() {
    let mut file = Counted {
        left: 10_000_000,
        taken: 0,
    };
    assert_eq!(bounded(&mut file).unwrap().len(), 16_385);
    assert_eq!(file.taken, 16_385);
    let mut small = Counted { left: 7, taken: 0 };
    assert_eq!(bounded(&mut small).unwrap().len(), 7);
}
