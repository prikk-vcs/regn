# Unit 001/02 — The gates that build, and the proof

| | |
|---|---|
| **RFC** | [RFC 001](../../accepted/001-the-ground.md), sections 6.2, 7.2, 7.3, 7.6, 7.11, 8 and 12. |
| **Requirements** | PU-8, SEC-8, SEC-9. |
| **Depends on** | 001/01. |

## Purpose

The script `tools/gate.py` with the gates that run cargo — `fmt`, `lint`, `test`, `msrv`, `doc`, `deps`, `layers` — and the gate `proof`, which shows that each of them fails on a planted fault.

## Background

A planted fault proves a gate only if the gate runs on **the workspace as it is**. A fixture that carried its own copy of the lints would go on passing after the real lints were taken out. So a proof copies the repository, plants one fault in the copy, and runs the real gate on the copy.

## Change scope

Created: `tools/gate.py`, `tools/versions`, `deny.toml`, `tools/fixtures/` with a folder for each gate of this unit, `tools/tests/`.

## Not in scope

The gates `repo`, `book`, `rfcs`, `prepush` and `all`: unit 03. The guard: unit 04.

## What to build

**The call.** `python3 -B tools/gate.py NAME [--root DIRECTORY]`, from anywhere: the script finds the repository from its own place. An unknown name, or no name, prints the list of gates and ends with exit code 2.

**What every gate prints.** A first line `== gate NAME`. Each command before it runs, on a line that starts with `$ `. Each finding of its own on a line `NAME: WHERE: WHAT`. The last line:

```text
gate NAME: PASSED (commit 0123456789ab, clean tree)
gate NAME: FAILED (commit 0123456789ab, tree with changes)
gate NAME: FAILED (no commit)
```

The commit is its first twelve characters. The exit code is 0 for `PASSED` and 1 for `FAILED`. An error of the script itself is a failure of the gate, with the last line as always: a gate never ends without its last line, unless it is interrupted. An interrupted run prints `gate: interrupted. Nothing is said about the gate.` and ends as an interrupted program does (added with unit 04).

**Tools.** `tools/versions` holds `name = version` lines for `mdbook`, `cargo-deny` and `cargo-audit`. A gate that needs one asks it for its version and fails where the tool is missing or says another version. A gate that builds fails where `rustc --version`, asked in the root, does not name the version of `rust-toolchain.toml`. The script fails at once on a Python older than 3.11.

**The gates.**

| Gate | What it runs |
|---|---|
| `fmt` | `cargo fmt --all --check` |
| `lint` | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| `test` | `cargo test --workspace --locked` |
| `msrv` | It reads `rust-version` from the workspace. It fails with the command to install it where `rustup` does not list that toolchain. Then `rustup run VERSION cargo check --workspace --all-targets --locked --target-dir target/msrv`. |
| `doc` | `cargo doc --workspace --no-deps --locked`, with `RUSTDOCFLAGS=-D warnings` |
| `deps` | `cargo deny --locked check`; `cargo audit --deny warnings`; and from `cargo metadata --locked`: every package that comes from no registry lies inside the workspace's folder. |
| `layers` | From `cargo metadata --no-deps`: every crate of the workspace is named in the table of section 7.6, and depends only on what its row allows. A dependency for tests or for a build script counts as any other. |

`lint` and `test` can be asked for some crates only. The gate `prepush` of unit 03 uses that; the command line does not offer it.

**`deny.toml`.** Advisories: no entry is ignored, and a yanked crate is refused. Licences: Apache-2.0 and MIT are allowed, and an allowed licence that nothing uses is not reported. Bans: two versions of one crate are refused; a dependency by path inside the workspace is allowed. Sources: an unknown registry and any Git repository are refused.

**The table of layers** is data at the top of the script, with a comment that names the architecture's section 5 and the RFC's section 7.6 as its source.

**The gate `proof`.**

1. It runs the tests under `tools/tests/` with `python3 -B -m unittest`.
2. For each case `tools/fixtures/GATE/CASE/`, it copies the repository to `target/proof/GATE/CASE/`: every file that Git tracks, and every file that is neither tracked nor ignored. It makes the copy a Git repository of its own and adds the files. Then it plants the case, runs `gate.py GATE --root` on the copy, and holds three things: exit code 1, the last line `gate GATE: FAILED`, and the text of the file `expect` somewhere in the output.
3. A copy whose case held is removed. A copy whose case did not hold stays, and the gate says where.

A case is a folder:

| Entry | Meaning |
|---|---|
| `add/` | Files that are copied over the copy of the repository. |
| `append/` | Files whose text is added to the end of the file of the same path. |
| `tags` | Names of tags that are made in the copy, one on a line. |
| `relock` | If present, the lock file of the copy is made again after planting, for a case that plants a crate. |
| `expect` | One line: the words that the failing run must print. |

**The cases of this unit.**

| Gate | Cases |
|---|---|
| `fmt` | a line that is not formatted |
| `lint` | one for each lint of section 7.3: fifteen |
| `test` | a test that fails |
| `msrv` | a call that is newer than the lowest Rust version |
| `doc` | a link in a documentation comment that leads nowhere |
| `deps` | a crate with a licence that is not allowed; a tool in another version than `tools/versions` names |
| `layers` | a crate that depends on what its row forbids; a crate that the table does not name |

A fault for a lint is one public function with its doc line, appended to `crates/regn/src/main.rs`. Appended text is used wherever it can be: a file that is replaced whole goes stale when the real one changes.

## Boundaries

`gate.py` reads everything from the root that it is given, `tools/versions` and the toolchain file included. It writes only below `target/`.

## Tests

- The cases above, through the gate `proof`.
- `tools/tests/`: the check of the layers, and the check for a path outside the workspace, as functions over prepared data; the reading of `tools/versions`; the form of the last line; and **a case in which nothing is planted, which `proof` must report as not proven.** *holds: SEC-9, PU-8.*

## Documentation

`docs/src/project/development.md` gains the section on the gates: how each is called and what it holds.

## Compatibility

Linux, macOS and Windows: no call to a shell, no path with a fixed separator, and text read and written as UTF-8.

## Security and privacy

- T-21: `deny.toml` and the gate `deps` are part of control C-21.
- The script starts programs by a list of arguments, never through a shell, and never one whose name comes from a file of the repository.

## Not allowed

- A gate that skips where a tool is missing.
- A proof that is content with "it failed": it holds the words too.
- A fixture that carries its own copy of the lints, the table or the policy.

## Known risks

- `deps` needs the network, for the advisory database. Without it the gate fails, and says so.
- A case that replaces a whole file goes stale. Its proof then fails for the wrong words, loudly, and the case is renewed.

## Acceptance criteria

1. Each gate of this unit passes on the repository, and its last line says so.
2. `python3 -B tools/gate.py proof` passes: every case of this unit fails its gate and names its fault.
3. Taking one lint out of the workspace's manifest makes `proof` fail, and it names the case of that lint. Shown once, by hand, and taken back.
4. Renaming a needed tool away makes its gate fail with the tool's name. Shown once, by hand.

## Evidence to bring back

The last line of each gate; the output of `proof`; the two demonstrations of criteria 3 and 4; the time that `proof` takes.

## Corrected after the reading of the whole

On 2026-12-29 RFC 001 was changed after the reading of units 01 to 06 (the handoff's section 7). Where this unit says otherwise, the RFC holds:

- **The file `expect` may hold several lines**, and the failing run must print each. The words name the planted thing, and not only the kind of failure.
- **A further instruction of a case, `not-text`:** names of files to each of which a NUL byte is added. `append/` adds byte for byte.
- **A file under `tools/fixtures/` that belongs to no case fails the proof**, and so does a second proof in the same folder.
- **The gate `deps` also compares `deny.toml` with the policy**, key by key, and has a planted exception for it.

## Corrected after the second reading

On 2026-12-29 RFC 001 was changed again, after a second reading of the corrections (the handoff's section 7). Where this unit says otherwise, the RFC holds, in its sections 6.2, 7.1 and 7.11:

- **The gate `layers`** also asks Cargo where each crate of the workspace stands, and where each dependency by a path leads. One that is not a crate's own folder under `crates/` fails it.
- **The gate `deps`** names the policy file to `cargo deny`, and does not run beside a second file from which one of its tools would read an exception. It looks for such a file and reads none.
- **What a planted fault proves, and what a test does,** is in section 12 of the RFC: a rule has at least one planted fault, and each form in which it can be broken has a test.
