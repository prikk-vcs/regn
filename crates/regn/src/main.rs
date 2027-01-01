//! regn, the command.
//!
//! This version understands `write`, `check`, `--version` and `--help`. Its design is RFC 001,
//! and for `write` and `check` RFC 002.
//!
//! Everything that the program does runs inside one catch, so that a defect of regn never
//! looks like an answer: see [`defect`].

mod check;
mod cli;
mod defect;
mod exit;
mod text;
mod unseen;
mod write;

use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    defect::install_hook();
    let code = defect::guarded(
        |err| {
            let args: Vec<OsString> = std::env::args_os().skip(1).collect();
            // The folder in which regn is run is taken as the root of the working copy.
            cli::run(&args, Path::new("."), &mut std::io::stdout(), err)
        },
        &mut std::io::stderr(),
    );
    ExitCode::from(code)
}
