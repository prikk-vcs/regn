//! The vocabulary of regn's statements as types, and the rules for the keys of a record.
//!
//! **A type that cannot hold a wrong value is the first check.** Every type of this crate is
//! built through a function that checks it, and gives back exactly the text that it was built
//! from. So a caller that holds a [`PublicKey`] holds 32 bytes, and one that holds a
//! [`Period`] holds a month from 01 to 12. Where a type has public fields, every field is of
//! a checked type, and no rule of the format ties one field to another.
//!
//! The types are the vocabulary of the format `regn-statement-v0`. A later format adds types
//! and does not change these.
//!
//! [`keys`] holds the rules K-1 to K-6 as one function over what a reader knows of a history.
//!
//! The crate has no input and no output: no file, no process, no environment and no clock.
//! It reads no JSON and writes none, and it depends on no other crate.
//!
//! Its design is RFC 002, sections 7.3 to 7.10 and 7.12.

mod hex;
mod id;
mod key;
pub mod keys;
mod period;
mod statement;
mod text;
mod work;

pub use id::{PatchId, RecordId, StatementId};
pub use key::PublicKey;
pub use period::Period;
pub use statement::{
    Contribution, Envelope, Evidence, Format, KindOfStatement, Links, Maintainers, Pointer,
    Project, Shape, Statement, Subject, Withdrawal,
};
pub use text::{About, Link, Name, TextFault, no_string_may_hold};
pub use work::KindOfWork;
