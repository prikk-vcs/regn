//! The exit codes of the command (requirement UX-5).
//!
//! A program that calls regn reads one of these three numbers, and no other.

/// It holds.
pub(crate) const HOLDS: u8 = 0;

/// It does not hold, or regn could not find out, or regn could not say.
pub(crate) const DOES_NOT_HOLD: u8 = 1;

/// The command was not understood.
pub(crate) const NOT_UNDERSTOOD: u8 = 2;
