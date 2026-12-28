//! regn, the command.
//!
//! This version understands `--version` and `--help`, and nothing else. Its design is RFC 001.
//!
//! Everything that the program does runs inside one catch, so that a defect of regn never
//! looks like an answer: see [`defect`].

mod cli;
mod defect;
mod exit;
mod text;

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    defect::install_hook();
    let code = defect::guarded(
        |err| {
            let args: Vec<OsString> = std::env::args_os().skip(1).collect();
            cli::run(&args, &mut std::io::stdout(), err)
        },
        &mut std::io::stderr(),
    );
    ExitCode::from(code)
}
