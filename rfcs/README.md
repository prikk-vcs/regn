# regn RFCs

Every change of substance to regn is designed here before it is built: a requirement, a design, a format, a dependency, a rule.

This folder follows the **RFC lifecycle policy** in [`done/000-rfc-lifecycle-policy.md`](done/000-rfc-lifecycle-policy.md), in its variant with five folders. The roles of design and of implementation are separate in this project, so "the design is settled" and "the work has shipped" are two events.

The **schedule**, and the order and priority of the RFCs, are in [`../ROADMAP.md`](../ROADMAP.md). This file is the **index**: it lists every RFC by its state. The folder is the source of truth for the state, and the `Status` field of each file is kept in step with it.

## Folders

```text
rfcs/
  README.md      this index
  proposed/      open for review; nobody builds from it yet
  accepted/      the design is accepted, by the owner's word; it may be built
  done/          shipped; the status names the release
  archive/       withdrawn or superseded; never deleted
  handoffs/      how to build an accepted RFC: handoffs/NNN-slug/README.md, and one file for each unit
  templates/     the fixed forms of an RFC, a handoff, a unit, a review request and a review
```

A handoff has no state of its own. It inherits the state of its RFC: under an RFC in `proposed/` it is not to be started; under `accepted/` it is; under `done/` it is history.

## Proposed

| No. | RFC | Builds | Note |
|---|---|---|---|
| 004 | [Agreement of several keys](proposed/004-agreement-of-several-keys.md) | None proposed. 0.4.0, if the owner accepts its rule. | For the format that follows the first: a `project` statement says how many agreements it needs before it is replaced, and each agreement is a statement of its own, alone in its block, that counts by the seal of the key which it names. It says what that gives, what no rule can give while a seal has no place in a history, and what is not designed yet: the reading of a branch with a merge. With the rule it proposes a third promise about later formats (OQ-18). It recommends that the owner decides on the rule when that reading is designed and the Prikk project has answered one question, and before the build of 0.4.0 in any case. Nothing of it is built. |
| 003 | [Reading Prikk](proposed/003-reading-prikk.md) | 0.3.0 | A second version: what was measured, what was not, and the design on the measured part. One point of design is open again since 2026-12-30, the reading of a branch with a merge (its sections 3.8 and 14); until the architect closes it, the RFC is not ready for acceptance. |

## Accepted

| No. | RFC | Builds | Note |
|---|---|---|---|
| 002 | [Statements and the record format](accepted/002-statements-and-the-record-format.md) | 0.2.0 | A statement names its speaker's key and its record, and a record names its own keys. Accepted by the owner on 2026-12-30, with the answers to OQ-1, OQ-2, OQ-14 and OQ-16. [Its handoff](handoffs/002-statements-and-the-record-format/README.md) is written, in seven units. The architect built units 01 and 02 ([ADR 0019](../docs/src/adr/0019-the-architect-builds-the-base-crates.md)), and a reviewer who did not build them approved them at a third reading; two sentences that the readings brought into the RFC wait for the owner (OQ-18); the others wait for the authorization of the foundation and for a development team (the roadmap, D-1 and D-2). |

## Implemented

| No. | RFC | Shipped in |
|---|---|---|
| 000 | [RFC lifecycle policy](done/000-rfc-lifecycle-policy.md) | The policy that the owner's projects share, as the owner placed it here on 2026-12-28. |
| 001 | [The ground](done/001-the-ground.md) | 0.1.0. The workspace, the gates, CI, the policy for dependencies, and what the program does at a defect of its own. Accepted on 2026-12-28, by the owner's word to build it. The architect built it: [the handoff](handoffs/001-the-ground/README.md). |

## Archive

None.

## To be written

They get a number when their file is first written. The roadmap gives their order.

| Subject | Builds |
|---|---|
| Actors and keys: actors, bindings, acceptance, personal records | 0.4.0 |
| Pages: the words of each basis, languages, static pages | 0.5.0 |
| Following: sources, copies with no signing key, observations, storage | Phase 2 |
| The host: pages and a read API served; sign-in and accounts | Phase 2 |
| Operation: export, deletion, moderation, backup | Phase 2 |

## Writing an RFC

Start from [`templates/rfc.md`](templates/rfc.md). Name the file `NNN-slug.md` with the next free number, and put it in `proposed/`. A number is never reused and never changes. When an RFC moves to another folder, its `Status` field, this index and the links that lead to it change in the same commit.
