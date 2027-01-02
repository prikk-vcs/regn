# Unit 002/06 — The pages: the reference and the guide

| | |
|---|---|
| **RFC** | [RFC 002](../../accepted/002-statements-and-the-record-format.md), sections 7.1, 7.2, 7.7, 10 ("Two limits, stated") and 11; acceptance criteria 7 and 8. |
| **Requirements** | CAP-2, PRV-1, PRV-5, STD-1, UX-1. |
| **Depends on** | 002/04, 002/05. |

## Purpose

The pages that say what was built: the reference of the record format, the reference of the kinds of work, and the guide "A first record", in which every command was run.

## Background

- **A reference page says what the program does, not what the RFC hoped.** It is written from the built program and the set of prepared files, and then compared with the RFC. A difference is a finding.
- **The guide is the first thing a maintainer does with regn.** It holds the commands of both regn and Prikk. A command in it that was not run is a defect.
- **Several sentences of the reference are warnings that the RFC asks for by name.** They are listed below, so that none is forgotten.

## Change scope

Created: `docs/src/reference/record-format.md`, `docs/src/reference/kinds-of-work.md`, `docs/src/guide/a-first-record.md`; the tests that read a page, as one file each under `crates/regn-record/tests/`, `crates/regn-model/tests/` and `crates/regn/tests/`. Changed: `docs/src/SUMMARY.md`; `docs/src/design/concepts.md`, where it differs from what was built; the [glossary](../../../docs/src/reference/glossary.md), for a word that the pages need and it lacks; `README.md`, the introduction of the book and `docs/src/project/development.md`, which stop saying that regn has no commands; the [threat model](../../../docs/src/design/threat-model.md), which says which controls of RFC 002, section 10, are built.

## Not in scope

Any page about signatures, seals, standing or a host. A translation. Changing what the RFC decided: a page that cannot be written truthfully is a question.

## What to build

**`record-format.md`.** Where a record is; the name of a file; the strict form, with every rule and its refusal id; the envelope; each kind of statement with its keys; the identifiers; how a statement ends; every refusal id with its one sentence; the order that gives a file one refusal; the report for programs, field by field; what `regn-statement-v0` is, and that it is a trial which a later format is to replace, by a decision that is not made yet. It says in these places what the RFC asks to be said:

| Where | What the page says |
|---|---|
| The name of a file | A file's name is as permanent and as public as its text. |
| `speaker`, and a subject that is a key | The statement puts that public key into a public record beside a kind of work, whether or not the key's holder agrees. A key is not a name. The record is readable by anyone who fetches it. **No page says that regn knows such a subject to be another person than the speaker:** regn compares keys and cannot tell whether two keys have one holder (RFC 002, section 7.6). Where a page says what regn found, it says "the holder of another key". |
| The withdrawal | In a project's record, readers see a withdrawal when a maintainer has sealed it. |
| The keys of a record | Any one key in force can change the keys. Whoever steals one can name keys of their own, and a reader cannot tell that from an honest change. The way out is a new record, and telling readers. |
| Where a record is | Why the history of a record is kept apart from that of code, and that a repository which adopts the keys of its record and no others never holds a change of keys that the project did not seal. |
| The whole page, at its top | This release checks the form of files. It checks nothing about who signed or sealed them. |

**`kinds-of-work.md`.** The fourteen words, each with one sentence. Where an established list has the same kind of work, the page names that list and its word. That a word outside the list is kept and shown as its speaker's own. That the list belongs to the format and does not change within it.

**The guide "A first record".** For a maintainer who has Prikk and regn. In order: a repository for the record; the public keys, and how to print them; the root, with what `regn write` prints; the check of the form; the commit and the seal, with Prikk; the record id, and where a project publishes it; a first contribution statement. It says that regn takes the folder in which it is run as the root, and that this release cannot check that.

- Every command of the guide is run, in its order, with keys that are made for the run and used for nothing else, on the newest Prikk that is published when the release is prepared, and on none below 0.73.0. The owner decided so on 2026-12-31 ([ADR 0008](../../../docs/src/adr/0008-prikk-through-its-command.md), point 2). The outputs in the guide are those of the run, with nothing of the machine in them.
- **The run is the architect's.** The team writes the guide with every command of regn run and its output in place, and marks each place where a command of Prikk and its output belong, with what the step must do. The architect then runs the whole guide in its order, in a home folder made for the run, so that Prikk reads no key and no setting of a person; puts the commands of Prikk and their outputs in; and commits that. Nothing that the team builds or runs for this unit starts Prikk.
- **The run is made when the release is prepared** (unit 07), and the review of this unit does not wait for it. At that review the architect tries the steps on the Prikk that is published then, to find early what the guide gets wrong. Nothing of that trial goes into a page.
- The command that part 5 of `regn write` prints is run in the guide exactly as it is printed. Where the Prikk of the trial or of the run does not take it, that is a finding against RFC 002, section 6.2, before the release.
- The guide names the Prikk version of the run. It does not promise that a later Prikk prints the same.
- **The guide joins the two version numbers that a reader meets, in one sentence:** regn 0.2.0 starts no Prikk; the steps here were run on the version named; and the lowest Prikk of the project, 0.74.0, is for the releases in which regn starts Prikk itself. The team writes the sentence, with a mark where the version of the run goes.
- **The guide says, before its first step, that `regn-statement-v0` is a trial** which a later format is to replace, by a decision that is not made yet, and what is and is not promised of how long it is read (RFC 002, section 9, rule 5). The reference says the same where it describes the format. A maintainer decides with it whether to begin a record now.
- **After the root is written, the guide has the reader compare each key under `maintainers`** with the public MAINTAINER key of whoever will seal, before the commit, and says why: a root that no key of its own seals never counts, and this release cannot find that out.
- **The guide says that the keys which it shows are examples,** made for the run, and that a reader puts their own in their place.

## Boundaries

A page links to no file outside the book by a path, and to the RFC by its name and section only.

## Tests

| What | Holds |
|---|---|
| The gate `book` passes: the book builds, and its links lead somewhere. | |
| Every refusal id of the closed type of unit 03 stands in `record-format.md`, and the page has none that the type lacks. A test of `regn-record` reads the page. | CAP-4 |
| The fourteen words of unit 02 stand in `kinds-of-work.md`, and no other word is given as core. A test of `regn-model` reads the page. | CAP-2 |
| The help text in the pages, where they show it, is the text that the program prints. | UX-5 |

Each of the two tests that read a page is shown to fail once: a word taken from the page, the run, and the word put back.

The gate `prepush` plans no test for a change that touches a page and no crate. Until the architect has added these pages to its plan, after the review of this unit, CI is where a later edit of a page alone is caught.

## Documentation

This unit is documentation. The changelog names the three pages.

## Compatibility

The pages describe 0.2.0. The site shows them when the release is tagged, not before.

## Security and privacy

- The run of the guide uses keys that were made for it and are thrown away. No key, name or path of a person stands in a page.
- T-11, T-14: the warnings of the table above are in the reference, in the places where a person reads about that field.

## Not allowed

- An output in the guide that was typed and not run.
- A sentence that calls the check of this release more than a check of the form.
- A promise about a later release that the roadmap does not make.
- Copying the RFC's text into the reference where the program does otherwise.

## Known risks

- Prikk changes between its releases. The guide's Prikk commands are those of one version, and the guide says which. Every later release that carries the guide runs it again before its tag, on the newest Prikk that is published then.

## Acceptance criteria

1. The gates `book`, `repo`, `test` and `rfcs` pass.
2. Acceptance criteria 7 and 8 of the RFC are met.
3. Each sentence of the table of warnings stands in the reference, in its place.
4. The team's review request holds the run of every command of regn in the guide. The architect's commit of the Prikk steps, which belongs to unit 07, names the run of the whole, with the versions of regn and of Prikk.
5. Concepts and the reference do not contradict each other; where Concepts was changed, the request says where.

## Evidence to bring back

The gates that were run, with the commit and their results; the run of the guide's commands of regn, each with its output and its exit code, and the version of regn; the runs in which the two tests that read a page failed.
