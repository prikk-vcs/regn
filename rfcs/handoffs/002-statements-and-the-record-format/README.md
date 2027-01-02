# Handoff of RFC 002 — Statements and the record format

| | |
|---|---|
| **RFC** | [RFC 002, Statements and the record format](../../accepted/002-statements-and-the-record-format.md) |
| **Release** | 0.2.0, "a statement on paper" |
| **Written** | 2026-12-30, by the architect. |
| **Built by** | Units 01 and 02: the architect, by the owner's decision of 2026-12-30 ([ADR 0019](../../../docs/src/adr/0019-the-architect-builds-the-base-crates.md)). Units 03 to 07: the development team. **The owner authorized the foundation on 2026-12-31, and the team builds since that day** ([ADR 0020](../../../docs/src/adr/0020-the-foundation-is-authorized.md)). |

A handoff says how to build what the RFC decided. It never changes what the RFC decided: where the two disagree, the RFC is changed first.

## 1. Purpose

When every unit is done:

- regn has three library crates beside its program: `regn-json`, `regn-model` and `regn-record`;
- `regn write` writes a statement file of each kind and says, before anything is published, whose word it will be and what will be permanent;
- `regn check --files-only` checks the form of the statement files of a working copy, for people and for programs, and never calls that more than a check of the form;
- a set of prepared files, right ones and wrong ones, defines the format as well as the RFC does, and every refusal id has a file that must get it;
- the rules for the keys of a record, K-1 to K-6, exist as functions and pass their prepared sequences;
- the reference pages and the guide "A first record" describe what was built;
- 0.2.0 can be tagged, when the owner authorizes it.

Nothing in this release reads history, starts Prikk or judges who signed. That is RFC 003.

## 2. What to read first

1. [RFC 002](../../accepted/002-statements-and-the-record-format.md), whole. It decides. Section 16 says what the builder may decide and what not.
2. [RFC 001](../../done/001-the-ground.md), sections 6.1 and 7.1 to 7.7: the command as it stands, the lints, the layers, and what a tracked file may hold. And [its handoff](../001-the-ground/README.md), section 3, for the habits of the first build.
3. [Working on regn](../../../docs/src/project/development.md): the gates and the guard.
4. [Concepts](../../../docs/src/design/concepts.md): what a statement, a speaker, a basis and a record are.
5. The decision records [0003](../../../docs/src/adr/0003-a-speaker-and-bases-for-every-statement.md), [0005](../../../docs/src/adr/0005-only-the-person-attaches-a-name.md), [0006](../../../docs/src/adr/0006-records-live-in-prikk-history.md), [0007](../../../docs/src/adr/0007-regn-holds-no-key-and-signs-nothing.md) and [0016](../../../docs/src/adr/0016-a-record-names-its-own-keys.md).
6. In the [requirements](../../../docs/src/project/requirements.md): CAP-1 to CAP-4, EV-4, EV-5, EV-11, PRV-1, PRV-5, PRV-7, SEC-1, SEC-2, SEC-4, SEC-12, SEC-13, INT-6, OPS-5, STD-1, UX-1 and UX-5.
7. In the [threat model](../../../docs/src/design/threat-model.md): T-2, T-6, T-11, T-12, T-14, T-16, T-17, T-22, T-23 and T-25.
8. The [glossary](../../../docs/src/reference/glossary.md). It binds every sentence that the program prints.
9. [RFC 003](../../proposed/003-reading-prikk.md), section 7.6, for unit 02 only, and as a reader: it is proposed, and nothing of it is built here.

## 3. What holds for every unit

- **The RFC decides.** Where a unit and the RFC differ, the RFC is right, and the unit is corrected. Where the RFC cannot be built as written, the builder stops and asks (section 4); the architect changes the RFC first, in a commit of its own that says why.
- **Every commit on `main` builds.** A commit message has one sentence that says what the commit does, and a body that says why.
- **Before a push:** `python3 -B tools/gate.py prepush`. A heavy run goes through the guard. Whoever pushes watches CI to its end, and a red `main` is that person's only work until it is green again.
- **No dependency is added.** `Cargo.lock` holds the crates of this workspace and nothing else (acceptance criterion 9). That includes tests: where the RFC asks for a property test or for mutated input, the generator is test code of the project's own, started from a fixed number, so that a failure can be run again.
- **The lints hold in a reader of bytes as anywhere.** No index, no slice of a string, no arithmetic that can overflow, no `unwrap`. A reader walks its input with iterators and checked steps. No `allow` is added outside a test file.
- **Tests.** A module's tests are in `foo/tests.rs`. Tests that touch the file system or run the built program are under the crate's `tests/` folder. Every test file carries the one attribute of RFC 001, section 7.3. Every test names the requirement that it holds, on the line before it: `// holds: SEC-4`.
- **Every check can fail.** Each table of tests in a unit names what must be shown to fail. The review request shows it: the fault, the run, and the fault taken back.
- **A temporary folder of a test** is made under the folder that Cargo gives to tests (`CARGO_TARGET_TMPDIR`), never under the system's temporary folder, and never in the source tree.
- **A public name says what it is a kind or a fault of.** No two public types of the crates of regn have one name: a crate that uses two of them never has to rename one.
- **A public key is one type**, compared as 32 bytes. No code has a type or a comparison for a key id. No id is ever shortened, in any output.
- **No output holds a path of the machine.** A path is given from the root of the working copy, with `/` between its parts.
- **A name or a text that came from outside is shown as text**, never as something that a terminal obeys: through the one function of RFC 001, section 6.1, as section 6.4 of RFC 002 changes it. That holds for the name of an entry that regn refuses. A path of the working copy is shown whole. In the report for programs, a name is written in ASCII (RFC 002, section 6.3).
- **Words.** The glossary binds a message as it binds a page. The words *sound*, *valid* and *verified* stand in no output of this release. A check of the form is called a check of the form.
- **Every sentence that a person reads is reviewed.** The RFC fixes some texts word for word, and tests hold those. The builder words the others, and the review request of the unit lists each new sentence with the place where it is printed.
- **Nothing private** enters a tracked file (RFC 001, section 7.7). Every prepared file is made up. Keys and ids in examples are those of the RFC's own examples, or made-up digits. The gate `repo` reads the prepared files as it reads any file: none holds what looks like an address of mail, a home folder or a network address.
- **Documentation moves with the code.** Every public item of a library has its documentation; the gate `lint` holds it. A unit updates the pages that describe what it changes. Unit 06 completes them.
- **Evidence.** A unit ends with a review request in the form of [`templates/review-request.md`](../../templates/review-request.md): exactly what was run, on which commit, with which result, and what was not run. Nothing is reported as passed that was not run on the commit that the request names.

## 4. When to stop and ask

Stop that part of the work and put a question to the architect in writing, instead of deciding, when:

- the RFC, a unit, the code or a design page contradict each other;
- a rule of section 7 of the RFC, a refusal id, the name of a command or of an option, a field of the report for programs, an exit code or a text that the RFC fixes would have to change;
- two rows of the RFC give one file two refusals, and its order does not decide between them;
- something would be built that only RFC 003 decides: anything that reads history, starts a process, or judges a signature or a seal;
- a security or privacy boundary would move;
- a dependency would be added, to the program, to its tests or to the scripts;
- an acceptance criterion cannot be tested as written;
- the work turns out to be much larger than described.

Go on with what does not depend on the answer. An answer that changes the design arrives as a change of the RFC, and never as a word beside it. **A question that is the owner's is put to the owner by the architect, and is never answered by building.**

## 5. The units

In the order of the build.

| Unit | Title | Depends on | Outcome of its review |
|---|---|---|---|
| [002/01](01-the-reader-and-the-writer-of-json.md) | The reader and the writer of JSON | | Read three times on 2026-12-30 by a reviewer who did not build it. First reading: design revision required. Third reading: no condition for this unit. |
| [002/02](02-the-vocabulary-and-the-rules-for-keys.md) | The vocabulary, and the rules for keys | | Read three times on 2026-12-30 by a reviewer who did not build it. First and second reading: design revision required, each for a yes or a no where the rules cannot tell. Third reading: conditionally approved; the three conditions were sentences of the design and are written (RFC 002, its history). Two of those sentences wait for the owner (OQ-18). |
| [002/03](03-reading-a-record.md) | Reading a record: the strict form, the fields, and the set of prepared files | 01, 02 | Reviewed by the architect on 2026-12-31: **conditionally approved.** The code does what the RFC said, and the builder showed that the RFC, read to the letter, named the wrong thing for a list written without its brackets. The RFC is changed (its history, 2026-12-31), and the two conditions are that the reader follows it, with prepared files that hold it, and that a test which is built for one system says on the others that it did not run. **Both conditions were met in a second round on the same day: approved.** |
| [002/04](04-writing-a-statement.md) | Writing a statement: the writer and `regn write` | 03 | Reviewed by the architect on 2027-01-01: **conditionally approved.** The code does what the RFC said, and the reviewer's own inputs found no file left behind and no refusal with a wrong id. The five conditions are small and come from the design, not from the build: four sentences of RFC 002 that the review made exact (its history, 2027-01-01, and the unit), and that the file is stored before its notice is printed. **All five were met in a second round on the same day.** One follows from the fifth, which the builder saw: a system that does not offer the store call must not be refused. It is in the unit, and is handed over with unit 05. |
| [002/05](05-checking-the-form.md) | Checking the form: `regn check --files-only`, the report, the help | 03 | Reviewed by the architect on 2027-01-01: **conditionally approved.** The check reads what it should and nothing else, and the reviewer's own folders found no pass that is none. One fault: a long name of a format brought a character outside ASCII into the output for people. The other conditions make the RFC exact where the builder asked: `checked` is a list, and the output ends differently where no statement file was checked. The place of a refusal is added for people. The point that followed from unit 04 is met. **All five conditions were met in a second round on the same day: approved.** |
| [002/06](06-the-pages.md) | The pages: the reference and the guide | 04, 05 | Reviewed by the architect on 2027-01-02: **conditionally approved.** The three pages say what the program does: the reviewer ran every command of regn in the guide, the example files and both outputs of the check, and compared the 34 sentences. The steps with Prikk are marked and wait for the run of unit 07. The conditions are words: the guide and the reference say that the format is a trial, the guide has the reader compare the maintainer keys of a root, and the program's sentence for a root says what a root depends on (RFC 002, section 6.2, changed with this review). **All five conditions were met in a second round on the same day: approved.** The steps with Prikk stay marked until the run of unit 07. |
| [002/07](07-the-release.md) | The release 0.2.0 | 06, and the owner | |

Units 01 and 02 do not depend on each other, and neither do units 04 and 05.

**Before unit 03, the development team read units 03 to 07 and the two base crates,** on 2026-12-31, and brought 29 questions. Each is answered in RFC 002 (the row of that date in its history) and in the units. In the base crates it found that the writer of unit 01 could not write a report that is safe on a terminal, and that one test was missing. Both are corrected, and unit 02 gained one function for the new rule on a subject. The team reads those three changes before it builds on them.

**Who reviews.** The architect reviews each unit as it arrives, against the RFC and the unit, in the form of [`templates/review.md`](../../templates/review.md). Nobody reviews their own code. So units 01 and 02, which the architect builds, are read together by a reviewer who did not build them and who does not get the builder's account of them, and the development team reads them first when it starts ([ADR 0019](../../../docs/src/adr/0019-the-architect-builds-the-base-crates.md)). The table holds the outcome for each unit, with the date.

## 6. Done

Beyond each unit:

- every acceptance criterion of the RFC, section 15, is met, and the last review request says where each is shown;
- `python3 -B tools/gate.py all` passes on a clean checkout on Linux, and CI is green for `all` and for the tests on macOS and Windows, on the commit that is to be tagged;
- the security review of the release is written: the reader of files against hostile input, what `regn write` creates and where, that no process is started, and what the outputs can hold;
- the threat model says which controls of RFC 002, section 10, are built, and which wait for RFC 003;
- the changelog has its section, with *Output changes* for the help text and for the message for an unknown argument, and the pages describe what exists;
- the owner has authorized the tag.
