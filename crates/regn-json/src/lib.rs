//! A reader and a writer for JSON, for the crates of regn.
//!
//! The reader turns a text into values that know their place in it. A caller says what it
//! allows: which kinds of value, which escapes, which characters, and how deep, how many and
//! how long. The reader stops at the first byte at which the text breaks the syntax of JSON
//! or what the caller allowed, and names one fault and its place.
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
pub use read::{Fault, Kind, Options, read};
pub use value::{Member, Node, Value};
pub use write::write;
