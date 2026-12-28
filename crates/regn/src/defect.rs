//! A defect of regn never looks like an answer (RFC 001, section 7.4).
//!
//! A panic in shipped code is a defect of regn. It must not look like a result, and it must
//! not print what Rust prints: that message can hold a piece of the input, and a path of the
//! machine that built the program.
//!
//! So everything that the program does runs inside [`guarded`]. A panic there ends with one
//! fixed message and the exit code [`exit::DOES_NOT_HOLD`].
//!
//! What the catch cannot see: a stack that overflows, memory that runs out, and a panic while
//! another panic unwinds end the program by a signal, and a panic in a second thread does not
//! reach it. This version starts no thread.

use std::cell::Cell;
use std::io::Write;
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};

use crate::exit;

#[cfg(test)]
mod tests;

/// Where a defect is reported: the page for issues of the repository.
const REPORTS: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/issues");

thread_local! {
    /// Whether this thread is inside the catch.
    static INSIDE: Cell<bool> = const { Cell::new(false) };

    /// Where the last panic inside the catch stopped: the name of the source file without
    /// any folder, and the line.
    static PLACE: Cell<Option<(String, u32)>> = const { Cell::new(None) };
}

/// Installs the panic hook of regn. The entry of the program calls it once.
///
/// For a panic inside [`guarded`] the hook prints nothing and keeps the place. For any other
/// panic it does what was done before, so that a failing test still says why it failed.
pub(crate) fn install_hook() {
    let before = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if inside() {
            keep_place(info);
        } else {
            before(info);
        }
    }));
}

/// Runs `run`, and turns a panic in it into the fixed message and the exit code for it.
///
/// `run` is given `err` to write to. If nothing panics, the return value is what `run`
/// returned. Otherwise the fixed message goes to `err`, and the return value is
/// [`exit::DOES_NOT_HOLD`]: a check that could not finish is never a pass.
pub(crate) fn guarded(run: impl FnOnce(&mut dyn Write) -> u8, err: &mut dyn Write) -> u8 {
    set_inside(true);
    // Sound to assert: after a panic nothing of what `run` touched is read again.
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| run(&mut *err)));
    set_inside(false);
    match outcome {
        Ok(code) => code,
        Err(payload) => {
            // The payload can hold a piece of the input. It is never shown. Dropping it could
            // run code that panics again, so it is left alone: the program ends here.
            std::mem::forget(payload);
            let place = PLACE.try_with(Cell::take).ok().flatten();
            // If this cannot be written, the exit code alone speaks.
            let _ = writeln!(err, "{}", message(place.as_ref()));
            exit::DOES_NOT_HOLD
        }
    }
}

/// The one message for a defect of regn.
///
/// No full stop follows the address, so that it can be copied as it stands.
fn message(place: Option<&(String, u32)>) -> String {
    let place = match place {
        Some((file, line)) => format!("{file}:{line}"),
        None => String::from("place unknown"),
    };
    format!(
        "regn: an internal fault ({place}). This is a defect of regn, not of your input. \
         Please report it: {REPORTS}"
    )
}

/// Says whether this thread is inside the catch. It never panics.
fn inside() -> bool {
    INSIDE.try_with(Cell::get).unwrap_or(false)
}

/// Marks this thread as inside the catch, or as outside it. It never panics.
fn set_inside(value: bool) {
    // Without the mark, the hook does what Rust did before: nothing is lost but the wording.
    let _ = INSIDE.try_with(|inside| inside.set(value));
}

/// Keeps the place of a panic: the name of the file without any folder, and the line.
fn keep_place(info: &PanicHookInfo<'_>) {
    let place = info
        .location()
        .map(|location| (file_name(location.file()).to_owned(), location.line()));
    let _ = PLACE.try_with(|kept| kept.set(place));
}

/// The last part of a path, whichever separator the compiler wrote.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}
