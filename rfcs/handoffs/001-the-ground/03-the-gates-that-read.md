# Unit 001/03 — The gates that read, and the two that run others

| | |
|---|---|
| **RFC** | [RFC 001](../../accepted/001-the-ground.md), sections 6.2, 7.7, 7.8 and 7.9. |
| **Requirements** | PU-8, SEC-8, SEC-9. |
| **Depends on** | 001/02. |

## Purpose

The gates `repo`, `book` and `rfcs`, which read the repository, and `prepush` and `all`, which run other gates.

## Change scope

Changed: `tools/gate.py`, `tools/tests/`. Created: the folders `repo`, `book` and `rfcs` under `tools/fixtures/`.

## Not in scope

The guard itself: unit 04. `prepush` calls it only once it exists.

## What to build

**`repo`** reads the files that Git tracks in the root that it is given, and the tags. It skips `tools/fixtures/`. Each rule of section 7.7 is one function that returns its findings.

| Rule | How it is read |
|---|---|
| Nothing private | Patterns over every tracked file that is text. A home directory path under the usual three roots. The name of the folder that the project keeps out of Git, anywhere but in `.gitignore`. An e-mail address, anywhere but in `LICENSE` and `NOTICE`. An IPv4 or IPv6 address that the standard library reads as one, unless it is of a documentation range or a loopback address. A hardware address. The first line of a private key. The shapes of the tokens of the large hosts. A false alarm is answered by an entry in a list inside the script, with the file, the text and the reason. |
| No `mod.rs` | A tracked file of that name. |
| Tests in test files | `#[test]` in a `.rs` file that is neither named `tests.rs` nor under a folder named `tests`. |
| Every crate inherits the lints | Each tracked `Cargo.toml` with a `[package]` table says `[lints] workspace = true`. |
| The one attribute | The attribute of section 7.3 stands before the first item of every test file, with exactly its eight lints in their order, and in no other file. How it is spread over lines does not count: `rustfmt` holds that. No other attribute `allow` or `expect` stands in a `.rs` file, written over one line or several, also inside `cfg_attr`; but for the one of section 7.6. `clippy.toml` holds the one key of section 7.3. |
| A panic can be caught | No tracked manifest and no tracked configuration of Cargo sets `panic` to `abort`. |
| One function starts a process | `allow(clippy::disallowed_methods)` outside a test file: any outside `crates/regn-prikk/`, a second one inside, and one that does not stand on a function. |
| Actions are pinned | Every `uses:` of a workflow names a commit by its forty characters. |
| What a workflow may do | The list of section 7.9 is data in the script. A workflow file that the list does not name fails. So does one without `permissions:` at its top; one whose top-level permissions are more than every one of its jobs may have; a job with a permission that the list does not give it; and `secrets.` anywhere in the file. So does a job that the list does not name. The gate reads two forms, a block of lines `name: level` and `{}` for none, and fails on anything else under `permissions:` and on whatever could give a permission in a way that it does not see. |
| A tag is a bare version | Every tag is three numbers with dots between them. |
| Declared once | Every dependency in a crate's manifest, of any sort and for any target, says `workspace = true`. |

**`book`.**

1. mdBook has the version that `tools/versions` names.
2. It builds the book into `target/book/` and puts the site together as the workflow does: the page of `docs/landing/` at the root, the book under `docs/`. Any line of mdBook's output that holds `WARN` or `ERROR` fails the gate.
3. In every built page: a relative reference leads to a file of the site; a fragment leads to an id of the page that it names; a reference of a page of the book does not lead out of the book; no reference starts at the root of the host. mdBook's own pages for "not found" and for printing are read for files, not for fragments.
4. Every Markdown file of the book's folder is a page of the book.
5. The page at the root leads into the book.
6. In every other tracked Markdown file: a relative link leads to a file that exists.

**`rfcs`.** Section 7.8, one finding for each breach: the name of a file; the status against the folder; a number that appears twice; an RFC that the index does not list at its path; a path in the index that does not exist; a folder of a handoff that belongs to no RFC; a folder of a state inside a handoff.

**`prepush`.** Section 7.9. It fails first on changes that are not committed. It finds the changed files from the difference between `origin/main` and the commit that is checked out; where that cannot be found, it checks everything. It prints what it decided to run, and why. It runs `lint`, `test` and `proof` through the guard when the guard exists, when the mark of section 7.10 is not set, and when the environment does not say `CI`.

**`all`.** Each gate from `fmt` to `proof`, `msrv` among them (corrected with unit 05). It goes on after a failure, and before its last line it prints one line for each gate.

**The cases.**

| Gate | Cases |
|---|---|
| `repo` | One for each rule. For "nothing private", one for each pattern that a file can hold: a home path, the private folder's name, an e-mail address, an IPv4 address, an IPv6 address, a hardware address, the first line of a key. For "the one attribute": a test file without it, another file with it, another `allow`, an `expect`, a second key in `clippy.toml`. For "one function starts a process": one outside the crate, and a second one inside. For "what a workflow may do": a file that the list does not name, a file without permissions at its top, a permission that the list does not give, permissions that the gate cannot read, a secret. |
| `book` | The seven of section 6.2. |
| `rfcs` | A name of another form; a status that does not match its folder; a number twice; an RFC that the index does not list; a path in the index that does not exist; a handoff without its RFC; a handoff with a folder of a state. |

## Boundaries

A gate of this unit starts no program but Git and mdBook.

## Tests

- The cases above, through `proof`.
- `tools/tests/`: the shapes of tokens, with examples that the test puts together when it runs; the addresses that are allowed and those that are not; the reader of permissions, on a block that it reads and on forms that it must refuse; what `prepush` decides to run, as a function of the changed files. *holds: SEC-8, SEC-9.*

## Documentation

`docs/src/project/development.md`: what each rule of `repo` looks for, and how a false alarm is answered; what `book` checks, in place of the three things that the page says are "yours to watch".

## Security and privacy

- T-15: `repo` is the net against committing something private. It is a net, not a proof.
- T-21: the pins, the permissions and the absence of secrets are part of control C-21.
- The script holds no example of what it forbids. A pattern is written so that it does not match its own text.

## Not allowed

- A pattern that is narrowed until the repository passes, where an entry in the list with its reason is the honest answer.
- A check of a workflow that passes what it cannot read.

## Known risks

- The patterns will give false alarms. The RFC asks the architect to judge them after the first weeks.
- Without a reader for YAML in the standard library, the check of permissions reads a plain form only. That is why it fails on every other form.

## Acceptance criteria

1. `repo`, `book` and `rfcs` pass on the repository.
2. `proof` passes with every case of this unit.
3. `prepush` fails on a tree with a change that is not committed, and passes on a clean one.
4. `all` passes, and its output names each gate.

## Evidence to bring back

The last lines; the output of `proof`; the list inside the script of what was allowed, with reasons; the two runs of criterion 3.

## Corrected after the reading of the whole

On 2026-12-29 RFC 001 was changed after the reading of units 01 to 06 (the handoff's section 7). Where this unit says otherwise, the RFC holds, in its sections 6.2, 7.3, 7.7, 7.8 and 7.9:

- **The gate reads a source file as the compiler's first step does, and a workflow in its plain block form only.** It does not search the text, and it fails on what it cannot read with certainty.
- **New rules:** every tracked file is a plain file of text; one workspace names every crate; shipped code is the same in every build; no configuration of Cargo is tracked.
- **A test file is exactly defined**, and `mod tests` has one form. `#[test]` is one of the attributes that name `test`, and all of them are held.
- **`panic` may be `unwind` and nothing else.** The search in a configuration of Cargo is replaced by the rule that none is tracked.
- **An e-mail address is a finding in every file.** The exemption for `LICENSE` and `NOTICE` is gone. No entry of the allow list allows a key or a token.
- **A workflow is also held to** the events that start it, the actions that it uses, and what an expression may read; `continue-on-error` is refused.
- **The gate `rfcs`** holds every file under `rfcs/` to a place, and reads the status outside a block of code.
- **`prepush`** sees a moved file at both of its places, runs `book` when a file is gone, and runs every heavy step through the guard.
- **The planted faults:** one more for each new rule, and for each thing that a rule looks for and that a file can hold. A workflow case is appended to the real workflow where that can be done.

## Corrected after the second reading

On 2026-12-29 RFC 001 was changed again, after a second reading of the corrections (the handoff's section 7). Where this unit says otherwise, the RFC holds, in its sections 6.2, 7.1, 7.3, 7.7 and 7.9:

- **A gate accepts a list of forms, and never whatever is left when the forbidden forms are taken away.** The first corrections refused a list of forms of a workflow, and a form outside that list passed.
- **A workflow is read in one plain form**, whose lines form one tree, and every other form is refused. The list of what a workflow may do holds one commit for each action. No expression stands in the matrix, `shell:` is a script, and an expression may also read `github.ref_type`.
- **A manifest holds what a list names, and nothing else.** That replaces the searches for a package at the root, for `exclude`, for the file of a target and for `build`. No crate has a build script. `[lints]` and an entry of a dependency hold `workspace = true` alone.
- **Shipped code defines no macro**, holds no `cfg_select!`, and brings in no file under a name that a `use` gives to `include`. An attribute that a variable follows in place of its bracket is a finding in every source file.
- **A tracked file begins with no byte order mark.** No file of exceptions for `cargo deny` is tracked, and the name of the folder `.cargo` is read without regard to case.
- **The reader of Markdown outside the book is a check of links against slips.** It knows one form of a block of code, of a span of code and of a comment, and refuses a list of forms. It does not read a block of code as CommonMark fences it, as the first corrections said.
- **A page is read as a browser reads it:** of two attributes of one name the first, and a set of pictures as the references that it holds.

## Corrected after the third reading

On 2026-12-29 RFC 001 was changed once more, after a third reading (the handoff's section 7). Where this unit says otherwise, the RFC holds:

- **A source file holds the attributes of a list** (section 7.3). The rule no longer looks for the words that switch a lint off: `warn` passed that. No `use` in shipped code names `test`, `derive` or `global_allocator`.
- The gate holds the edition and `publish = false` of the shared package data by their value, and an inherited key is the word `true` (section 7.1).
- A file that Git is told not to look at is a finding of the first rule (section 7.7).
- A tag is the version of its commit, and the first page of the book names the version of the workspace (sections 7.7 and 7.9).
- In a workflow, a list in a list fails in its block form as well, a dash with a comment behind it holds no text, and the key `permissions` is refused where the gate does not read it, not the word (section 7.9).
- A link in a Markdown file outside the book is read from the end of its words (section 6.2).
