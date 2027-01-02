# Unit 002/07 — The release 0.2.0

| | |
|---|---|
| **RFC** | [RFC 002](../../accepted/002-statements-and-the-record-format.md), sections 15 and 17. |
| **Requirements** | OPS-4, SEC-8, SEC-9. |
| **Depends on** | 002/06; every review of units 01 to 06 answered; Prikk 0.73.0 or later, published, for the steps of the guide that are Prikk's; and the owner, for the tag. |

## Purpose

The commit of the release: the version, the changelog, the security review, the RFC marked as implemented. The tag is the owner's.

## Background

- **A release is its tag, and every tag is the owner's.** This unit ends with a commit that can be tagged, and with a request to the owner. It makes no tag.
- **0.2.0 publishes no crate and no program.** The gate `repo` holds `publish = false`. Whether and under which names crates are published is an open question of the owner's (OQ-10), and an RFC on publishing comes before the first publication.
- The site is published from the release tag, by the workflow that RFC 001 built.

## Change scope

Changed: the version in the workspace's manifest and `Cargo.lock`; every block of a page that shows the version, which is made again from the program (the guide's `regn --help` among them; a test holds it); `docs/src/introduction.md`, which names the version that the pages belong to; `README.md`, `CONTRIBUTING.md` and the status row of `docs/src/project/development.md`, where they say which release is out and what it does; `CHANGELOG.md`; `docs/src/project/security-reviews/`, with a new review, and `docs/src/SUMMARY.md`, which names it; the threat model; the RFC, which moves from `accepted/` to `done/` with its status, and every link that leads to it; `rfcs/README.md`; `ROADMAP.md`, sections 1, 5 and 7; this handoff's table of units.

## Not in scope

A tag. A publication to any registry. Anything of RFC 003.

## What to build

1. **The version** becomes 0.2.0.
2. **The changelog** gets its section, in the house form:
   - *Output changes* first: the help text; the message for an unknown argument, which now writes every character outside printable ASCII as an escape.
   - *Added*: the two commands, the record format `regn-statement-v0`, the three crates, the pages.
   - In plain words, as the RFC's section 17 asks: **this release checks the form of files and nothing about who signed them, and the format is `v0`, a trial that a later format is to replace.**
3. **The security review** of the release, as a page beside that of 0.1.0. It covers: the reader of files against hostile input, with its bounds and what it never opens; what `regn write` creates, where, and what it refuses to write over; that it has the system store the file before it prints its notice, on which answers it goes on without that, and which volume it refuses by it (unit 04); that no process is started, with what holds that; what the outputs can hold, and that none holds a path of the machine or a text that a terminal obeys; the limit that an entry can be exchanged between the look at it and its opening; that the number of statement files has no bound; that names are compared byte for byte, and what follows on a file system that does not tell upper case from lower case; what stays where regn cannot take away what a failed run made; that what could not be read is never a pass; every finding of the reviews of units 01 to 06 that touched security, with its answer.
4. **The threat model** says which controls of RFC 002, section 10, are built in 0.2.0, and which are defined here and checked from 0.3.0.
5. **The RFC** moves to `done/`, with the status `Implemented (0.2.0)`, a row in its history, and every link to it corrected in the same commit: the index, the roadmap, RFC 003, this handoff.
6. **The roadmap** says where things stand.

   **Before the request, the guide holds its steps with Prikk.** The architect runs the guide "A first record" on the newest Prikk that is published when the release is prepared, and on none below 0.73.0 (unit 06), and commits the commands of Prikk with their outputs. If no Prikk from 0.73.0 on is published, the request waits for one, and nothing else of this unit does. If a newer Prikk is published between the run and the tag, the architect runs the guide again.
7. **The request to the owner** for the tag is a section of this unit's review request. The architect reviews the unit and puts the request to the owner. It names the commit, the result of every gate on it, the result of CI on Linux, macOS and Windows, and where each acceptance criterion of the RFC is shown.

## Boundaries

No workflow is changed. No setting of the repository is changed.

## Tests

| What | Holds |
|---|---|
| `python3 -B tools/gate.py all` passes on a clean checkout of the commit. | OPS-4 |
| CI is green on the commit: `all` on Linux, and the tests on macOS and Windows. | OPS-4 |
| `regn --version` of that commit prints `regn 0.2.0`. | UX-5 |
| `Cargo.lock` holds the four crates of the workspace and nothing else. | SEC-9 |

## Documentation

The changelog, the security review, the threat model, the roadmap and the index of the RFCs, as above.

## Compatibility

0.1.0 had no command but the two options. Nothing that a person could run stops working. What changes in the output of those two is named under *Output changes*.

## Security and privacy

- The security review is written before the request for the tag, not after.
- Nothing of the review names a person, a machine or a path of one.

## Not allowed

- A tag, by anyone but on the owner's word.
- A release commit on which a gate was not run, or on which CI is not green.
- A changelog that calls the check of this release more than a check of the form.
- Marking the RFC as implemented while an acceptance criterion is not shown.

## Known risks

- A job for macOS may wait long for a machine, or be cancelled before it starts. It is started again alone; the release waits for it.

## Acceptance criteria

1. Every acceptance criterion of the RFC, section 15, is met, and the request says where each is shown.
2. Every point of section 6 of this handoff's README holds.
3. The RFC is in `done/`, its status names 0.2.0, and no link leads to its old place.
4. The guide holds its steps with Prikk, run on Prikk 0.73.0 or later, and names the version of the run.
5. The owner has the request for the tag.

## Evidence to bring back

The commit; the output of `gate.py all` on it; the runs of CI; the list of acceptance criteria with the place where each is shown.
