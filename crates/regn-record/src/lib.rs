//! The statement files of a working copy, read by the strict form of the format.
//!
//! [`read_folder`] reads what is at and under `.regn`. [`read_file`] reads one file from its
//! name and its bytes. Each entry gets a statement, an envelope, **exactly one refusal**, or
//! the word that it could not be read. The one refusal is the first in the order of RFC 002,
//! section 7.11. Nothing is repaired or guessed, and no refusal holds a piece of the text.
//!
//! The crate reads below the root that it is given, and nowhere else. It starts no process
//! and reads no environment. It judges no signature and reads no history.
//!
//! Its design is RFC 002, sections 7.1 to 7.4, 7.11, 7.12 and 9.

mod fields;
mod file;
mod folder;
mod refusal;

pub use file::{Accepted, read_file};
pub use folder::{Entries, Entry, Finding, Reading, read_folder};
pub use refusal::{Refusal, RefusalId};
/// The place of a refusal in the text: a line and a column, each from 1, the column in bytes.
pub use regn_json::Place;
