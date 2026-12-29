# RFC 001 — The ground

**Status.** Implemented in 0.1.0
**Tracks.** Roadmap release 0.1.0. Requirements PU-8, SEC-4, SEC-8, SEC-9, OPS-4, UX-5. Decision records 0001, 0015, 0017.
**Touches.** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, `.gitignore`, `.gitattributes`, `crates/regn/`, `tools/`, `.github/workflows/ci.yml`, `.github/workflows/docs.yml`, `docs/book.toml`, `docs/src/project/development.md`, a new page `docs/src/project/dependencies.md`, `docs/src/SUMMARY.md`, `README.md`, `CONTRIBUTING.md`, `CHANGELOG.md`.

| | |
|---|---|
| **Author** | The architect |
| **Date** | 2026-12-28 |
| **Accepted** | 2026-12-28, by the owner's word to build it ([ADR 0017](../../docs/src/adr/0017-the-architect-builds-the-ground.md)). |
| **Implemented** | In 0.1.0, by the architect: the handoff tells how it was built and read. The release is the tag `0.1.0`, which the owner authorizes. |
| **Depends on** | Nothing. |
| **Handoff** | [`handoffs/001-the-ground/`](../handoffs/001-the-ground/README.md) |
| **Decision records** | This RFC turns [ADR 0015](../../docs/src/adr/0015-the-shared-rules.md) into checks. [ADR 0017](../../docs/src/adr/0017-the-architect-builds-the-ground.md) says who builds it. |

## 1. In brief

This RFC builds what every later change stands on, and nothing that a user would notice: a Cargo workspace with its lints, one script that runs the gates, a guard for heavy runs, CI, the build of the book with a check of its links, the rule for when the site is published, a policy for dependencies, and the mechanics of a release.

It delivers a `regn` command that prints its version and its help. **The program has no dependency.**

Every gate is delivered together with a proof that it can fail. **A defect of regn itself never looks like an answer:** it ends with one fixed message and exit code 1. So does an answer that could not be written.

## 2. Problem and motivation

regn has documents and no code. The first line of code decides habits that are costly to change later: where tests live, what the compiler forbids, what a dependency must show before it is taken, what runs before a push and what runs in CI. The owner's projects share rules for all of these ([ADR 0015](../../docs/src/adr/0015-the-shared-rules.md)). A rule that no check holds erodes. This RFC gives each rule a check.

## 3. What is true today

*Measured* means: run by the architect on 2026-12-28, on Linux, on scratch workspaces, with cargo 1.101.0 and Clippy 0.1.101, and for the lowest Rust version with 1.85.1. The dependency checks were measured with `cargo-deny` 0.20.2 and `cargo-audit` 0.22.2.

**Read**

| Fact | Known |
|---|---|
| The repository holds documents only. | measured |
| Prikk's workspace uses Rust 2024, resolver 3 and `rust-version = "1.85"`. Its workspace lints forbid `unsafe` code and deny `unwrap`, `expect` and unchecked indexing. One crate, which wraps calls to the operating system, does not inherit them and repeats them without the first. The program that Prikk ships parses its arguments itself. | read: Prikk's manifests |
| Planeter declares `rust-version = "1.89.0"`, builds with one pinned compiler in CI and for releases, pins every CI action by its commit, and runs `cargo deny` with an empty list of ignored advisories. | read: Planeter's manifests and workflows |
| The owner set up the site of the project on 2026-12-28: its content comes from a workflow. Its environment allows publication from the branch `main` and, since the same day, from a tag that is a bare version: the architect added that rule with the owner's permission. | read: the repository's settings, 2026-12-28 |
| The workflow `docs.yml` publishes the site since the foundation: the book at `docs/` below the site's address, and one page at the root that leads there. It runs on a push to `main` that changes `docs/`. | read: the workflow |

**Measured: the lints**

| Fact |
|---|
| A workspace with the lints of section 7.3 passes the lint run and its tests, and `cargo check --workspace --all-targets` passes on Rust 1.85.1 without a warning. |
| Planted in shipped code, each of these makes the lint run fail: `unwrap`; `expect`; an index; a slice of a string; an addition, a division and a remainder of integers; `panic!`; `unreachable!`; `todo!`; `unimplemented!`; `dbg!`; `println!`, `print!`, `eprintln!` and `eprint!`; an `unsafe` block. `#![allow(unsafe_code)]` is refused, because the lint is at `forbid`. |
| **These pass the lint run:** `assert!`, and calls of the standard library that panic on a wrong index or length, such as `Vec::remove`, `split_at`, `swap` and `copy_from_slice`. |
| **A crate whose manifest lacks `[lints] workspace = true` is held by none of the workspace's lints:** the lint run passed with an unchecked index in it. Cargo 1.101.0 prints a warning for such a manifest and goes on. |
| With no exemption for tests in `clippy.toml`, the lints for `unwrap`, `expect`, indexing, string slices, arithmetic, `panic!`, `unreachable!` and the disallowed method each fire in a module of tests and in a file under a crate's `tests/` folder. **One `#![allow(…)]` line at the top of the file silences them there**, in both places. `dbg!` in such a file still fails the run. |
| `rustfmt` writes that attribute over several lines, one lint on each: with its eight lints it is longer than a line may be. |
| Clippy's own exemptions for tests (`allow-unwrap-in-tests` and its like) cover `#[test]` functions and `#[cfg(test)]` modules. They do not cover a helper function in a file under `tests/`. |
| `std::process::Command::new`, named in `clippy.toml` as a disallowed method, is found through a renamed import, a renamed module, a qualified path and a function value. One `#[allow(clippy::disallowed_methods)]` on a function permits it there. |
| `missing_docs` asks for a doc line at the top of every crate: a library, a program, and each file under a `tests/` folder, which is a crate of its own. It asks for documentation of a public item of a library and of a public item at the root of a program. It did not ask for one on an item in a private module of a program. |
| **A panic inside a library, caught at the top of the program, with a panic hook that prints nothing:** the program printed one sentence of its own and ended with exit code 1. **Under `panic = "abort"`** the same program ended with 134 and printed nothing. |
| `cargo metadata --no-deps` lists every package of the workspace with its dependencies. |

**Measured: output, documentation, the lowest version, dependencies**

| Fact |
|---|
| **`println!` on a device that is full ended the program with Rust's own panic message and exit code 101.** `writeln!` on the same device returned an error, and the program ended with the exit code that it chose. Standard output that is closed is reported by Rust's library as written: the program cannot see that case. |
| With warnings as errors, the build of the API documentation fails on a link in a documentation comment that leads nowhere. |
| On Rust 1.85.1 a call of `Vec::pop_if`, which is stable since 1.86, fails the build. Clippy 0.1.101 names the same line, because the workspace declares its lowest version. |
| `cargo deny check` and `cargo audit` pass on a lock file that holds the workspace's own crate and nothing else. A crate of the workspace with a licence outside the allow list makes `cargo deny check` fail. |
| `cargo metadata --no-deps` neither needs a lock file nor writes one. |

**Measured: the book** (mdBook 0.5.4)

| Fact |
|---|
| mdBook ends with **success** after the warning for an HTML tag that is never closed, and the reader does not see the text. It fails on a page that the summary names and that does not exist. |
| mdBook renders a page named `README.md` as `index.html`, and turns a link to `README.md` into a link to `README.html`, which does not exist. Such a link leads somewhere in the repository and nowhere in the built book. On this book it was so, and the page was renamed. |
| mdBook writes a base address into its page for "not found" only. The environment variable `MDBOOK_OUTPUT__HTML__SITE_URL` sets it. |

**Measured on 2026-12-29, after two readings by reviewers** (the same compiler and tools; what is marked *read* comes from the tool's source)

| Fact |
|---|
| **Eight of the thirteen Clippy lints of section 7.3 are silent on code that a `macro_rules!` of the same crate writes:** `unwrap_used`, `expect_used`, `panic`, `unreachable`, `todo`, `unimplemented`, `print_stdout` and `print_stderr`. The other five fire there, and so does `unsafe_code`. All fourteen fire on code that is handed through such a macro as its argument. |
| A macro of the crate that puts an attribute together from its arguments, as `# $t` with `[allow(…)]` for `$t`, switches a lint off: the lint run passed with an `unwrap` under it. A macro that writes `mod tests;` brings a test file into the program. `use std::include as bring;` and `bring!("FILE")` bring a file in, and so does the same through the prelude. |
| A source file that begins with a byte order mark and then `#!/*`: the compiler dropped the mark, then the line, and read the next line as an attribute of the whole file. An `allow` there held. `rustfmt` takes the mark away, so `cargo fmt --check` fails on such a file. |
| **An attribute that sets a lint to `warn` switches it off.** With `#![warn(warnings, clippy::unwrap_used, clippy::print_stdout)]` at the top of a file, or the same on one function, `cargo clippy -- -D warnings` printed three warnings and ended with 0: an attribute in the source counts for more than a flag of the command, and the group `warnings` names what `-D warnings` raises. Without `warnings` in the attribute the run failed. | Measured 2026-12-29 with the pinned compiler, after the third reading named it. |
| `use std::prelude::v1::test as check;` makes `#[check]` a test, and `cargo test` passes with it. Under the name of an attribute that is no part of the language itself it does the same: `… test as default;` makes `#[default]` a test, and `… derive as default;` makes `#[default(Clone)]` a derive. The compiler refuses only a name of its own, such as `must_use`. `#[rustfmt::skip]` lets a function that is not formatted pass `cargo fmt --check`. `#[automatically_derived]` is refused by the compiler outside an implementation of a trait. | Measured 2026-12-29. |
| A text that the gate reads as one text of edition 2024, `cr#"…"#`, is read by the compiler under edition 2018 as three tokens, and an attribute that follows inside it then counts: the `allow` there held. | Measured 2026-12-29. |
| Under edition 2021 Cargo reads `[project]` as `[package]` and `[dev_dependencies]` as `[dev-dependencies]`, each with a warning and with success. Under edition 2024 it refuses `[project]`. A crate that names no edition gets 2015. |
| `autotests = false` in a crate's manifest: `cargo test` passed beside a failing test under the crate's `tests/` folder. |
| A crate that a dependency reaches by a path becomes a member of the workspace wherever it lies in the repository: `cargo metadata --no-deps` listed it, and the lint run built it in without any lint of the workspace. |
| `cargo deny` looks for a file `deny.exceptions.toml`, `.deny.exceptions.toml` or `.cargo/deny.exceptions.toml` in the folder of the manifest and in every folder above it, and adds what it holds to the exceptions for licences. Without `--config` it looks for its policy file in the same way. *(read: cargo-deny 0.20.2)* `cargo audit` reads `audit.toml` from `.cargo/` in the folder where it runs, and otherwise from Cargo's own folder of the user. *(read: cargo-audit 0.23.0; the source of 0.22.2 was not at hand)* |
| `nice -n 19` adds 19 to the niceness that it finds. Started from a shell at −4, which a program that sets priorities had given a terminal and all that it starts, it gave 15 and not the lowest priority. |
| The reader of workflows of the gate `repo` was compared with a reader of YAML, PyYAML 6.0.5, over changed texts of the two workflows. A reader that took each line by itself passed texts that PyYAML refuses, such as a dash at a depth that fits no block. Held to one tree of lines (section 7.9), it passed none that PyYAML refuses, and none in which PyYAML reads another action, key, permission, event or script than the gate does. |
| The reader of Markdown that the gate `book` uses outside the book was compared with a renderer, md2html 0.6.0, in two dialects: CommonMark, and the one with tables. Each form in which the renderer showed a link that the gate had not read went onto the list of section 6.2. In the dialect with tables that renderer keeps a span of code whole across the pipes of a row, where the description of the dialect ends the cell at the pipe: two readers of one dialect differ there. |

Not tried: anything on macOS or Windows; publication of the site from a tag.

## 4. Goals

1. A workspace that builds, tests and lints the same way for every developer, in CI and for a release.
2. One command for each gate, with one line at its end that says *passed* or *failed*.
3. Each gate proven able to fail.
4. A developer's machine stays cool and usable: the house rules for heavy runs are held by a guard, not by memory.
5. Dependencies enter only by a written rule.
6. The rules of a public repository are checked, not hoped for.

## 5. Non-goals

- Any feature of regn. The command understands `--version` and `--help`.
- Publishing crates, or reserving names ([OQ-10](../../docs/src/project/open-questions.md)).
- Building or publishing release binaries. Section 17 says what a release is until then.
- Installing Prikk in CI. RFC 003 adds it, with the reading of Prikk.
- A dependency of any kind in the shipped program.

## 6. What people and programs see

### 6.1 The command

| Input | Output | Exit code |
|---|---|---|
| `regn --version` | `regn 0.1.0`, one line, on standard output | 0 |
| `regn --help`, or no argument | The help text below, on standard output. | 0 |
| anything else | On standard error: what was not understood, and `Try: regn --help`. | 2 |
| *(the output cannot be written)* | On standard error, where that can still be written: `regn: could not write its output.` | 1 |
| *(a defect of regn itself: a panic)* | On standard error: one fixed message of regn's own (section 7.4). | 1 |

The exit codes follow requirement UX-5 from the first day: 0 for "it holds", 1 for "it does not", 2 for a command that was not understood. In 0.1.0 two things exit with 1: a defect of regn, and an output that cannot be written. **An answer that did not arrive is never a pass.**

**The texts are fixed**, and tests hold them.

*The help text.* Its second line is the description in the crate's manifest, and its last line holds the address of the documentation from the workspace's manifest, so each of the two has one home:

```text
regn 0.1.0
A contribution network for people and projects, built beside the Prikk version-control system.

This version has no commands yet.

Usage:
  regn --version    print the version
  regn --help       print this text

Documentation: https://prikk-vcs.github.io/regn/docs/
```

*What was not understood.* The first form is for a first argument that regn does not know. The second is for whatever follows `--version` or `--help`, and names the one that it follows:

```text
regn: unknown argument: "ARG"
Try: regn --help
```

```text
regn: unexpected argument after --version: "ARG"
Try: regn --help
```

**An argument is shown as text, never as something that a terminal obeys.** `ARG` stands between double quotes, so that an empty argument can be seen. Inside them:

- `"` and `\` are written with a `\` before them;
- each character of the list below is written as an escape of the form `\u{1b}`;
- bytes that are not text are shown as U+FFFD, the replacement character;
- what is longer than 80 characters is cut there, and `…` follows the closing quote.

| Characters | What they are |
|---|---|
| U+0000 to U+001F, U+007F to U+009F | Control characters. |
| U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069 | Characters that change the direction in which text is shown. |
| U+2028, U+2029 | Separators of lines and of paragraphs. |
| U+FEFF, U+FFF9 to U+FFFB, U+E0000 to U+E007F | The byte order mark, annotation marks, and tag characters. |

It is the list that RFC 002 proposes for the characters that no string of a statement may hold. If that list changes before RFC 002 is accepted, this one follows it, and from then on one function holds both.

### 6.2 The gates

One script, run from the root of the repository:

```text
python3 -B tools/gate.py NAME
```

| Gate | It holds that | Proven able to fail by |
|---|---|---|
| `fmt` | the code is formatted: `cargo fmt --all --check` | a mis-formatted line |
| `lint` | no lint fires: `cargo clippy --workspace --all-targets --locked -- -D warnings` | one planted fault for each lint of section 7.3 |
| `test` | the tests pass: `cargo test --workspace --locked` | a failing test |
| `msrv` | the workspace builds with the lowest Rust version that it declares | a use of something newer than that version |
| `doc` | the API documentation builds without a warning | a broken link in a documentation comment |
| `deps` | no dependency breaks the policy: `cargo deny check`, then `cargo audit`; no dependency by a path that leads out of the workspace; `deny.toml` holds the policy of section 7.11 and no exception to it; and neither tool finds a file of exceptions beside it | a dependency with a licence that is not allowed; a tool in another version than `tools/versions` names; an exception in `deny.toml`; a file of exceptions beside it |
| `layers` | no crate depends on a crate that the table of layers forbids, and Cargo finds every crate of the workspace in its own folder under `crates/` | a fixture workspace with a forbidden dependency; a crate that the table does not name; a crate that lies elsewhere |
| `repo` | the rules of the repository hold (section 7.7) | one planted fault for each rule |
| `book` | the book builds and mdBook prints no warning; **in the built pages**, every relative link leads to a file of the book and every fragment to an id that the page holds; no page of the book leads out of the book by a relative path, and no reference starts at the root of the host; every Markdown file of the book's folder is a page of the book; the page at the root of the site leads into the book; and in every other tracked Markdown file, every relative link that the gate reads leads to a file that exists, and no code and no comment stands in a form that the gate refuses (below) | a link to a page that does not exist; a link to a page named `README.md`; an HTML tag that is never closed; a link from the book to a file beside it; a page that the summary does not name; a root page that leads nowhere; a link outside the book that leads nowhere; a fence that the gate cannot read |
| `rfcs` | the RFC folder follows its policy, and no RFC holds a form of Markdown that the gate refuses (section 7.8) | one planted fault for each invariant |
| `proof` | every gate above fails on each of its planted faults and names it, and the tests of the scripts pass (section 12) | a case in which nothing is planted |
| `prepush` | what a developer runs before a push (section 7.9) | none of its own: it runs other gates |
| `all` | every gate from `fmt` to `proof`, in this order. It runs them all, also after one has failed, and says which failed. It needs the lowest compiler beside the pinned one: `msrv` is among its gates, and `proof` proves `msrv`. | none of its own: it runs other gates |

The last line of every run is `gate NAME: PASSED` or `gate NAME: FAILED`, with the commit and whether the working tree was clean. The exit code is 0 or 1. A run that is interrupted says neither: it says that it was interrupted, and ends as an interrupted program does. A gate that needs a tool that is missing, or present in another version than `tools/versions` names, **fails** and says which tool. It never skips. The compiler is such a tool: a gate that builds fails when the compiler is not the one that `rust-toolchain.toml` names.

With `--root DIRECTORY` a gate reads that directory in place of the repository. The gate `proof` uses it to run a gate on a copy with a planted fault.

**A gate fails on what it cannot read with certainty.** A gate is built to read a file as the tool that it guards reads it, and to refuse what it cannot read in that way. **So a gate accepts a list of forms, and never whatever is left when the forbidden forms are taken away:** whoever writes a forbidden thing in another form passes a search for it. The forms are: a source file that is Rust as the compiler's first step reads it, and, where it is shipped, that defines no macro (section 7.3); a manifest that holds what a list names (section 7.1); a workflow in one plain form (section 7.9); a tracked file that is a plain file of text and begins with no byte order mark (section 7.7). Where a gate reads less than its tool does, the text says so at that place: sections 7.3, 7.9 and 7.10, and for Markdown the next paragraph.

One reading is plainer than that, and says so. **The check of links in the Markdown files outside the book is a net against slips, and no rule of security:** what it misses is a link that leads nowhere. There the gate `book` reads a link in its two plain forms, `[words](aim)` and `[name]: aim`. It reads the first from the end of its words, `](aim)` on one line: so the words may hold brackets or a picture, and may begin on the line before, and an aim may hold pairs of parentheses, none inside another. Text outside code that looks like the end of such words, as `](` does, is read as a link. A link in another form is not checked. It passes over code and comments, and knows one form of each: a block of code between two fences, of which the first follows an empty line and neither stands deeper than three spaces; a span of code between two runs of backticks of one length on one line; a comment that begins its line with `<!--` and follows an empty line.

The gate is no reader of Markdown. So here, and here alone, it refuses a list of forms: those of which it cannot say what a reader of the page would see.

- A fence that stands deeper than three spaces, or that follows a line of text.
- Inside a block whose fence is indented: a line to the left of that fence, or a further fence that stands deeper.
- A block or a comment that does not end, and a comment that follows a line of text.
- A run of backticks that has no partner on its line. A backtick behind a backslash. A backtick inside a tag of HTML, inside an address in angle brackets, or inside the aim of a link.
- In a row of a table that begins with a pipe: a span of code that holds a pipe with no backslash before it.
- The beginning of a block of HTML that may hold empty lines.

The list comes from comparing the gate with a renderer of Markdown over made-up texts, until the renderer showed no link that the gate had not read (section 3). **What that does not hold:** a form that the comparison did not meet passes; the renderer is not the host's own; and a row of a table that begins with no pipe is not known as a row.

Inside the book nothing is passed over: the built pages are read, as a browser reads them. Of two attributes of one name on a tag the first counts, and a set of pictures (`srcset`) is read as the references that it holds.

### 6.3 The guard for heavy runs

```text
python3 -B tools/heavy.py -- COMMAND…
```

It runs the command at the lowest priority, on at most half of the cores, one heavy run at a time on the machine, and pauses it when the processor is too hot. At the end it prints how long the run took, how long it was paused, and the highest temperature it saw. Its exit code is the command's. Section 7.10 gives the rules.

## 7. Design

### 7.1 The workspace

```text
Cargo.toml            the workspace: shared package data, lints, every dependency declared once
Cargo.lock            committed
rust-toolchain.toml   the compiler for developers, CI and releases
clippy.toml           the one call that only one function may make
.gitattributes        a checkout does not change a file
deny.toml             licences, advisories, sources
crates/
  regn/               the command
tools/
  gate.py             the gates
  heavy.py            the guard for heavy runs
  versions            the versions of the tools that are not part of Rust
  fixtures/           the planted faults that prove the gates
  tests/              the tests of the scripts
.github/workflows/
  ci.yml              the gates, on every push and pull request
  docs.yml            publishes the site; it exists since the foundation
```

**A crate arrives with the RFC that needs it.** This RFC creates `regn` alone. The table of layers in section 7.6 already names the crates that the [architecture](../../docs/src/design/architecture.md) plans for phase 1, so that the first of them cannot arrive in the wrong place. The crates of a host, which the architecture marks *later*, enter the table with the RFC that brings them. The workspace names each of its crates: it holds no pattern that takes in a folder by its place. Every crate has a folder of its own under `crates/`, the manifest at the root holds no package, no folder is left out, and no second workspace exists: a crate that the workspace does not name would be read by no gate that builds. The gate `repo` holds this.

**No configuration of Cargo is tracked.** A file in a folder `.cargo` can change what every build does: the flags of the compiler, a program that stands in for the compiler, the place that dependencies come from. It can also hold exceptions for `cargo audit`. No gate could say what such a file means for all the other gates, so the repository holds none, and the gate `repo` fails on one. The first RFC that needs such a file says what it may hold. The name of the folder is read without regard to case, as some file systems read it. The same rule holds the two names under which `cargo deny` looks for exceptions beside its policy file (section 7.11).

**Shared package data:** version `0.1.0`; edition 2024; resolver 3; licence Apache-2.0; author nabbisen; the repository's address; the address of the documentation; and **`publish = false`**, until the owner decides OQ-10. **The gate `repo` holds the version as three numbers with dots between them, and two of these by their value: the edition and `publish = false`.** A tag and the first page of the book name the version (section 7.7), and a workspace that names none would give each crate Cargo's own. The reader of source files reads the tokens of edition 2024, and an older edition reads some texts otherwise (section 3); and a crate takes from the workspace only what the workspace holds, so a key that is missing there is Cargo's own default in every crate. An inherited key is written as `workspace = true`, with the word `true`.

**A manifest holds what a list names, and nothing else.** Cargo reads more from a manifest than a search can name (section 3): an old name for a table, a line that leaves the tests of a folder out of the test run, a path that makes a crate of any folder. So the gate `repo` does not look for such lines. It holds each manifest to a list:

| Manifest | It holds |
|---|---|
| At the root | `[workspace]` with `resolver`, `members`, `package`, `lints` and `dependencies`; and `[profile]`. |
| Of a crate, at `crates/NAME/Cargo.toml` | `[package]` with `name`, which is `NAME`; `description`; and every key of the shared package data, each as `KEY.workspace = true`. `[lints]` with `workspace = true`, and nothing beside it. `[dependencies]` and `[dev-dependencies]`, each entry as `CRATE.workspace = true`, and nothing beside it. |

`NAME` is written in small letters and digits, in groups that single hyphens join. An entry of a crate for a dependency holds no key of its own, such as a feature or `optional`: what a dependency is, the workspace says once.

No manifest stands anywhere else. A dependency that the workspace declares by a path names the folder of a crate under `crates/`. The gate `layers` asks Cargo itself where each crate of the workspace stands, and where each dependency by a path leads, and fails on one that is not a crate's own folder there: that is the reading of the tool, and it also finds what a manifest says in a way that the list did not foresee. A build script is of the same kind without a line in the manifest: Cargo finds a file `build.rs` beside it and runs it on the machine that builds, where it can change what the compiler is given. The gate `repo` fails on such a file, in whatever case its name is written. A crate that needs a further key, such as a target of its own or a feature, or a build script, needs a change of this RFC first.

### 7.2 The compiler

- **One compiler for developers, CI and releases**, named in `rust-toolchain.toml` by its exact version, with `rustfmt` and `clippy`. It is the newest stable release on the day the workspace is created. It is moved on purpose, at the start of a cycle, in a commit of its own.
- **The lowest Rust version is 1.85**, stated as `rust-version` in the workspace. It is Prikk's own, so that whoever can build Prikk can build regn. The gate `msrv` proves it. Raising it is a decision that the changelog records under *Upgrading*. Whoever raises it reads what Rust gained in between: the rules of section 7.3 name the forms of `cfg`, and of bringing a file in, that the lowest version knows, and a newer form passes them.

*Why a file and not a line of CI:* a plain `cargo clippy` on a developer's machine then uses the same compiler as CI, with nothing to remember. A build without `rustup` ignores the file.

### 7.3 The lints

In the workspace:

```toml
[workspace.lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
indexing_slicing = "deny"
string_slice = "deny"
arithmetic_side_effects = "deny"
panic = "deny"
unreachable = "deny"
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
disallowed_methods = "deny"
print_stdout = "deny"
print_stderr = "deny"
```

and in `clippy.toml`, the one entry that section 7.6 explains:

```toml
disallowed-methods = [
    { path = "std::process::Command::new", reason = "only one function of regn-prikk starts a process" },
]
```

The gate `lint` passes `-D warnings`, so a warning is an error there.

**Every crate inherits them:** its manifest says `[lints] workspace = true`. A crate without that line is held by none of them (section 3), so the gate `repo` fails on a manifest that lacks it.

**What the lints hold, and what they do not.** They take away the common ways in which code stops on its input: `unwrap`, `expect`, an index, a slice of a string, arithmetic that overflows or divides by zero, `panic!`, `unreachable!`, `todo!`, `unimplemented!`. They take away one way in which it stops on its output: `println!` and its three siblings panic when the output cannot be written (section 3), so shipped code writes with `write!` and answers the error. They do not take away every way: `assert!` is not among them, and many calls of the standard library panic on a wrong index or length (section 3). So the rule that **shipped code never panics on input** (requirement SEC-4) is held by three things together:

1. these lints;
2. from RFC 002 on, tests that run every reader over mutated and truncated input and fail on a panic;
3. the catch at the top of the program (section 7.4), which makes sure that a panic which still happens is never taken for an answer.

**Test code may panic, and says so in one attribute.** A *test file* is a `.rs` file of a crate at one of two places: under the crate's folder `tests/`; or under its folder `src/`, where it is named `tests.rs` or stands below a folder named `tests`. A program that Cargo finds under `src/bin/` is a program, whatever its name is. Nothing else is a test file: neither a crate that is named `tests`, nor a file outside a crate. **Every test file holds this attribute before its first item, and no other file holds it.** It is written as `rustfmt` writes it:

```rust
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
```

`clippy.toml` holds no exemption for tests. One rule then covers a module's tests and a crate's `tests/` folder alike (section 3). `dbg!`, `todo!`, `unimplemented!` and the printing macros are left out of the attribute on purpose: they are leftovers in a test as anywhere else. The gate `repo` fails on a key in `clippy.toml` other than the one above.

The gate `repo` holds both halves of that rule. **No other `allow` and no `expect` of a lint stands in a source file, with one exception:** the function that starts `prikk` (section 7.6). Where a lint stands in the way, that is a question for an RFC. The answer is never to switch the lint off in passing.

**How the gate reads a source file.** It does not search the text. It reads the file as the compiler's first step does: comments are dropped, what stands in quotes is not read, a raw identifier is the word that it names, and white space is what Rust takes for white space. **A source file holds the attributes that a list names, and no other.** An attribute can set the level of a lint, leave code out of a build, or stand for a macro that writes code. The first form of this rule looked for the two words that switch a lint off, `allow` and `expect`, and `warn` passed it: an attribute that lowers a lint to a warning switches it off as well, because Clippy then prints and passes (section 3). So the gate holds a list, as section 6.2 asks:

- the two attributes that this RFC names, written exactly: the one of test files, and the one of section 7.6;
- `cfg(test)`, which shipped code holds once, before `mod tests;`;
- `derive(…)` of the traits that the standard library derives: `Clone`, `Copy`, `Debug`, `Default`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`;
- `default`, `must_use` with or without a text, `non_exhaustive`, and `doc` with a text;
- `test`, which the rule of section 7.5 keeps in test files;
- in a test file also `should_panic`, with or without the text that is expected, and a `cfg(…)` of any kind: a test of what one system does runs on that system alone.

Every other attribute is a finding, and so is every attribute of a whole file but the one of test files. One that names `allow`, `expect`, `warn`, `deny` or `forbid` anywhere is said to set the level of a lint, in whatever form it stands in the file. **An attribute enters the list with the RFC that needs it.** And no `use` in shipped code names `test`, `derive` or `global_allocator`: these attributes of the standard library are macros, and under another name one of them would stand in a file as an attribute of the list (section 3). An attribute that holds a variable of a macro is a finding as well, and so is one that a variable follows in place of its bracket: an attribute is written out, so that it can be read. A source file that cannot be read in this way fails the gate. A byte order mark at the start is such a case, and the gate fails on it in every tracked file (section 7.7): the compiler drops the mark before it looks for a line for a shell, so a file could begin with both and hide its first lines (section 3).

**Shipped code defines no macro.** What a macro writes is not in the file. The gate does not see it, and most of the lints do not either: eight of the thirteen Clippy lints above are silent on code that a macro of the same crate writes, and such a macro can put an attribute together that no line of the file shows (section 3). A rule that reads the file cannot hold what is not in it. So `macro_rules!` does not stand in a source file that is not a test file. Shipped code still *uses* the macros of the standard library, and the lints read what it hands them. A test file may define a macro: nothing of a test file is shipped. The first RFC that needs a macro in shipped code says how its body is read.

**Shipped code is the same in every build, and a test file is never shipped.** The lints read one build on one system: the one that CI makes on Linux. Code that another build holds, or another system, is code that no lint has read. So, in a source file that is not a test file:

- no `cfg`, no `cfg_attr` and no `cfg_select!` stands, with one exception: `#[cfg(test)]` directly before `mod tests;`;
- `mod tests` is written as `#[cfg(test)] mod tests;` and in no other way, so that no build but a test build holds a test file;
- nothing brings in code from a file that the gate does not know by its place: no `include!`, under its own name or under one that a `use` gives it, no attribute `path`, and no manifest that names the file of a target or of the build script (section 7.1).

The first RFC that needs code for one system extends the gate `lint` to that system, and then this rule (section 14).

*What this reading does not see.* Macros are not expanded. A macro of another crate could add an attribute, or code, that the file does not show, and most of the lints pass over what such a macro writes, as they do for a macro of the crate itself. The policy on dependencies (section 7.11) is what stands against that: 0.1.0 has no dependency. In a test file, a macro of the file itself can hide a leftover such as `todo!` from the lints. And the gate reads the forms that today's Rust has: section 7.2 says what follows when the lowest version is raised.

**`missing_docs`** asks for a doc line at the top of every crate, a file under `tests/` included, and for documentation of what a crate makes public (section 3). The gate `lint` is proven for it by a crate without its doc line.

### 7.4 A defect never looks like an answer

A panic in shipped code is a defect of regn. It must not look like a result, and it must not print what Rust prints.

- **The entry of the program catches it.** Everything the program does runs inside one `std::panic::catch_unwind`.
- **A panic hook replaces Rust's own message.** That message can hold a piece of the input and a path of the machine that built the program. For a panic inside the catch, the hook prints nothing and keeps the place. For any other panic it does what Rust did before: a failing test still says why.
- **regn prints one fixed message on standard error,** and in it the name of the source file and the line where it stopped, without any folder:

  ```text
  regn: an internal fault (FILE:LINE). This is a defect of regn, not of your input. Please report it: ADDRESS
  ```

  `ADDRESS` is the page for issues of the repository, taken from the workspace's manifest. No full stop follows it, so that it can be copied as it stands. Where the place is not known, the brackets hold `place unknown`.
- **The exit code is 1.** A check that could not finish is never a pass, and a program that reads regn's exit code sees one of the same three numbers as always. Where standard error cannot be written either, the exit code alone speaks.
- **No profile sets `panic` to anything but `unwind`.** Under `abort`, and under any setting of its kind, the program ends with a signal and says nothing (section 3). The gate `repo` fails on such a line in a manifest. A flag of the compiler could say the same; the place for one that is tracked would be a configuration of Cargo, and the repository holds none (section 7.1).

The catch is one function that takes what to run and where to write. A test gives it something that panics.

**What the catch cannot see.** A stack that overflows, memory that runs out, and a panic while another panic is still unwinding end the program by a signal, with no sentence. None of them is a pass: the exit code is not 0. A panic in a second thread would not reach the catch either. 0.1.0 starts no thread, and the first RFC that starts one says how its panics reach the catch.

### 7.5 Where tests live

- A module's tests are in a file of their own: `foo.rs` has `foo/tests.rs`, declared as `#[cfg(test)] mod tests;`. No `#[test]` stands in a file that is not a test file, and no other attribute that names `test`, in whatever form it stands in the file: section 7.3 says how the gate reads that.
- No file is named `mod.rs`.
- Tests of the built program are under `crates/regn/tests/`.
- A test names the requirement that it holds, in a comment of one fixed form on the line before it: `// holds: UX-5`. A later RFC adds the check that lists requirements which no test names; the form is fixed now so that the first tests already carry it.

### 7.6 The table of layers

The gate `layers` reads `cargo metadata` and compares every dependency between crates of the workspace with this table. A crate that the table does not name fails the gate.

| Crate | May depend on |
|---|---|
| `regn-json` | no crate at all |
| `regn-model` | no crate of regn |
| `regn-i18n` | no crate at all |
| `regn-record` | `regn-json`, `regn-model` |
| `regn-prikk` | `regn-json`, `regn-model` |
| `regn-render` | `regn-model`, `regn-i18n` |
| `regn` | every crate above |

**One further rule of the layers is held by a lint: shipped code starts a process in one place only, the function of `regn-prikk` that starts `prikk`.** `clippy.toml` names `std::process::Command::new` as a disallowed method (section 7.3). That one function carries `#[allow(clippy::disallowed_methods)]`, and the gate `repo` fails on a second such line outside a test file, on one outside `regn-prikk`, and on one that does not stand on a function.

*Why a lint and not a search of the text:* a search for the name misses a renamed import; the lint follows the name to what it means (section 3). *Why this is enough today:* `unsafe` code is forbidden and the program has no dependency, so the standard library's `Command` is the only way to start a process. What a dependency may start is measured before it is taken (section 7.11).

The table is data inside `tools/gate.py`, with a comment that names the architecture's section 5 as its source. Changing it is a change of the architecture and needs an RFC.

### 7.7 The rules of the repository

The gate `repo` reads the files that Git tracks and fails on:

| Rule | What is looked for |
|---|---|
| Every tracked file is a plain file of text. | A link. A repository inside the repository. A name that is not UTF-8. A file that holds a NUL byte, or that is not UTF-8. The gates read nothing else, so a file of another kind would pass every other rule unread. A file that begins with a byte order mark: one reader drops the mark and another keeps it, so the two read different files. A file that Git is told not to look at in the working tree (`skip-worktree`, a sparse checkout, `assume-unchanged`): Git then calls the tree clean whatever the file holds, and a gate would read another file than the one that is pushed, or none. A file in a merge conflict: a gate reads a tree whose merge is finished. |
| Nothing private is committed. | In the text of a file or in its name: a home directory path; the name of a folder that the project keeps out of Git; an e-mail address; an IPv4 or IPv6 address other than one of a documentation range or a loopback address; a hardware address; a line of a private key, in the forms that programs write; a text with the shape of a token of one of the large hosts. |
| No `mod.rs`. | A file of that name. |
| Tests in test files, and test files in test builds only. | In a source file that is not a test file (section 7.3): an attribute that names `test`, but for `#[cfg(test)]` before `mod tests;`; and a `mod tests` that is not written as `#[cfg(test)] mod tests;`. |
| Every crate inherits the workspace's lints. | A crate's manifest whose `[lints]` is not `workspace = true` alone. A manifest that cannot be read. |
| One workspace holds every crate, and names each. | A member that is not the folder of one crate under `crates/`, such as a pattern. A member without a manifest. A second workspace. A crate that the workspace does not name. |
| A manifest holds what the list of section 7.1 names, and nothing else. | A manifest that stands neither at the root nor in the folder of a crate. A table or a key that the list does not name, such as a package at the root, `exclude`, `[project]`, a target, `build`, `autotests`, `[features]` or `[patch]`. A crate whose name is not the name of its folder, or that has no description. Shared package data whose edition is not 2024, or whose `publish` is not `false` (section 7.1). A key of the shared package data that a crate does not inherit, or a key of its own in its place. A dependency that the workspace declares by a path which is not the folder of a crate. A file `build.rs` beside a crate's manifest. |
| A source file holds the attributes of the list of section 7.3, and the one for test files is where it belongs. | The absence of the attribute of test files from a test file; its presence in any other file; a second one in a file. An attribute that the list does not name. An attribute that sets the level of a lint, in whatever form it stands in the file, but for the one of section 7.6. An attribute that holds a variable of a macro, or that a variable follows in place of its bracket. A key in `clippy.toml` other than the one of section 7.3, and a second configuration of Clippy. |
| Shipped code is the same in every build, and the gate reads all of it. | In a source file that is not a test file: `macro_rules!`; `cfg_attr`; `cfg_select!`; a `cfg` other than the one before `mod tests;`; `include!`, and `include` in a `use`; `test`, `derive` or `global_allocator` in a `use`; an attribute `path`. A source file that cannot be read as Rust. |
| A panic can be caught. | `panic` set to anything but `unwind` in a profile. |
| No configuration of Cargo is tracked, and no file of exceptions. | A file in a folder `.cargo` (section 7.1). A file named `deny.exceptions.toml` or `.deny.exceptions.toml` (section 7.11). Each name is read without regard to case. |
| One function starts a process. | `allow(clippy::disallowed_methods)` outside a test file: a second one, one outside `regn-prikk`, or one that does not stand on a function. |
| CI actions are pinned. | A `uses:` in a workflow that is not followed by a full commit id. |
| A workflow may do what section 7.9 lists, and nothing more. | A workflow file that the list does not name. A workflow that starts on other events than the list names for it. An action that the list does not name for it, or at another commit than the list names. A workflow without `permissions:` at its top. A job that the list does not name, where the list names the jobs. A permission that the list does not hold for that file and that job. A use of a secret, or of the token of the run, anywhere. An expression that reads what the list of section 7.9 does not hold, or that holds more than names, texts in quotes and comparisons. An expression in the matrix. `continue-on-error`. **A workflow that the gate cannot read with certainty** (section 7.9). |
| A tag is a bare version, and it is the version of its commit. | A tag of the repository that is not three numbers with dots between them. A tag on a commit whose workspace has another version, or on nothing whose `Cargo.toml` names one: a release is then not what its tag says. |
| The first page of the book names the version of the workspace. | `docs/src/introduction.md` without the words `regn` and that version where a reader sees them, which is outside code and comments, or with another version behind `regn`. From the first release the site is built from a tag and not again before the next (section 7.9), so its first page says which release its pages belong to. |
| Every dependency is declared once. | An entry of `[dependencies]` or `[dev-dependencies]` in a crate's manifest that is not `CRATE.workspace = true` alone. |

The patterns for private things are deliberately broad. A false alarm is answered by a line in an allow list inside the script, with its reason, and a review sees that line. A line that the gate no longer needs fails the gate. No line can allow a key or a token, and a line that names no text fails the gate: it would allow whatever the gate cannot name.

**The gate's own material is the one exemption.** The planted faults under `tools/fixtures/` must look like what the gate forbids, so the gate does not hold them to the rules above when it reads the repository, and reads them to prove itself. Two things hold there as everywhere: every file is a plain file of text, and what has the shape of a token is never written into a file at all. A test puts such a text together when it runs. A planted file may begin with a byte order mark, because that is one of the faults: a tool reads a planted file only in the copy that it is planted into, and there the gate finds the mark. Everything planted is made up: a user name that nobody has, an address from a range kept for private networks, a key that was never a key. The script holds its patterns as patterns, and never an example of the real thing.

### 7.8 The RFC folder

The gate `rfcs` checks what the lifecycle policy names as invariants: every file under `rfcs/` stands at a place that the policy names, which is the index, an RFC in the folder of its state, a file of a handoff in the folder of its RFC, or a template; every RFC file is named `NNN-slug.md`; its status matches its folder; no number appears twice; `rfcs/README.md` lists every RFC at its current path and nothing that does not exist; every folder under `rfcs/handoffs/` belongs to an RFC, and holds no folder of a state. It also fails on an RFC that holds a form of Markdown that the gate refuses (section 6.2): the status is read outside code, so the gate must know where code is. The gate `book` reports the same line, because it reads every Markdown file outside the book.

The status of an RFC is its first line `**Status.**` outside a block of code. It matches the folder when it begins with a word that the policy gives that folder, as a whole word.

### 7.9 What runs where

The house rule: CI is the full matrix, and a developer's machine runs only what the change touches.

| Where | What |
|---|---|
| **Before a push:** `gate.py prepush` | `fmt`; `lint` and `test` for the crates that the change touches, which are those that hold a changed file and those that depend on them, found from the difference to the remote `main`, and for the whole workspace when a manifest, the lock file, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, `tools/`, `.github/` or `.cargo/` changed; `repo`; `rfcs`; `book` when a Markdown file or anything under `docs/` changed, or when a file is gone from its place, because a page may lead there; and `proof` whenever the whole workspace is checked. A file that was moved counts at both of its places. Its heavy steps, which are `lint`, `test` and `proof`, run through the guard (section 7.10). **It fails on a working tree with changes that are not committed:** what would be pushed is then not what was checked. |
| **CI, on every push and pull request** | `all`, on Linux, with `msrv` in it. `test` on macOS and on Windows as well, because the tool is to run there (requirement OPS-4). The job that runs `all` installs both compilers, and fetches the tags, so that the rule for tags has something to read. |
| **The site** | `docs.yml` builds the book and publishes it. Below. |
| **A release** | Section 17. |

**CI is built so that it cannot be turned against the project.** Every action is pinned by its commit and comes from a list. No workflow names a secret or the token of its run. The compiler comes from `rustup` and `rust-toolchain.toml`, and the other tools are installed at the versions that `tools/versions` names. What each workflow may do is a list, and the gate `repo` holds it:

| Workflow | Starts on | Actions | Job | Permissions |
|---|---|---|---|---|
| `ci.yml` | `push`, `pull_request` | `actions/checkout` | every job | `contents: read` |
| `docs.yml` | `push`, `workflow_dispatch` | `actions/checkout`, `actions/configure-pages`, `actions/upload-pages-artifact`, `actions/deploy-pages` | `build` | `contents: read`, `pages: read` |
| | | | `deploy` | `pages: write`, `id-token: write`: the two that publication needs. It cannot write to the repository. |

*The events.* Neither workflow starts on an event that runs the workflow file of the base branch with a contribution's code beside it, such as `pull_request_target`, or on a timer, or on another workflow. A pull request from a fork runs `ci.yml` with a token that can only read.

*The actions.* All four are the host's own. They use the token that every run has, as every action can: it carries the permissions of its job and no other. The checkout does not leave it behind in the working tree (`persist-credentials: false`). No action that keeps anything from one run to the next is on the list. **The list holds one commit for each action, for the whole repository,** and a workflow that names the action at another commit fails. Moving an action is one commit that changes the list and every workflow that uses the action. Whoever reviews it compares the new commit with the release in the action's own repository: the host also finds a commit of a fork under the action's name, and no gate can tell the two apart.

*What an expression may read.* The host puts the value of an expression into the file before anything else reads it. Inside a script the value becomes a part of the script: a text that somebody outside the project writes, such as the title of a pull request, would be run as a command.

| Where | An expression may read |
|---|---|
| Anywhere, a script included | `matrix.NAME`: the table that the workflow itself holds |
| Outside a script | `github.ref`, `github.ref_type`, `runner.temp`, `steps.ID.outputs.NAME` |

A script is the text of `run:`, and the text of `shell:`, which the host runs with it. Where a `run:` or a `shell:` holds no text, as the `run:` below `defaults:` does, everything below it counts as a script. **The matrix holds plain texts:** a script may read it, so no expression stands in or below `strategy:`.

An expression holds names, texts in quotes and comparisons, and nothing else: no call, no index, no number, and none of the words `true`, `false` and `null`. What a call or an index reads cannot be said with certainty, and no workflow here needs the others. A condition is an expression, with or without the braces, and with or without quotes around it. It stands on the line of its `if:`, as one text. A condition that holds braces holds nothing beside them.

*A step that fails fails the run:* no `continue-on-error`.

**How the gate reads a workflow.** Python's standard library reads no YAML. So the gate knows one plain form of a workflow, **accepts that form and refuses every other**:

- A line is empty, or a comment, or a key, or a key with its text, or an entry of a list, which begins with one dash.
- **The lines form one tree.** A line stands beside the lines of its block. Or it is the first line of a new block: it follows a key or a dash that holds no text, and stands deeper than that key or dash. A list may also stand at the depth of its key. A line at any other depth fails: another reader would join it to the text above it, or refuse the file.
- A key is a plain name: letters, digits, `_` and `-`, with its colon directly behind it. A key that the gate reads by its name, such as `uses`, `run` or `if`, is written in lower case: in another case it fails, because the gate cannot say how the host reads it.
- A text stands on the line of its key or of its dash, and nothing goes on below it. It begins with a letter, a digit, or one of `_ . / $`, and holds no colon that a space follows; a space and `#` end it, and begin a comment. Or it stands in quotes on that line: double quotes without a backslash, single quotes without a doubled quote. Or it is a block that `|` or `>` begins, with every line of it at least as deep as its first.
- `permissions: {}` is the one use of braces.

Everything else fails the gate. That is, among others: a control character, and any space other than U+0020, among them whatever another reader takes for the end of a line; an anchor, a reference to one, and a tag, whatever their names; a list or a mapping in brackets or braces; a list in a list; a key in quotes or in its long form; a text that goes on in the next line, or that stands on a line of its own; a block of text that states its own indentation; an expression that does not end on its line; a second document; `on:` in a short form; `jobs:` twice, or with something behind it on its line; `permissions:` in a short form, twice, or at a place other than the top and a job. A workflow that needs one of these forms needs a change of this RFC first.

**What the gate does not hold.** It holds what a workflow can reach. It does not hold what a workflow does: which commands its scripts run and in which environment, on which machine or image a job runs, whether the checkout leaves the token behind, whether the commit of an action is the action's own, and whether a job runs the gates at all. Whoever reviews a change of a workflow reads that. Nor can it hold how the host reads a file. The plain form is one that readers of YAML read alike, and the gate was compared with a second reader on it; it was never compared with the host itself (section 14).

**The site.** Its layout is fixed: **the book at `docs/` below the site's address, and one page at the root** (`docs/landing/`) that leads there. The root can become something else one day without any address of the book changing. The build does not fix the address of the site: the workflow reads it from the repository's setting and gives it to mdBook, so no file that the build reads holds it. Pages for people name the address as a link (`README.md`, `ROADMAP.md`, `CHANGELOG.md` and the working page of the book). Those links are changed by hand if the address ever changes.

**When the site is published.** The owner decided on 2026-12-29 that it is as follows:

- **Until 0.1.0:** on every push to `main` that changes `docs/`. There is no program yet that a page could misdescribe, and the foundation is meant to be read.
- **From 0.1.0:** on a release tag, and no longer on a push to `main`. **The site then says what the newest release does, and never describes a program that nobody has.** A manual run publishes the tag that it is started on. The check of every push is the gate `book` in `ci.yml`.
- **Nothing is published from a tree that breaks a rule of the repository.** The job that builds the site runs the gate `repo` first, with the tags. On a tag that means: the tag is a bare version, and it is the version of its commit. The pattern of the workflow and the rule of the site's environment cannot say that much: they take any tag that begins like a version.
- **The first page of the book says which release its pages belong to**, and where the newer state is: between two releases the pages in the repository run ahead of the site. A release may be a long way from the next, so a reader of the site must not take its pages for the state of the work. The gate `repo` holds that the page names the version of the workspace (section 7.7). That it says where the newer state is, is held by review.

The change was one edit of `docs.yml`, made in the commit of the release 0.1.0. Under `push:`, `tags:` with a pattern for a bare version took the place of `branches:` and `paths:`; and the condition of the job `deploy` became `github.ref_type == 'tag'`. The list of what the workflow may do stayed as it was, and a test of the scripts holds that the workflow has this form.

### 7.10 The guard

The rules are the house rules for a developer's machine. They do not apply in CI.

1. **Lowest priority:** niceness 19 for the processor, and `ionice -c 3` for the disk where the system has it and allows it. `nice` adds to the niceness that it finds, and what starts the guard does not always run at the ordinary one (section 3). So the guard asks `nice` for the difference between its own niceness and 19. After the run has begun, the guard reads the niceness of the run, and says so once where a process of it has another one: a program that sets priorities by rules of its own may have changed it.
2. **At most half of the cores,** for builds and for tests: the guard sets `CARGO_BUILD_JOBS` and `RUST_TEST_THREADS`, unless a lower value is already set.
3. **One heavy run at a time.** Before starting, the guard reads the load average. While it is above half of the cores, the guard waits and says so. It also holds a lock for the time of the run, so that two guarded runs of the same user never overlap. The lock is the user's and not the folder's: two checkouts wait for each other as well. It is a file in the user's runtime folder, and in the system's folder for temporary files where there is none. A lock that cannot be taken for another reason than being held is not waited for: the guard says so and runs (section 14).
4. **Heat.** The guard reads the processor's temperature before the run and every few seconds during it. At **85 °C** it pauses the run by stopping its process group; under **70 °C** it lets it go on. It never ends a run for heat. Lower limits can be set by an environment variable; higher ones are refused. Where no sensor can be read, it says so once and goes on. A reading that fails while a run is paused changes nothing: the run stays paused until a reading says that the processor is cool enough. A pause that lasts is said again every five minutes, with a reading or without one, and so is a wait for the load.
5. **A run that stalls is reported.** A run that uses no processor time for five minutes is named as stalled, with what the guard knows. The guard does not end it; the person does.
6. **The cost is printed:** the duration, the time spent paused, and the highest temperature.

On macOS and Windows the guard does what the system allows, and says once for each thing what it could not do: read the temperature, lower the priority for the disk, see a stall, or, on Windows, pause a run at all. Neither system was tried (section 14). That holds for the lock as well: Windows keeps every other process from reading what is locked, so the guard locks one byte far behind the name of its run there, and that part was written and never run.

**The command gets no input.** It runs in a process group of its own, so that the guard can stop and release all of it; the system stops such a group when it reads from the keyboard. An interrupt, a request to end, a hang-up and a quit reach the command through the guard. The guard lets a paused run go first, because a stopped process does not see a signal. It waits for the command to end, and then ends as the signal would have ended it, so that what started the guard sees an interrupted program. A gate that runs its steps through the guard ends in the same way, and starts no further step. A signal that was ignored where the guard was started stays ignored.

**A stop from the keyboard stops the run with the guard.** The guard stops the run and then itself, and when it is let go on, it lets the run go on. Without this the guard alone would stop, and the run would go on with nobody reading the temperature.

**What the guard cannot do.** A guard that is ended by a signal that no program can catch passes nothing on. A run that was going on then goes on at its low priority, with nobody watching it. A run that was paused is ended by the system, which does not leave a stopped group without the process that started it (measured on Linux, 2026-12-29). A guard that is itself stopped by such a signal watches nothing until it goes on: a run that was going on goes on unwatched. And a command inside a guarded run that takes the guard's mark out of its environment and calls the guard waits for the lock of its own run, for ever. Each has to be wanted.

The guard guards the group of processes that it started. Work that leaves the group is neither paused nor limited: a build server that `RUSTC_WRAPPER` names is such work. Once a signal was passed on, the run is ending, and a command that then does not end is no longer paused for heat.

**A guard that cannot say a sentence goes on guarding.** When nobody reads its output any more, as after `| less` was left, the run is what matters. A gate whose own output is gone ends as a program does whose reader went away; it notices at its next line, which is after the step that was running, and that step was guarded to its end. A request to end that reaches a gate outside a guarded step ends the command that the gate started, and not what that command started in turn: in CI the host ends them all, and under the guard the guard does.

**One session for a pre-push.** The gate `prepush` uses the guard as a part of the same set of scripts: one lock, one wait for the machine and one cost for all its heavy steps. Three guarded runs in a row would each wait for the load that the one before it left behind: measured, a guarded run waited 225 seconds for the load of the machine.

**A guarded run inside a guarded run is not guarded twice.** The guard marks the environment of what it starts. A guard that finds the mark of the run that holds the lock runs its command as it is, and the gate `prepush` does not call the guard there. Without this, the lock of rule 3 would wait for itself. **The mark names its run, and is believed only where it names the run that holds the lock:** the guard writes the same text into the file of the lock. A shell that was started inside a guarded run keeps the mark when that run has ended. Its mark then names no run that holds the lock, also while another guarded run holds it, and what the shell starts is guarded as anything else. Where the guard cannot say for certain whether it is inside a guarded run, it guards. The gate `prepush` does not use the guard in CI, which is where the variable `CI` holds `true`: the rules are not for CI.

### 7.11 Dependencies

The policy becomes the page `docs/src/project/dependencies.md`, with a ledger of what was accepted and a ledger of what was turned down.

1. **A dependency is a decision.** It is proposed in an RFC, or in a unit that an RFC names, with what was measured: the crates it adds to the lock file, their licences, their `unsafe` code, their build scripts and procedural macros, whether they start a process or open a connection, who maintains them, and what regn would have to write without it.
2. **Every dependency is declared once**, in the workspace, and a crate inherits it.
3. **The lock file is committed**, and every command of a gate that resolves dependencies says `--locked`: none of them can change the file, or build with other versions than it names.
4. **No standing exception to an advisory.** The list of ignored advisories in `deny.toml` is empty and stays empty. A new advisory is the first work of whoever sees it. **The file holds the policy and nothing else:** the gate `deps` compares it with the policy key by key, and fails on anything more or less, such as an exception for one crate or a further source. The list of licences is the one part that grows (rule 5). **And no second file holds an exception.** `cargo deny` reads one from a file of exceptions beside the manifest or in any folder above it, and `cargo audit` from a file `audit.toml` (section 3). The repository tracks none (section 7.1). The gate `deps` names the policy file to `cargo deny`, and fails where one of these files exists: in the folder of the repository, in a folder above it, or in Cargo's own folder of the user. It looks for them and reads none. That holds on a developer's machine as in CI: an answer that an exception of the machine has bent is not the gate's. No option of either tool switches its search off, so the gate cannot ask the tool to leave such a file unread; it can only refuse to run beside one.
5. **Licences** come from an allow list in `deny.toml`. It starts with Apache-2.0 and MIT, and grows by decision.
6. **Sources:** the public registry only. No dependency on a Git repository or a path outside the workspace.
7. **What was turned down is written down**, so that it is not proposed again without new facts.

**The first entry of the ledger of what was turned down: a library for parsing arguments.** The command's surface is small and its messages are part of the design. regn parses its arguments itself, as Prikk does. This is looked at again if the surface grows beyond what a table of commands can describe.

## 8. Data, state and lifecycle

Nothing is stored. `tools/versions` is a plain file of `name = version` lines for `mdbook`, `cargo-deny` and `cargo-audit`. The compiler's version lives in `rust-toolchain.toml`, and the lowest Rust version in `Cargo.toml`: each fact has one home. Both workflows read `tools/versions`; neither holds a version of a tool itself.

## 9. Compatibility and migration

Nothing exists that could break.

## 10. Security and privacy

- **T-21, the supply chain.** This RFC builds control C-21 of the [threat model](../../docs/src/design/threat-model.md): no dependency in the shipped program; a locked build; advisories with no standing exception, a policy file that holds no exception of any kind, and no second file that could hold one; CI actions that are pinned to the commits of a list; no workflow that names a secret or the token of its run; and a list of what each workflow may start on, use, read and do, held by a gate that refuses a workflow which it cannot read with certainty.
- **The site is something to protect:** readers take what it says as the project's word. It changes only by a push to `main` or, from 0.1.0, by a release tag, both of which need the right to write to the repository. The job that publishes holds no permission to write to the repository, and the job that builds holds none to publish.
- **T-15, leaks.** The gate `repo` is the control against committing something private. It is a net, not a proof: a reviewer still reads every change. The catch of section 7.4 keeps Rust's own panic message, which can hold input and a path, out of what regn prints.
- **T-16, hostile input.** A defect that input can reach ends with one fixed message and exit code 1: never with a pass. The lints make such a defect rarer; they do not make it impossible, and this RFC does not say that they do.
- **T-17, a key exposed through regn.** Shipped code can start a process in one function only, and a lint holds that.
- **No change to the threat model's text** is needed, beyond marking C-21 as built when it is.

## 11. Operation

Nothing for an operator. For a developer: the page [Working on regn](../../docs/src/project/development.md) gains the gates, the guard and the layout of tests.

## 12. Tests and checks

- The command: its three behaviours of section 6.1, as tests of the built program. *holds: UX-5.*
- The catch: a test gives the function of section 7.4 something that panics, and expects exit code 1, the fixed message, and nothing of Rust's own message. *holds: UX-5, SEC-4.*
- Every gate: one run that passes on the repository, and one that fails on its planted fault. The gate `lint` has one planted fault for each lint of section 7.3, and the gate `repo` at least one for each rule of section 7.7. The faults live under `tools/fixtures/`, each in a folder named after the gate. **The gate `proof` runs each gate on a copy of the repository as it is, with one fault planted, and expects three things: `FAILED`, exit code 1, and the words that name that fault.** A gate that fails for another reason proves nothing, and a rule that is taken out of the workspace is found by its proof, because the copy holds the workspace as it is. *holds: SEC-9, PU-8.*
- A planted fault is, wherever that can be done, the one difference between the copy and the repository: it is appended to a real file, such as one more step at the end of the real workflow. The words of a case name the planted thing and not only the kind of failure; a case may hold several lines, and the gate must say each. A file under `tools/fixtures/` that belongs to no case fails the proof. Two proofs in one folder would remove each other's copies, so the second one fails and says so.
- **What a planted fault proves, and what a test does.** A planted fault proves that the gate, as the program that CI runs, fails for a rule and names the fault. It costs a copy of the repository and a run of the gate. So a rule has at least one, and not one for each form in which it can be broken. Each form has a test of the scripts, which gives the rule a text and reads its answer. Whether every check of the scripts is held by one of the two was tried after each of the two readings: single checks were taken out, one at a time, and a test or a planted fault had to notice. The handoff says how many were tried and what was found. That trial is done by hand, with scripts that are no part of the repository.
- Three things that the first rule of section 7.7 looks for cannot be kept in the repository as files, because the gate `repo` would find them there: a link, a repository inside the repository, and a name that is not UTF-8. A file that is not text is planted by a case that names a file, to which the proof then adds a NUL byte. The others are made by tests of the scripts, in a repository of their own. A file that begins with a byte order mark is planted as it is (section 7.7).
- The guard: its decisions (how many cores, when to wait, when to pause, what to refuse) are functions that take the numbers as arguments, and are tested without running anything heavy.
- The tests of the scripts live under `tools/tests/`, and the gate `proof` runs them. CI runs `proof` on Linux only: what the scripts do on macOS and on Windows is tested nowhere (section 14).
- The scripts use Python's standard library only, from Python 3.11 on.

## 13. Alternatives considered

| Alternative | Why not |
|---|---|
| The gates as a Rust program in the workspace (`xtask`). | The gates must run before the workspace builds, and must be able to say why it does not. A script with no dependencies can. |
| The gates as shell scripts. | They are to run on Windows as well. |
| No pinned compiler: the newest stable everywhere. | Lints change with the compiler. A gate that passes on one machine and fails on another teaches people to distrust it. |
| The lowest Rust version as Planeter's, 1.89.0. | Nothing in the first phase needs it. It is raised when a dependency of the host does. |
| A library for parsing arguments. | Section 7.11. |
| Clippy's own exemptions for tests, in `clippy.toml`. | They exist for some of the lints and not for others, and they do not reach a helper function under `tests/` (section 3). One attribute in every test file covers every case by one rule. |
| The gates `lint` and `doc` fail on any warning that their tool prints, beside its exit code. | The third reading proposed it beside the list of attributes. The gates hand the output of a build on as it comes, through the guard or without it, and would have to hold it as well, in both ways. The levels of the lints are set in four places, and each is held: the manifest by the rules for manifests and by a planted fault for each lint, the flags by the gate itself, the source by the list of attributes, and the machine's own configuration by CI, whose answer counts (section 14). |
| A search of the text for `std::process::Command`. | A renamed import passes it. The lint does not (section 3). |
| Letting a panic end the program in Rust's own way: its message, and exit code 101. | The message can hold input and paths, and 101 is none of the three exit codes that a caller is told about. |
| `panic = "abort"`, for a smaller program. | A defect then ends with a signal and no sentence (section 3). |
| Saying that the lints make a panic impossible. | They do not (section 3). The RFC says what holds the rule, and what only makes a breach rarer. |
| Leaving the rules of the repository to review alone. | A public repository cannot take back what was pushed. |
| The site always shows `main`, after 0.1.0 as before. | A guide would describe a command up to one cycle before anybody can install it. Prikk publishes its book on a release tag for the same reason. |
| Two sites: one for the newest release, one for `main`. | Twice the build and two sets of addresses, for readers that the repository already serves. It is looked at again if the delay of the design pages hurts. |
| The book at the root of the site. | The simplest today. If the root is ever wanted for something else, every address of the book moves. Prikk's book moved for that reason. |
| Checking the links of the Markdown files only. | It does not find what the built book breaks: measured, section 3. |

## 14. Risks and open questions

| | Who decides | By |
|---|---|---|
| Whether the guard's pause by stopping the process group disturbs cargo on macOS or Windows. On Linux a build of the workspace was paused in the middle and went on to its end (measured 2026-12-28). On macOS: not tried. On Windows the guard does not pause: the system has no such signal. | The architect, when somebody runs the guard there. | When a developer on such a system asks |
| Whether the patterns of the gate `repo` are too broad to live with. | The architect, from the false alarms that the build of 0.2.0 meets. | 0.2.0 |
| **Characters that hide without being control characters.** The list of section 6.1 escapes what a terminal obeys. It shows U+200B, U+2060, U+00AD and their kind as they are, so in the message for an unknown argument, an argument can look like one that regn knows. **Answered on 2026-12-30 in RFC 002, section 6.4:** the two lists differ. From 0.2.0 the message shows every character outside printable ASCII as an escape. It is built with RFC 002. | The architect, with RFC 002 | 0.2.0 |
| **The lints read one build on one system.** Section 7.3 therefore keeps `cfg` out of shipped code. The first RFC that needs code for one system extends the gate `lint` to that system, and then the rule. | The architect, in that RFC | When such code is needed |
| **Where the lock of the guard lives.** It is a file in the user's runtime folder, or in the system's folder for temporary files. Two environments of one user that name different folders do not see each other's lock, and in a shared folder another user can take the name first: the guard then says that it cannot take the lock, and runs without it. | The architect | When it is observed |
| Whether the gates other than `test` run on macOS and on Windows. Not tried: CI runs `all` on Linux only, and with it the tests of the scripts. | The architect, when somebody needs it. | When a developer on such a system asks |
| **Names that differ only in case.** On a file system that does not tell `A` from `a`, a tool finds a file under a name that the gate does not look for, and of two tracked files whose names differ only in case a checkout keeps one. The gate reads three names without regard to case, because a tool finds each by its name alone: the folder `.cargo`, a file `build.rs` beside a manifest, and the files of exceptions (sections 7.1 and 7.11). It holds no general rule for the rest. The lints and the gates that count run on Linux, which tells the names apart. | The architect | With the first developer on such a system |
| **Whether the host reads a workflow as the gate does.** The gate accepts one plain form (section 7.9). On that form it was compared with a second reader of YAML, over many changed texts of the two workflows, by the reviewer of 2026-12-29 and again after the corrections. No workflow was run on the host to compare the two: the host's reader is not a program that the project can run. | The architect | When a difference is observed |
| **A developer's machine has a configuration of its own.** A gate that runs there also reads the machine's own configuration of Cargo, and the flags that its environment gives the compiler. The gate `deps` fails on the two files of exceptions that its tools would read (section 7.11); no gate reads the rest. CI runs on a machine that holds none of it, and its answer is the one that counts. | The architect | When it is observed |
| At the tag of 0.1.0 the environment of the site stops allowing `main`, so that the setting itself refuses a publication from a branch (section 17). **Decided by the owner on 2026-12-29.** The architect changes the setting when the site of the tag is published. **Done on 2026-12-29:** the environment allows a tag of the form of a version and nothing else. | Decided | With the tag of 0.1.0 |
| Whether the site should go on showing `main` instead (section 13). **Decided by the owner on 2026-12-29: no.** From 0.1.0 the site is published from the release tag. The switch itself was made in the commit that prepared the release. | Decided | With the tag of 0.1.0 |
| **The list of attributes is short.** It holds what the code of 0.1.0 uses and what the next crates plainly need. An attribute such as `inline`, `repr` or `ignore` is refused until an RFC adds it. | The architect, in the RFC that needs one | When code needs one |
| **An attribute macro of a dependency under a name of the list.** No `use` names the three attribute macros of the standard library (section 7.3). A dependency could bring a macro of its own that is named like an attribute of the list, or be given such a name in a `use`, and a derive of its own under the name of a standard trait. Nothing can do so today: the program has no dependency. | The architect, in the RFC that brings the first dependency with a procedural macro | Before that dependency is accepted |
| **A program that is built on a developer's machine holds a path of that machine:** the place of a source file of the standard library, below the builder's home folder (found by the security review of 0.1.0). The catch keeps it out of what regn prints; it is still in the file. 0.1.0 publishes no program. | The architect, in the RFC that first publishes a program: where it is built, how the paths are taken out, and the check of the built file that shows it | Before a program is published |

## 15. Acceptance criteria

1. `python3 -B tools/gate.py all` passes on Linux on a clean checkout, and its last line says so.
2. For every gate of section 6.2 that checks something of its own, which is every gate but `prepush` and `all`, there is a planted fault on which it fails, and the gate `proof` expects the failure and the words that name the fault. The same holds for every lint of section 7.3 and every rule of section 7.7, but for the things that no file of the repository can be: section 12 says which, and what holds them.
3. CI runs on a push and shows: `all` on Linux, with `msrv` in it; `test` on macOS and on Windows.
4. `Cargo.lock` holds the workspace's own crate and nothing else.
5. `regn --version`, `regn --help`, an unknown argument and an output that cannot be written behave as section 6.1 says. The first three are tested on the three systems, the last on Linux.
6. The pages `development.md` and `dependencies.md` describe what was built, and `CONTRIBUTING.md` names the gates.
7. The guard's rules of section 7.10 are tested as functions, and one guarded run on Linux printed its cost.
8. The site shows the book of the tag 0.1.0, published by `docs.yml` from that tag, and a push to `main` no longer publishes.
9. The test of the catch passes: a planted panic gives exit code 1 and regn's own fixed message, and Rust's own message is not printed.

## 16. Boundaries of the implementation

**The builder decides:** the internal structure of the scripts; the wording of their messages, within the glossary; the exact patterns of the gate `repo`, which the review then reads; the names of fixtures.

**Not the builder's to decide:** the lints, and the one attribute that test files carry; the sentence and the exit code of section 7.4; the table of layers; the list of gates and what each holds; adding any dependency, to the program or to the scripts; the lowest Rust version; what CI is permitted to do.

## 17. Release

**0.1.0, "the ground".** Until an RFC designs more, a release is: the version in the workspace; the changelog's section; the security review, which is a page of the book, one for each release; the threat model checked; the gate `all` green in CI on the commit; and the tag that the owner authorizes. No binary and no crate is published. The site is published from the tag. With the tag, the rule for `main` is taken out of the site's environment: the owner decided so on 2026-12-29. The day in the changelog's heading is the day of the tag.

The changelog says that regn can be built and does nothing yet.

## 18. History of this RFC

| Date | Change |
|---|---|
| 2026-12-28 | Proposed. |
| 2026-12-28 | Revised before the first publication, after a review and two more measurements. Four lints are added (string slices, arithmetic, `unreachable!`, a disallowed method), and the text no longer says that lints make a panic impossible. A defect of regn ends with one fixed message and exit code 1 (section 7.4). One line in every test file replaces Clippy's exemptions for tests. The rule that one function starts a process is held by a lint, not by a search of the text. The gate `repo` also fails on a crate that does not inherit the lints, and on `panic = "abort"`. The first version said that `missing_docs` is silent in a program; it is not, and the gate `lint` is now proven for it here. The site and its workflow were added the same day. |
| 2026-12-28 | After a third review, before the first publication: the gate `all` is said to run without `msrv`; `prepush` and `all` are named as gates with no proof of their own; the table of layers is said to hold the crates of phase 1; and the text no longer says that no file names the site's address. |
| 2026-12-28 | **Accepted**, by the owner's word to build it (ADR 0017), and revised with the acceptance from measurements of the same day. Two lints are added, for the printing macros, because `println!` panics when the output cannot be written; an output that cannot be written ends with exit code 1. The texts of the command are fixed, and an argument is shown with its hidden characters escaped. The catch says what it cannot see. A gate `proof` is added: the RFC asked for a test of every planted fault and named no gate that runs it; a proof now runs on a copy of the repository as it is and must name the fault. The gate `repo` refuses every `allow` and `expect` of a lint but the two that this RFC names, and holds a tag to three numbers. `prepush` fails on changes that are not committed. A guard inside a guard does not wait for itself. The planted address comes from a private range: the first text planted one that the gate allows. The site's environment allows release tags since this day. |
| 2026-12-28 | Corrected while unit 001/01 was built. The line that test files carry is an attribute of several lines: `rustfmt` breaks it, so the text no longer calls it one line, and shows it as `rustfmt` writes it. `.gitignore` already keeps the build's folder out. It gains one entry, for the files that Python writes when a script is started without `-B`. |
| 2026-12-28 | Corrected while unit 001/03 was built, each point from writing the check. The gate `repo` reads the name of a file as its text; an entry of the allow list that is no longer needed fails the gate; `panic = "abort"` is refused in a configuration of Cargo as in a manifest; a second configuration of Clippy is refused; the attribute of the one function must stand on a function; the token of a run counts as a secret; a job that the list does not name fails; and `{}` is read as no permission, because the workflow of the site says it so. The gate `book` refuses a reference that starts at the root of the host and a Markdown file of the book that the summary does not name. The gate `rfcs` refuses a folder of a state inside a handoff, as the policy does. `prepush` also checks the crates that depend on a changed crate, and takes `.cargo/` for a change of everything. |
| 2026-12-28 | Corrected while unit 001/04 was built. The gate `prepush` uses the guard as one session and not as one guarded run for each step: the load that a step leaves behind would hold back the next one. The command of a guarded run gets no input. `ionice` is used where the system allows it, and a system that refuses it does not fail the run. The pause was measured on a build on Linux. |
| 2026-12-28 | Corrected while unit 001/05 was built. **The gate `all` holds `msrv`, and CI has no job of its own for it.** The text kept `msrv` out of `all` because it needs a second compiler; but `proof`, which `all` runs, proves `msrv` and needs that compiler anyway. A separate job would have installed it a second time for nothing. `.gitattributes` is added: a checkout changes no file, as in Prikk, because regn will test signed text byte for byte on three systems. |
| 2026-12-28 | Corrected after unit 001/04, from trying an interrupt by hand. **An interrupted gate says neither PASSED nor FAILED, and runs no further step.** Before, `prepush` took an interrupted step for a failed one and went on to the next. The guard and the gate script now end as an interrupted program does. |
| 2026-12-28 | Corrected while unit 001/06 was built. Rule 3 of section 7.11 said that every cargo command of a gate says `--locked`. `cargo fmt` and `cargo audit` take no such option, and a `cargo metadata` that leaves the dependencies out resolves nothing. The rule now says what holds: every command of a gate that resolves dependencies. |
| 2026-12-29 | Corrected after the reading of units 01 to 06 by a reviewer who did not build them (ADR 0017). The reading found one fault that broke a promise and several ways past a gate; the handoff lists every finding and its answer. **`prepush` ran its proof outside the guard:** it now runs every heavy step through it, and a test holds that. **A gate reads a file as the tool that it guards reads it, and fails on what it cannot read with certainty** (section 6.2): the gate `repo` searched the text of a source file and of a workflow, and whoever wrote a forbidden thing in another form passed it. It now reads a source file as the compiler's first step does, and a workflow in its plain block form only. From that follow the rules that are new: every tracked file is a plain file of text; one workspace names every crate; shipped code holds no `cfg`, no `include!` and no attribute `path`, and a test file is exactly defined and never shipped (section 7.3); no configuration of Cargo is tracked (section 7.1), which replaces the search for `panic = "abort"` in one; `panic` may be `unwind` and nothing else. A workflow is held to a list of the events that start it, of the actions that it uses and of what an expression may read, and `continue-on-error` is refused (section 7.9). The text said that no workflow uses the token of its run: the checkout uses it, as every action can. It now says that no workflow names it. `deny.toml` is compared with the policy key by key (section 7.11). The e-mail address in a licence text is no longer exempt, because no licence text here holds one, and no line of the allow list can allow a key or a token. The gate `rfcs` holds every file under `rfcs/` to a place. The guard passes a hang-up and a quit on, stops with its run on a stop from the keyboard, believes its mark only while the lock is held, and keeps a run paused when a reading fails (section 7.10). The workflow of the site reads mdBook's version from `tools/versions` now, and not from the release on. Section 14 gains three open points, and sections 7.3, 7.9, 7.10 and 12 say what is not held. |
| 2026-12-29 | Corrected after a second reading, by another reviewer who had not built the corrections. It found no fault that broke a promise, six ways past a gate that somebody has to want, and nine smaller things; the handoff lists every finding and its answer. Most of the answers are one decision: **a gate accepts a list of forms, and never whatever is left when the forbidden forms are taken away** (section 6.2). The first corrections had refused a list of forms of a workflow, and an anchor with a name outside that list passed. A workflow is now read in one plain form whose lines form one tree, and every other form is refused (section 7.9). A manifest holds what a list names (section 7.1): that replaces the searches for a target, for `build`, for `exclude` and for a package at the root. A build script needs no line in a manifest, so the gate fails on the file itself. Shipped code defines no macro, and brings in no file under another name (section 7.3): measured, eight of the thirteen Clippy lints are silent on what a macro of the crate writes. A tracked file begins with no byte order mark. The gate `deps` names its policy file and does not run beside a second file of exceptions (section 7.11); the gate `layers` asks Cargo where each crate stands. The list of what a workflow may do holds one commit for each action; no expression stands in the matrix; `shell:` is a script; and an expression may read `github.ref_type`, which the edit of `docs.yml` for 0.1.0 needs. The reader of Markdown outside the book is said to be what it is: a check of links against slips, with a list of forms that it refuses (section 6.2). The text had said that it reads a block of code as CommonMark fences it, and it did not. The guard asks `nice` for the difference to 19, because 19 was not what it got from a terminal with a priority of its own; its mark names its run; and a sentence that it cannot say ends neither the guard nor the run (section 7.10). Section 3 gains what was measured for all of this, section 12 says what a planted fault proves and what a test does, and section 14 gains three open points. |
| 2026-12-29 | Corrected after a third reading, which the owner asked for before the tag: a reviewer who had built none of it read the answers to the second. Every answer held. One way past a gate was left, older than those answers: **an attribute that sets a lint to `warn` switches it off**, and the rule looked for `allow` and `expect` alone. **A source file now holds the attributes of a list** (section 7.3), no `use` gives an attribute of the standard library another name, and the gate holds the edition and `publish = false` by their value (section 7.1). A file that Git is told not to look at is a finding, a list in a list is refused in its block form as well, a link in a Markdown file is read from the end of its words, and the word `permissions` in a name is no longer refused. Section 3 holds what was measured, section 13 what was not taken, and section 7.10 two more things that the guard cannot do. | The third reading, of 2026-12-29: the handoff lists every finding and its answer. |
| 2026-12-29 | **The owner decided how the site is published** (section 7.9): from 0.1.0 on a release tag, and with that tag the environment of the site stops allowing `main`. Two things are added so that the site cannot mislead: the job that builds it runs the gate `repo`, and a tag is the version of its commit; and the first page of the book names the release that its pages belong to. The open point on the patterns of the gate `repo` no longer names a span of time. | The owner's decisions of 2026-12-29, and the architect's check of them before acting: a site that stands still between two releases must say so, and a tag that publishes must be the release that it names. The schedule holds no calendar (ADR 0018). |
| 2026-12-29 | Corrected after the third reviewer read the answers to its own findings, and approved them on three conditions. A file in a merge conflict is said to be that, and no longer a file that Git is told not to look at. The workspace names a version of three numbers (section 7.1). The first page names the version where a reader sees it, and says where the newer state is. `should_panic` belongs to a test file, and two words of an attribute are two words. Two open points are new (section 14): an attribute macro of a dependency under a name of the list, and the path of the building machine in a built program, which the security review of the release found. | The second look of the third reviewer, of 2026-12-29: conditionally approved. The handoff lists the conditions and their answers. |
| 2026-12-29 | **Implemented in 0.1.0.** The commit of the release moves this RFC to `rfcs/done/`, makes the edit of the site's workflow (section 7.9), and brings the security review of the release, which found the path of the building machine in a built program (section 14). The release is the tag `0.1.0`, which the owner authorized on the same day. | Unit 07 of the handoff. |
| 2026-12-29 | **0.1.0 is tagged.** The site's workflow published the book from the tag, the site shows the book of the tag, and its first page names the release: criterion 8 of section 15 is shown. On the tag, every gate passed on Linux and the tests passed on Windows; the job for macOS was cancelled twice by the service, which had no machine for it, and passed at its third start; the tests on macOS had passed on the same commit in the run on `main` before the tag was made. The environment of the site no longer allows `main` (section 14). | The owner's authorization of the tag, and the owner's decision on the site. |
| 2026-12-30 | The open point of section 14 on characters that hide is answered in RFC 002, section 6.4, and is built with it. Nothing that 0.1.0 does is changed by this row. | RFC 002's open point of the same name was closed. |
