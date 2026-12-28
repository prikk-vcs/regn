# RFC 001 — The ground

**Status.** Proposed
**Tracks.** Roadmap release 0.1.0. Requirements PU-8, SEC-4, SEC-8, SEC-9, OPS-4, UX-5. Decision records 0001, 0015.
**Touches.** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`, `crates/regn/`, `tools/`, `.github/workflows/ci.yml`, `.github/workflows/docs.yml`, `docs/book.toml`, `docs/src/project/development.md`, a new page `docs/src/project/dependencies.md`, `CONTRIBUTING.md`, `CHANGELOG.md`.

| | |
|---|---|
| **Author** | The architect |
| **Date** | 2026-12-28 |
| **Depends on** | The owner's authorization of the foundation. A development team, or the owner's decision on who builds this ([OQ-13](../../docs/src/project/open-questions.md)). |
| **Decision records** | None is added. This RFC turns [ADR 0015](../../docs/src/adr/0015-the-shared-rules.md) into checks. |

## 1. In brief

This RFC builds what every later change stands on, and nothing that a user would notice: a Cargo workspace with its lints, one script that runs the gates, a guard for heavy runs, CI, the build of the book with a check of its links, the rule for when the site is published, a policy for dependencies, and the mechanics of a release.

It delivers a `regn` command that prints its version and its help. **The program has no dependency.**

Every gate is delivered together with a proof that it can fail. **A defect of regn itself never looks like an answer:** it ends with one fixed message and exit code 1.

## 2. Problem and motivation

regn has documents and no code. The first line of code decides habits that are costly to change later: where tests live, what the compiler forbids, what a dependency must show before it is taken, what runs before a push and what runs in CI. The owner's projects share rules for all of these ([ADR 0015](../../docs/src/adr/0015-the-shared-rules.md)). A rule that no check holds erodes. This RFC gives each rule a check.

## 3. What is true today

*Measured* means: run by the architect on 2026-12-28, on Linux, on scratch workspaces, with cargo 1.101.0 and Clippy 0.1.101, and for the lowest Rust version with 1.85.1.

**Read**

| Fact | Known |
|---|---|
| The repository holds documents only. | measured |
| Prikk's workspace uses Rust 2024, resolver 3 and `rust-version = "1.85"`. Its workspace lints forbid `unsafe` code and deny `unwrap`, `expect` and unchecked indexing. One crate, which wraps calls to the operating system, does not inherit them and repeats them without the first. The program that Prikk ships parses its arguments itself. | read: Prikk's manifests |
| Planeter declares `rust-version = "1.89.0"`, builds with one pinned compiler in CI and for releases, pins every CI action by its commit, and runs `cargo deny` with an empty list of ignored advisories. | read: Planeter's manifests and workflows |
| The owner set up the site of the project on 2026-12-28: its content comes from a workflow, and its environment allows publication from the branch `main` only. | read: the repository's settings, 2026-12-28 |
| The workflow `docs.yml` publishes the site since the foundation: the book at `docs/` below the site's address, and one page at the root that leads there. It runs on a push to `main` that changes `docs/`. | read: the workflow |

**Measured: the lints**

| Fact |
|---|
| A workspace with the lints of section 7.3 passes the lint run and its tests, and `cargo check --workspace --all-targets` passes on Rust 1.85.1 without a warning. |
| Planted in shipped code, each of these makes the lint run fail: `unwrap`; an index; a slice of a string; an addition, a division and a remainder of integers; `panic!`; `unreachable!`; an `unsafe` block. `#![allow(unsafe_code)]` is refused, because the lint is at `forbid`. |
| **These pass the lint run:** `assert!`, and calls of the standard library that panic on a wrong index or length, such as `Vec::remove`, `split_at`, `swap` and `copy_from_slice`. |
| **A crate whose manifest lacks `[lints] workspace = true` is held by none of the workspace's lints:** the lint run passed with an unchecked index in it. Cargo 1.101.0 prints a warning for such a manifest and goes on. |
| With no exemption for tests in `clippy.toml`, the lints for `unwrap`, `expect`, indexing, string slices, arithmetic, `panic!`, `unreachable!` and the disallowed method each fire in a module of tests and in a file under a crate's `tests/` folder. **One `#![allow(…)]` line at the top of the file silences them there**, in both places. `dbg!` in such a file still fails the run. |
| Clippy's own exemptions for tests (`allow-unwrap-in-tests` and its like) cover `#[test]` functions and `#[cfg(test)]` modules. They do not cover a helper function in a file under `tests/`. |
| `std::process::Command::new`, named in `clippy.toml` as a disallowed method, is found through a renamed import, a renamed module, a qualified path and a function value. One `#[allow(clippy::disallowed_methods)]` on a function permits it there. |
| `missing_docs` asks for a doc line at the top of every crate: a library, a program, and each file under a `tests/` folder, which is a crate of its own. It asks for documentation of a public item of a library and of a public item at the root of a program. It did not ask for one on an item in a private module of a program. |
| **A panic inside a library, caught at the top of the program, with a panic hook that prints nothing:** the program printed one sentence of its own and ended with exit code 1. **Under `panic = "abort"`** the same program ended with 134 and printed nothing. |
| `cargo metadata --no-deps` lists every package of the workspace with its dependencies. |

**Measured: the book** (mdBook 0.5.4)

| Fact |
|---|
| mdBook ends with **success** after the warning for an HTML tag that is never closed, and the reader does not see the text. It fails on a page that the summary names and that does not exist. |
| mdBook renders a page named `README.md` as `index.html`, and turns a link to `README.md` into a link to `README.html`, which does not exist. Such a link leads somewhere in the repository and nowhere in the built book. On this book it was so, and the page was renamed. |
| mdBook writes a base address into its page for "not found" only. The environment variable `MDBOOK_OUTPUT__HTML__SITE_URL` sets it. |

Not tried: anything on macOS or Windows; `cargo deny` and `cargo audit` against regn's own lock file, which does not exist yet; publication of the site from a tag.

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
| `regn --help`, or no argument | A short text: what regn is, that this version has no commands yet, and where the documentation is. On standard output. | 0 |
| anything else | On standard error: what was not understood, and `regn --help`. | 2 |
| *(a defect of regn itself: a panic)* | On standard error: one fixed message of regn's own (section 7.4). | 1 |

The exit codes follow requirement UX-5 from the first day: 0 for "it holds", 1 for "it does not", 2 for a command that was not understood. In 0.1.0 only a defect of regn exits with 1.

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
| `deps` | no dependency breaks the policy: `cargo deny check`, then `cargo audit` | a dependency with a licence that is not allowed, in a fixture |
| `layers` | no crate depends on a crate that the table of layers forbids | a fixture workspace with a forbidden dependency |
| `repo` | the rules of the repository hold (section 7.7) | one planted fault for each rule |
| `book` | the book builds and mdBook prints no warning; **in the built pages**, every relative link leads to a file of the book and every fragment to an id that the page holds; no page of the book leads out of the book by a relative path; and every relative link in every other tracked Markdown file leads to a file that exists | a link to a page that does not exist; a link to a page named `README.md`; an HTML tag that is never closed; a link from the book to a file beside it |
| `rfcs` | the RFC folder follows its policy (section 7.8) | an RFC whose status does not match its folder |
| `prepush` | what a developer runs before a push (section 7.9) | none of its own: it runs other gates |
| `all` | every gate from `fmt` to `rfcs`, in this order, without `msrv`, which needs a second compiler and runs as a job of its own | none of its own: it runs other gates |

The last line of every run is `gate NAME: PASSED` or `gate NAME: FAILED`, with the commit and whether the working tree was clean. The exit code is 0 or 1. A gate that needs a tool that is missing, or present in another version than `tools/versions` names, **fails** and says which tool. It never skips.

### 6.3 The guard for heavy runs

```text
python3 -B tools/heavy.py -- COMMAND…
```

It runs the command at the lowest priority, on at most half of the cores, one heavy run at a time on the machine, and pauses it when the processor is too hot. At the end it prints how long the run took, how long it was paused, and the highest temperature it saw. Section 7.10 gives the rules.

## 7. Design

### 7.1 The workspace

```text
Cargo.toml            the workspace: shared package data, lints, every dependency declared once
Cargo.lock            committed
rust-toolchain.toml   the compiler for developers, CI and releases
clippy.toml           the one call that only one function may make
deny.toml             licences, advisories, sources
crates/
  regn/               the command
tools/
  gate.py             the gates
  heavy.py            the guard for heavy runs
  versions            the versions of the tools that are not part of Rust
  fixtures/           the planted faults that prove the gates
.github/workflows/
  ci.yml              the gates, on every push and pull request
  docs.yml            publishes the site; it exists since the foundation
```

**A crate arrives with the RFC that needs it.** This RFC creates `regn` alone. The table of layers in section 7.6 already names the crates that the [architecture](../../docs/src/design/architecture.md) plans for phase 1, so that the first of them cannot arrive in the wrong place. The crates of a host, which the architecture marks *later*, enter the table with the RFC that brings them.

**Shared package data:** version `0.1.0`; edition 2024; resolver 3; licence Apache-2.0; author nabbisen; the repository's address; and **`publish = false`**, until the owner decides OQ-10.

### 7.2 The compiler

- **One compiler for developers, CI and releases**, named in `rust-toolchain.toml` by its exact version, with `rustfmt` and `clippy`. It is the newest stable release on the day the workspace is created. It is moved on purpose, at the start of a cycle, in a commit of its own.
- **The lowest Rust version is 1.85**, stated as `rust-version` in the workspace. It is Prikk's own, so that whoever can build Prikk can build regn. The gate `msrv` proves it. Raising it is a decision that the changelog records under *Upgrading*.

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
```

and in `clippy.toml`, the one entry that section 7.6 explains:

```toml
disallowed-methods = [
    { path = "std::process::Command::new", reason = "only one function of regn-prikk starts a process" },
]
```

The gate `lint` passes `-D warnings`, so a warning is an error there.

**Every crate inherits them:** its manifest says `[lints] workspace = true`. A crate without that line is held by none of them (section 3), so the gate `repo` fails on a manifest that lacks it.

**What the lints hold, and what they do not.** They take away the common ways in which code stops on its input: `unwrap`, `expect`, an index, a slice of a string, arithmetic that overflows or divides by zero, `panic!`, `unreachable!`, `todo!`, `unimplemented!`. They do not take away every way: `assert!` is not among them, and many calls of the standard library panic on a wrong index or length (section 3). So the rule that **shipped code never panics on input** (requirement SEC-4) is held by three things together:

1. these lints;
2. from RFC 002 on, tests that run every reader over mutated and truncated input and fail on a panic;
3. the catch at the top of the program (section 7.4), which makes sure that a panic which still happens is never taken for an answer.

**Test code may panic, and says so in one line.** A *test file* is a file named `tests.rs`, or any `.rs` file under a folder named `tests`. **Every test file holds this line before its first item, and no other file holds it:**

```rust
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::string_slice, clippy::arithmetic_side_effects, clippy::panic, clippy::unreachable, clippy::disallowed_methods)]
```

`clippy.toml` holds no exemption for tests. One rule then covers a module's tests and a crate's `tests/` folder alike (section 3). `dbg!`, `todo!` and `unimplemented!` are left out of the line on purpose: they are leftovers in a test as anywhere else.

The gate `repo` holds both halves of that rule. **No other `allow` of a lint of this section is permitted anywhere, with one exception:** the function that starts `prikk` (section 7.6).

**`missing_docs`** asks for a doc line at the top of every crate, a file under `tests/` included, and for documentation of what a crate makes public (section 3). The gate `lint` is proven for it by a crate without its doc line.

### 7.4 A defect never looks like an answer

A panic in shipped code is a defect of regn. It must not look like a result, and it must not print what Rust prints.

- **The entry of the program catches it.** Everything the program does runs inside one `std::panic::catch_unwind`.
- **A panic hook replaces Rust's own message.** That message can hold a piece of the input and a path of the machine that built the program.
- **regn prints one fixed message on standard error,** and in it the name of the source file and the line where it stopped, without any folder: "regn: an internal fault (FILE:LINE). This is a defect of regn, not of your input. Please report it: ADDRESS."
- **The exit code is 1.** A check that could not finish is never a pass, and a program that reads regn's exit code sees one of the same three numbers as always.
- **No profile sets `panic = "abort"`.** Under it the program ends with a signal and says nothing (section 3). The gate `repo` fails on such a line.

The catch is one function that takes what to run and where to write. A test gives it something that panics.

### 7.5 Where tests live

- A module's tests are in a file of their own: `foo.rs` has `foo/tests.rs`, declared as `#[cfg(test)] mod tests;`. No `#[test]` stands in a file that is not a test file.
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

**One further rule of the layers is held by a lint: shipped code starts a process in one place only, the function of `regn-prikk` that starts `prikk`.** `clippy.toml` names `std::process::Command::new` as a disallowed method (section 7.3). That one function carries `#[allow(clippy::disallowed_methods)]`, and the gate `repo` fails on a second such line outside a test file, and on one outside `regn-prikk`.

*Why a lint and not a search of the text:* a search for the name misses a renamed import; the lint follows the name to what it means (section 3). *Why this is enough today:* `unsafe` code is forbidden and the program has no dependency, so the standard library's `Command` is the only way to start a process. What a dependency may start is measured before it is taken (section 7.11).

The table is data inside `tools/gate.py`, with a comment that names the architecture's section 5 as its source. Changing it is a change of the architecture and needs an RFC.

### 7.7 The rules of the repository

The gate `repo` reads the files that Git tracks and fails on:

| Rule | What is looked for |
|---|---|
| Nothing private is committed. | A home directory path; the name of a folder that the project keeps out of Git; an e-mail address other than one in a licence text; an IPv4 or IPv6 address other than a documentation range; a hardware address; a line that looks like a private key or a token. |
| No `mod.rs`. | A file of that name. |
| Tests in test files. | `#[test]` in a file that is neither `tests.rs`, nor under a folder `tests/`. |
| Every crate inherits the workspace's lints. | A crate's manifest without `[lints] workspace = true`. |
| The `allow` line of section 7.3 is where it belongs, and nowhere else. | Its absence from a test file, and its presence in any other file. Any other `allow` of a lint of section 7.3, but for the one of section 7.6. |
| A panic can be caught. | `panic = "abort"` in a manifest. |
| One function starts a process. | `allow(clippy::disallowed_methods)` outside a test file: a second one, or one outside `regn-prikk`. |
| CI actions are pinned. | A `uses:` in a workflow that is not followed by a full commit id. |
| A workflow may do what section 7.9 lists, and nothing more. | A workflow without `permissions:` at its top. A permission that the list of section 7.9 does not hold for that file and that job. A use of `secrets.` anywhere. |
| No release tag starts with a letter. | Tags of the repository. |
| Every dependency is declared once. | A dependency in a crate's manifest that does not say `workspace = true`. |

The patterns for private things are deliberately broad. A false alarm is answered by a line in an allow list inside the script, with its reason, and a review sees that line.

**The gate's own material is the one exemption.** The planted faults under `tools/fixtures/` must look like what the gate forbids. The gate skips that folder when it reads the repository, and reads it only to prove itself. Everything planted there is made up: a user name that nobody has, an address from a range kept for documentation, a key that was never a key. The script holds its patterns as patterns, and never an example of the real thing.

### 7.8 The RFC folder

The gate `rfcs` checks what the lifecycle policy names as invariants: every RFC file is named `NNN-slug.md`; its `**Status.**` matches its folder; no number appears twice; `rfcs/README.md` lists every RFC at its current path and nothing that does not exist; every folder under `rfcs/handoffs/` belongs to an RFC.

### 7.9 What runs where

The house rule: CI is the full matrix, and a developer's machine runs only what the change touches.

| Where | What |
|---|---|
| **Before a push:** `gate.py prepush` | `fmt`; `lint` and `test` for the crates that the change touches, found from the difference to the remote `main`, and for the whole workspace when a manifest, the lock file, `tools/` or `.github/` changed; `repo`; `rfcs`; and `book` when a Markdown file changed. It runs the two cargo steps through the guard. |
| **CI, on every push and pull request** | `all`, on Linux. `test` on macOS and on Windows as well, because the tool is to run there (requirement OPS-4). `msrv` as a job of its own. |
| **The site** | `docs.yml` builds the book and publishes it. Below. |
| **A release** | Section 17. |

**CI is built so that it cannot be turned against the project:** every action is pinned by its commit; no workflow uses a secret; the compiler comes from `rustup` and `rust-toolchain.toml`, and the other tools are installed at the versions that `tools/versions` names. What each workflow may do is a list, and the gate `repo` holds it:

| Workflow | Job | Permissions |
|---|---|---|
| `ci.yml` | every job | `contents: read` |
| `docs.yml` | `build` | `contents: read`, `pages: read` |
| `docs.yml` | `deploy` | `pages: write`, `id-token: write`: the two that publication needs. It cannot write to the repository. |

**The site.** Its layout is fixed: **the book at `docs/` below the site's address, and one page at the root** (`docs/landing/`) that leads there. The root can become something else one day without any address of the book changing. The build does not fix the address of the site: the workflow reads it from the repository's setting and gives it to mdBook, so no file that the build reads holds it. Pages for people name the address as a link (`README.md`, `ROADMAP.md`, `CHANGELOG.md` and the working page of the book). Those links are changed by hand if the address ever changes.

**When the site is published** (proposed):

- **Until 0.1.0:** on every push to `main` that changes `docs/`. There is no program yet that a page could misdescribe, and the foundation is meant to be read.
- **From 0.1.0:** on a release tag, and no longer on a push to `main`. **The site then says what the newest release does, and never describes a program that nobody has.** A manual run publishes the tag that it is started on. The check of every push is the gate `book` in `ci.yml`.

The change is one edit of `docs.yml`, made in the commit that 0.1.0 is tagged on: the trigger, and the condition of the job `deploy`. From then on the workflow also takes mdBook's version from `tools/versions`.

### 7.10 The guard

The rules are the house rules for a developer's machine. They do not apply in CI.

1. **Lowest priority:** `nice -n 19`, and `ionice -c 3` where the system has it.
2. **At most half of the cores,** for builds and for tests: the guard sets `CARGO_BUILD_JOBS` and `RUST_TEST_THREADS`, unless a lower value is already set.
3. **One heavy run at a time.** Before starting, the guard reads the load average. While it is above half of the cores, the guard waits and says so. It also holds a lock for the time of the run, so that two guarded runs of the same user never overlap.
4. **Heat.** The guard reads the processor's temperature before the run and every few seconds during it. At **85 °C** it pauses the run by stopping its process group; under **70 °C** it lets it go on. It never ends a run for heat. Lower limits can be set by an environment variable; higher ones are refused. Where no sensor can be read, it says so once and goes on.
5. **A run that stalls is reported.** A run that uses no processor time for five minutes is named as stalled, with what the guard knows. The guard does not end it; the person does.
6. **The cost is printed:** the duration, the time spent paused, and the highest temperature.

On macOS and Windows the guard does what the system allows and says what it could not do.

### 7.11 Dependencies

The policy becomes the page `docs/src/project/dependencies.md`, with a ledger of what was accepted and a ledger of what was turned down.

1. **A dependency is a decision.** It is proposed in an RFC, or in a unit that an RFC names, with what was measured: the crates it adds to the lock file, their licences, their `unsafe` code, their build scripts and procedural macros, whether they start a process or open a connection, who maintains them, and what regn would have to write without it.
2. **Every dependency is declared once**, in the workspace, and a crate inherits it.
3. **The lock file is committed**, and every cargo command of a gate says `--locked`.
4. **No standing exception to an advisory.** The list of ignored advisories in `deny.toml` is empty and stays empty. A new advisory is the first work of whoever sees it.
5. **Licences** come from an allow list in `deny.toml`. It starts with Apache-2.0 and MIT, and grows by decision.
6. **Sources:** the public registry only. No dependency on a Git repository or a path outside the workspace.
7. **What was turned down is written down**, so that it is not proposed again without new facts.

**The first entry of the ledger of what was turned down: a library for parsing arguments.** The command's surface is small and its messages are part of the design. regn parses its arguments itself, as Prikk does. This is looked at again if the surface grows beyond what a table of commands can describe.

## 8. Data, state and lifecycle

Nothing is stored. `tools/versions` is a plain file of `name = version` lines for `mdbook`, `cargo-deny` and `cargo-audit`. The compiler's version lives in `rust-toolchain.toml`, and the lowest Rust version in `Cargo.toml`: each fact has one home.

## 9. Compatibility and migration

Nothing exists that could break.

## 10. Security and privacy

- **T-21, the supply chain.** This RFC builds control C-21 of the [threat model](../../docs/src/design/threat-model.md): no dependency in the shipped program; a locked build; advisories with no standing exception; pinned CI actions; no secret in any workflow; and a list of what each workflow may do, held by a gate.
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
- Every gate: one run that passes on the repository, and one that fails on its planted fault. The gate `lint` has one planted fault for each lint of section 7.3, and the gate `repo` one for each rule of section 7.7. The faults live under `tools/fixtures/`, each in a folder named after the gate, and a test of the script runs each gate against its fixture and expects `FAILED` and exit code 1. *holds: SEC-9, PU-8.*
- The guard: its decisions (how many cores, when to wait, when to pause, what to refuse) are functions that take the numbers as arguments, and are tested without running anything heavy.
- The scripts use Python's standard library only.

## 13. Alternatives considered

| Alternative | Why not |
|---|---|
| The gates as a Rust program in the workspace (`xtask`). | The gates must run before the workspace builds, and must be able to say why it does not. A script with no dependencies can. |
| The gates as shell scripts. | They are to run on Windows as well. |
| No pinned compiler: the newest stable everywhere. | Lints change with the compiler. A gate that passes on one machine and fails on another teaches people to distrust it. |
| The lowest Rust version as Planeter's, 1.89.0. | Nothing in the first phase needs it. It is raised when a dependency of the host does. |
| A library for parsing arguments. | Section 7.11. |
| Clippy's own exemptions for tests, in `clippy.toml`. | They exist for some of the lints and not for others, and they do not reach a helper function under `tests/` (section 3). One line in every test file covers every case by one rule. |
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
| Whether the guard's pause by stopping the process group disturbs cargo on macOS or Windows. Not tried. | The architect, from the builder's measurement. | The unit that builds the guard |
| Whether the patterns of the gate `repo` are too broad to live with. | The architect, after the first weeks of use. | 0.2.0 |
| Who builds this RFC (OQ-13). | The owner | T0 |
| Publication from a tag needs a rule for release tags in the site's environment, which allows `main` only today. Without it the first publication from a tag is refused. | The owner, in the repository's settings | Before 0.1.0 is tagged |
| Whether the site should go on showing `main` instead (section 13). | The owner, with this RFC | Acceptance |

## 15. Acceptance criteria

1. `python3 -B tools/gate.py all` passes on Linux on a clean checkout, and its last line says so.
2. For every gate of section 6.2 that checks something of its own, which is every gate but `prepush` and `all`, there is a fixture on which it fails, and a test that expects the failure. The same holds for every lint of section 7.3 and every rule of section 7.7.
3. CI runs on a push and shows: `all` on Linux; `test` on macOS and on Windows; `msrv`.
4. `Cargo.lock` holds the workspace's own crate and nothing else.
5. `regn --version`, `regn --help` and an unknown argument behave as section 6.1 says, on the three systems.
6. The pages `development.md` and `dependencies.md` describe what was built, and `CONTRIBUTING.md` names the gates.
7. The guard's rules of section 7.10 are tested as functions, and one guarded run on Linux printed its cost.
8. The site shows the book of the tag 0.1.0, published by `docs.yml` from that tag, and a push to `main` no longer publishes.
9. The test of the catch passes: a planted panic gives exit code 1 and regn's own fixed message.

## 16. Boundaries of the implementation

**The builder decides:** the internal structure of the scripts; the wording of their messages, within the glossary; the exact patterns of the gate `repo`, which the review then reads; the names of fixtures.

**Not the builder's to decide:** the lints, and the one line that test files carry; the sentence and the exit code of section 7.4; the table of layers; the list of gates and what each holds; adding any dependency, to the program or to the scripts; the lowest Rust version; what CI is permitted to do.

## 17. Release

**0.1.0, "the ground".** Until an RFC designs more, a release is: the version in the workspace; the changelog's section; the security review; the threat model checked; the gate `all` green in CI on the commit; and the tag that the owner authorizes. No binary and no crate is published. The site is published from the tag.

The changelog says that regn can be built and does nothing yet.

## 18. History of this RFC

| Date | Change |
|---|---|
| 2026-12-28 | Proposed. |
| 2026-12-28 | Revised before the first publication, after a review and two more measurements. Four lints are added (string slices, arithmetic, `unreachable!`, a disallowed method), and the text no longer says that lints make a panic impossible. A defect of regn ends with one fixed message and exit code 1 (section 7.4). One line in every test file replaces Clippy's exemptions for tests. The rule that one function starts a process is held by a lint, not by a search of the text. The gate `repo` also fails on a crate that does not inherit the lints, and on `panic = "abort"`. The first version said that `missing_docs` is silent in a program; it is not, and the gate `lint` is now proven for it here. The site and its workflow were added the same day. |
| 2026-12-28 | After a third review, before the first publication: the gate `all` is said to run without `msrv`; `prepush` and `all` are named as gates with no proof of their own; the table of layers is said to hold the crates of phase 1; and the text no longer says that no file names the site's address. |
