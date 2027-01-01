# Changelog

All notable changes to regn are recorded here. This file follows
[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), with one house rule: when a release asks
something of the people who use it, an **Upgrading** section says so first, and when it changes what a
command prints or what a report holds, an **Output changes** section lists each change.

Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Before 1.0 a minor version may
change anything, and says so here. A release tag is the bare version, with no letter before it.

## Unreleased

- **The foundation is authorized.** The owner authorized the charter, the development plan and the roadmap on 2026-12-31, and a development team builds regn. The requirements and the pages of the design stay proposals, each decided with the RFC that builds on it (ADR 0020).
- **The crate `regn-json` exists:** a reader and a writer for JSON, for the later crates. The command does not use it yet, and nothing that a person can run has changed.
- **RFC 002 is made exact in the places that a first reading by its builders found.** What regn cannot read is called *not read*, and is never a pass and never a refusal. The report of the check is written in ASCII, so that a name from a working copy cannot steer a terminal. Names under `.regn` are compared byte for byte on every system. `regn write` refuses a statement that would be too large to read back, and takes away again the folders of a run that fails. One rule of the format changes: a contribution that gives its speaker's own key as its subject's key is refused, because `speaker` says the same. The history of the RFC lists every place. Nothing of it is built yet.
- **The crate `regn-record` exists:** it reads the statement files of a working copy by the strict form and the fields of the first format, and gives each entry a statement, the envelope of a later format, exactly one refusal, or the word that it could not be read. With it comes the set of prepared files that defines the format beside RFC 002. The command does not use it yet.
- **The crate `regn-model` exists:** the words of the format `regn-statement-v0` as types, and the rules for the keys of a record as a function. The command does not use it yet either.
- **RFC 004, "Agreement of several keys", is proposed.** It designs, for the format that follows the first, a rule by which a record can ask for the agreement of several of its keys before its keys change, and says what such a rule cannot give while a seal has no place in a history. It recommends no decision on the rule yet. Nothing of it is built, and the first format is as it was.
- **RFC 003, "Reading Prikk", gains a rule for a branch with a merge.** A measurement on Prikk 0.72.0 showed that two copies with the same newest block need not list one line after a merge. regn will read the line that each merge was made into, and stop on the other with a sentence that says so. One part of the rule is not written yet. Nothing is built.
- **RFC 002, "Statements and the record format", is accepted.** The owner decided on 2026-12-30: signed statements live in Prikk history; any project may keep a record from the start, in a small Prikk repository; the project keeps the core list of kinds of work, with each format; and one key is enough to change the keys of a record in the first format, with the risk of that said openly. Nothing of it is built yet.
- **The attack that regn's model is built against is measured**, on Prikk 0.72.0: a patch whose signature was replaced, and one with a second signature. The rule for a statement's speaker held in every case. RFC 003, section 3.5, has the results. Three of them are held back at the request of the Prikk team until a Prikk release corrects what they show.

### Output changes

- **The help text** of `regn --help`, and of `regn` with no argument, names the two commands and no longer says that there are none.
- **The message for an argument that regn does not know** writes every character outside printable ASCII as an escape, such as `\u{200b}`. Before, letters of other scripts and characters that show nothing stood as they are. An argument that is not text is shown with `\u{fffd}`.

### Added

- **Three pages of the book.** The reference of [the record format](docs/src/reference/record-format.md) and of [the kinds of work](docs/src/reference/kinds-of-work.md), and the guide [A first record](docs/src/guide/a-first-record.md). The steps of the guide that are Prikk's are marked and not yet run.
- **The command `regn write`:** it writes one statement file, a project, a contribution or a withdrawal, into the working copy of the folder in which it is run, and says before anything is committed whose word the statement will be and what will be permanent. It refuses a value that the format refuses, with the id that a check of the file would give, and then writes nothing. It starts no other program.
- **The command `regn check --files-only`:** it checks the form of the statement files in the folder in which it is run, and says what it did not check: who signed, who sealed, which keys the record names, and whether a file was changed, or that it checked no statement file. With `--format json` it gives the report `regn-check-files-v0` for programs. It passes, with exit code 0, only where there is a statement file and everything it found follows the form. `regn check` without `--files-only` says that this version cannot do more, with exit code 1.

## 0.1.0 — 2026-12-29

**The ground.** regn can be built, and does nothing yet: the program prints its version and its help.
This release publishes no program and no crate. What it holds is the ground that every later release
stands on.

### Added

- **The foundation of the project**, as proposals that await the owner's authorization: the charter, the
  requirements, the concepts, the architecture, the privacy rules, the threat model, the development plan,
  the decision records, the roadmap, and the first three RFCs.
- **The roadmap is an order with conditions, and holds no calendar.** The owner decided so on
  2026-12-29: it names what comes after what, and what each release waits for, and no day.
- **RFC 001, "The ground", is accepted and built.** The owner decided on 2026-12-28 that the architect
  builds it. Three reviewers who had built none of it read it before the release, and it was corrected
  after each reading.
- **The command `regn`.** It prints its version for `--version` and a short text for `--help` or for no
  argument, and ends with exit code 2 on anything else. A defect of regn itself ends with one fixed message
  and exit code 1, and so does an answer that cannot be written. The program has no dependency.
- **The gates.** One script, `tools/gate.py`, holds the rules of the project that a check can hold:
  formatting, the lints, the tests, the lowest Rust version, the API documentation, the policy for
  dependencies, the layers of the crates, the rules of the repository, the book with its links, and the
  RFC folder. Every gate is proven: it must fail on each fault that is planted for it. `prepush` runs what
  a change touches, and `all` runs everything.
- **The guard for heavy runs**, `tools/heavy.py`. It runs a command at the lowest priority, on at most
  half of the cores, one guarded run at a time, and pauses it while the processor is hot.
- **CI.** Every gate on Linux, and the tests on macOS and Windows, on every push and pull request.
- **The policy for dependencies**, with a ledger of what was accepted and one of what was turned down.
  regn has no dependency.
- **The site.** A workflow publishes the book at <https://prikk-vcs.github.io/regn/docs/> from a release
  tag. Between two releases the site stands still, and its first page says which release it belongs to.
- **The security review of the release**, a page of the book. It is a review by the architect, and no
  external audit.
