# Unit 001/01 — The workspace and the command

| | |
|---|---|
| **RFC** | [RFC 001](../../accepted/001-the-ground.md), sections 6.1, 7.1 to 7.5. |
| **Requirements** | UX-5, SEC-4, OPS-4. |
| **Depends on** | Nothing. |

## Purpose

The Cargo workspace with its lints, and the crate `regn` with a command that prints its version and its help, refuses everything else, and never lets a defect of its own look like an answer.

## Background

- The lints of section 7.3 were measured on scratch workspaces. This unit is the first time they hold real code.
- `println!` panics when the output cannot be written. The lints forbid it, so the command writes with `write!` to a writer that it is given, and a test can give it one that fails.
- `std::env::args` panics on an argument that is not text. The command reads `std::env::args_os`.

## Change scope

Created: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `crates/regn/Cargo.toml`, `crates/regn/src/` with `main.rs`, `exit.rs`, `cli.rs`, `cli/tests.rs`, `text.rs`, `text/tests.rs`, `defect.rs`, `defect/tests.rs`, and `crates/regn/tests/command.rs`.

`.gitignore` already keeps the build's folder out.

## Not in scope

`deny.toml`, `tools/` and `.github/`: units 02 to 05. Any second crate. Any command beyond the two options.

## What to build

**The workspace.** As sections 7.1 to 7.3 give it. `members` names `crates/regn`. The shared package data also holds `repository` and `homepage`, the address of the documentation. No profile is changed.

**The crate `regn`**, a program without a library. Its manifest inherits every shared field, has the `description` that the help text shows, and says `[lints] workspace = true`.

| Module | Holds |
|---|---|
| `main.rs` | The entry: it installs the hook, collects `args_os` without the program's name, and runs `cli::run` inside the catch. It returns `std::process::ExitCode`. Nothing else. |
| `exit.rs` | The three exit codes as named constants: 0, it holds; 1, it does not, or regn could not find out or could not say; 2, the command was not understood. |
| `cli.rs` | `run(args, out, err) -> u8`. It decides what was asked and writes the texts of section 6.1. `out` and `err` are `&mut dyn std::io::Write`. |
| `text.rs` | `quoted(text) -> String`: an argument as section 6.1 shows it. |
| `defect.rs` | The hook and the catch of section 7.4. |

**What was asked** is decided from the whole list of arguments, without an index:

| Arguments | Outcome |
|---|---|
| none, or exactly `--help` | the help text, exit code 0 |
| exactly `--version` | `regn VERSION`, exit code 0 |
| `--help` or `--version`, followed by anything | the second form of "not understood", naming the argument that follows; exit code 2 |
| anything else | the first form, naming the first argument; exit code 2 |

The version, the description and the two addresses come from the manifest at compile time (`env!`). The address for reports is the repository's address followed by `/issues`.

**Writing.** Every write to `out` is checked. If one fails, `run` writes `regn: could not write its output.` to `err`, ignores a failure of that, and returns 1. A failed write to `err` is ignored: nothing more can be said.

**`quoted`.** Exactly the rules of section 6.1: the quotes, the two characters written with a `\` before them, the list of characters written as `\u{…}` with lower-case hexadecimal digits and no leading zero, the cut after 80 characters of the argument, counted before any escape, and `…` after the closing quote. An argument that is not text is turned into text with the replacement character first.

**The hook and the catch.**

- `defect::install_hook()` keeps the hook that was there and installs one that looks at a mark of the current thread. Inside the catch it prints nothing and keeps the file name, without any folder, and the line. Outside the catch it calls the hook that was there.
- `defect::guarded(run, err) -> u8` sets the mark, runs `run(err)` inside `std::panic::catch_unwind`, and clears the mark. If nothing panicked it returns what `run` returned. Otherwise it writes the fixed message to `err`, ignores a failure of that, and returns 1.
- The payload of the panic is never shown, and is not dropped in a way that could panic again.
- The mark and the place are held for each thread, and reading them never panics.

## Boundaries

No module of the crate starts a process, opens a file or reads the environment, apart from `main.rs` reading the arguments.

## Tests

Each test carries its `// holds:` line.

| Where | What | Holds |
|---|---|---|
| `tests/command.rs` | `--version`: the one line on standard output, nothing on standard error, exit code 0. | UX-5 |
| `tests/command.rs` | `--help` and no argument give the same text, which is the text of section 6.1 word for word; exit code 0. | UX-5 |
| `tests/command.rs` | An unknown argument: exit code 2, nothing on standard output, the two lines of the first form. An argument after `--version`, and one after `--help`: the second form. | UX-5 |
| `tests/command.rs` | An argument with an escape character in it arrives on standard error as `\u{1b}`, and the byte 0x1B is not in the output. | SEC-4 |
| `tests/command.rs`, on Unix | An argument that is not text: exit code 2, and no panic. | SEC-4 |
| `tests/command.rs`, on Linux | Standard output is the device `/dev/full`: exit code 1, and the sentence on standard error. | UX-5 |
| `cli/tests.rs` | A writer that always fails as `out`: 1, and the sentence in `err`. A writer that fails as `err` as well: still 1. | UX-5 |
| `text/tests.rs` | Each rule of `quoted`: the empty argument; `"` and `\`; one character from each row of the list; a character next to each end of each range that is not in the list; the joiners U+200C and U+200D, which are shown as they are; exactly 80 and 81 characters. | SEC-4 |
| `defect/tests.rs` | Something that panics with a text: 1; `err` holds exactly the fixed message with `tests.rs` and the line of the panic; the text of the panic is not in it. Something that panics with a value that is no text: the same message. Something that does not panic: its own code, and nothing in `err`. A writer that fails as `err`: still 1. | UX-5, SEC-4 |

**The planted faults** for the lints arrive with unit 02, which builds what runs them. For this unit, the review request shows by hand that the tests can fail: one assertion changed, the run, and the change taken back.

## Documentation

A doc line at the top of every file, and on every item. `README.md`, the introduction of the book and `docs/src/project/development.md` stop saying that there is no code. The changelog gains a line.

## Compatibility

Nothing exists that could break. The lowest Rust version is 1.85: nothing newer is used.

## Security and privacy

- T-16: no input reaches a panic that the lints know. What is left ends in the catch.
- T-15: the fixed message holds a file name and a line of regn's own source, and nothing of the input or of the machine that built the program.
- An argument never reaches a terminal with a character that the terminal obeys.

## Not allowed

- `println!`, `eprintln!`, `std::env::args`, an index, a slice of a string, arithmetic on integers, `unwrap`, `expect`.
- An `allow` or `expect` of a lint, apart from the one attribute of test files.
- A switch, an environment variable or a hidden argument that makes the shipped program panic for a test.

## Known risks

- `catch_unwind` needs the closure to be unwind-safe. The catch asserts it, which is sound here: after a panic nothing is read, and the program ends.
- Standard output that is closed is reported by Rust's library as written. The command cannot see that case, and returns 0.

## Acceptance criteria

1. `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` pass.
2. `cargo check --workspace --all-targets --locked` passes with Rust 1.85.
3. `cargo doc --workspace --no-deps --locked` passes with warnings as errors.
4. `Cargo.lock` holds the package `regn` and nothing else.
5. The texts that the tests expect are those of section 6.1 and section 7.4, character for character.
6. The crate holds no `allow` outside its test files, and each test file holds the one attribute.

## Evidence to bring back

The five commands of criteria 1 to 3 with their exit codes; the lock file; the output of `regn --version`, `regn --help`, `regn --frob` and `regn --version > /dev/full` with their exit codes; the run in which a changed assertion failed.
