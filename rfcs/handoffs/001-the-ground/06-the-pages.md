# Unit 001/06 — The pages

| | |
|---|---|
| **RFC** | [RFC 001](../../accepted/001-the-ground.md), sections 7.11, 10 and 11. |
| **Requirements** | PU-8, SEC-8. |
| **Depends on** | 001/05. |

## Purpose

The pages say what exists: how to work on regn now that there is a workspace, and the policy for dependencies with its two ledgers.

## Change scope

Changed: `docs/src/project/development.md`, `docs/src/SUMMARY.md`, `CONTRIBUTING.md`, `README.md`, `CHANGELOG.md`, `docs/src/design/architecture.md` and `docs/src/design/threat-model.md` where they say "proposed" of what is now built. Created: `docs/src/project/dependencies.md`.

## What to build

**`development.md`.** The section "What RFC 001 will add" goes, and what earlier units wrote is brought into one order: what exists; how a change is made; who does what; the rules of the work; the workspace and its lints; what the program does at a defect of its own; where tests live and how a test names its requirement; the gates, one row each; the proof; heavy runs; CI; the book and the site; where to ask. Each rule that a gate holds names the gate.

**`dependencies.md`.** The seven rules of section 7.11, in the RFC's words. The ledger of what was accepted: empty, and saying so. The ledger of what was turned down: a library for parsing arguments, with the reason and with what would reopen it. What a proposal for a dependency must show.

**`CONTRIBUTING.md`** names the gates and the one command before a push. It stays a page for people outside the team: nothing of the team's own workflow goes into it.

**`README.md`** says that a program exists and what it does today, in two sentences, and how to build it.

**The design pages.** Where the architecture and the threat model say "proposed, RFC 001" of a thing that is built, they say that it is built. No other sentence of the design changes in this unit.

## Not in scope

The section of the changelog for 0.1.0 and the version: unit 07.

## Tests

The gate `book` holds every link of these pages. This unit adds no case.

## Acceptance criteria

1. A reader who has only `development.md` can run every gate and a guarded run, and knows what each holds.
2. Every command that a page names was run as written on the commit of the review request.
3. `python3 -B tools/gate.py all` passes.

## Evidence to bring back

The list of commands that the pages name, each with its exit code.

## Corrected after the third reading

On 2026-12-29 the page for whoever works on regn was brought in step with the third reading (the handoff's section 7): the list of attributes, the values that the gate holds in the root manifest, the file that Git is told not to look at, the tag and the first page of the book. It no longer speaks of target dates: the roadmap holds no calendar ([ADR 0018](../../../docs/src/adr/0018-the-schedule-holds-no-calendar.md)).
