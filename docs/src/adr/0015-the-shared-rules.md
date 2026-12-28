# ADR 0015: The shared rules

| | |
|---|---|
| **Status** | Established |
| **Date** | 2026-12-28 |
| **Decided by** | The owner, through the rules that the owner's projects share and through the assignment of 2026-12-28. |
| **Concerns** | The charter, section 9; requirements SEC-8, UX-4. |

## Context

regn is one of several projects of the same owner. They share rules about how software is designed, written, documented and released. This record gathers the ones that bind regn from its first day, so that a reader finds them in one place. It is meant to add nothing of its own. Each line retells a rule that was given. Where regn goes further than the rule, the addition stands in italics, in brackets, and is a proposal.

## Decision

**The project**

- The implementation language is **Rust**, 2024 edition.
- The license is **Apache-2.0**, with a `LICENSE` and a `NOTICE` file. The author of record is nabbisen.
- **English** is used for all documentation and for all comments in code.
- The repository is **public**. It never holds the name of a machine or of an account on one, a private path, a network or hardware address, a secret, or a file that is not the project's. *(This rule is not in the shared rule files. The owner wrote it for the development team of another of their projects, and regn proposes to hold it from its first commit.)*

**The method**

- The project is **schedule-first, design-first and RFC-compliant**. A roadmap, milestones and a release cycle are made and managed "first of all", and with them the RFCs, their priority and their order. The architect makes them, and the owner reviews and authorizes them. *(That they exist before any code is regn's reading of "first of all".)*
- Work follows the order: requirements, external design, internal design, program design, implementation, tests. **Tests check the design**, not the code as it happens to be.
- **RFCs are kept under the lifecycle policy** in `rfcs/done/000-rfc-lifecycle-policy.md`, in its variant with five folders. Completed RFCs are never deleted. *(That every change of substance is an RFC is regn's reading of "RFC-compliant".)*
- Plans are tracked in `ROADMAP.md` or in `rfcs/`. Changes are tracked in RFCs or in `CHANGELOG.md`.
- The work is managed through files. The architect gives the development team a detailed handoff. The development team gives a review request to the owner and to the architect.
- With every release, the code is audited for security flaws. Where a change brings "new data flows, external integrations, or auth logic", the threat model is brought up to date; otherwise the existing controls are checked to hold still. The documentation is checked against every requirement, design and specification that changed.

**The code**

- Modules use the file layout of Rust 2018 and later: `foo.rs` beside a folder `foo/`. A file `mod.rs` is not needed. *(RFC 001 goes one step further and allows no file of that name, so that one layout holds. Its gate `repo` fails on such a file.)*
- Tests live beside the code in files of their own: `foo.rs` with `foo/tests.rs`.
- The full matrix of checks runs in CI. On a developer's machine, formatting, lints and the tests of the changed crates are run before a push. A heavy run on such a machine is throttled, and only one runs at a time.

**The documentation**

- `README.md` is short: what it is, why and when to use it, how to start, where to read more.
- The full documentation is an **mdBook** under `docs/src/`, arranged by who reads it: someone new, someone who uses it, and those who maintain and contribute.

**What people see**

- **Less is more.** A good page comes from limited information and a considered workflow. Too much at a glance is noise to someone new, and everyone starts as new. A fuller view may be offered in addition to those who know the tool. *(regn proposes to hold this by requirement UX-4: nothing is on a page that no requirement asks for.)*
- A graphical user interface supports several languages. *(That it takes its words from a catalogue is how regn proposes to meet this.)*

**Releases**

- A release tag is the bare version, with no letter before it.
- The owner authorizes every tag.

## Alternatives

None were weighed. These rules were given. The marked additions are the architect's, and they are weighed where they are proposed.

## Consequences

- RFC 001 turns the rules about code into gates.
- Where a rule of this record and a later design disagree, the rule holds until the owner changes it.

## What would change it

The owner.
