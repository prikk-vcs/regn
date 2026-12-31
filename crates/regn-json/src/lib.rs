//! A reader and a writer for JSON, for the crates of regn.
//!
//! The reader turns a text into values that know their place in it. A caller says what it
//! allows: which kinds of value, which escapes, which characters, and how deep, how many and
//! how long. The reader stops at the first character at which the text breaks the syntax of
//! JSON or what the caller allowed, and names one fault and its place.
//!
//! The writer writes a value in one layout, with every character as itself or, for a text that
//! may reach a terminal, in ASCII. It writes nothing that the reader refuses for every caller. Neither goes deeper than [`Options::MOST_LEVELS`], whatever it is given.
//!
//! The crate knows JSON and nothing else: no statement, no report, no file. It reads a text
//! that is already in memory, and it depends on no other crate.
//!
//! Its design is RFC 002, sections 7.3 and 7.12.

mod number;
mod place;
mod read;
mod value;
mod write;

pub use number::Number;
pub use place::Place;
pub use read::{Fault, KindOfFault, Options, read};
pub use value::{Member, Node, Value};
pub use write::{Unwritable, write, write_in_ascii};
