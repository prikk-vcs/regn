# Decision records

A decision record states **one decision of lasting effect**: what was decided, by whom, why, what else was weighed, and what would change it. It is short, and it is never deleted. A decision that is replaced stays, marked with the record that replaced it.

[ADR 0001](0001-decisions-are-recorded.md) says how records, RFCs and the roadmap divide the work between them.

## Status

Every record carries one of these, and this is how the book keeps decided things apart from proposed ones.

| Status | Meaning |
|---|---|
| **Established** | Decided. The record says by whom and when: the owner, or a rule that the owner's projects share. Only the words that were given are established. What the architect reads into them is proposed, and the record says so. |
| **Proposed** | The architect recommends it, with reasons and alternatives. It holds only when the owner authorizes it. |
| **Proposed, needs validation** | As *proposed*, and the record names the evidence that is still missing. |
| **Superseded** | Replaced by the record it names. |
| **Withdrawn** | No longer proposed. The record says why. |

**The charter is authorized, and most records are still proposed.** The owner authorized the charter, the development plan and the roadmap on 2026-12-31 ([ADR 0020](0020-the-foundation-is-authorized.md)). A principle or a non-goal of the charter is established by the charter. A record that draws a design from one stays *proposed* for what it adds, until an accepted RFC builds on it.

## Index

| No. | Decision | Status | Decided by |
|---|---|---|---|
| [0001](0001-decisions-are-recorded.md) | Decisions are recorded where they can be found | Proposed | |
| [0002](0002-the-weight-of-people-and-contributions.md) | regn carries the weight of people and contributions | Proposed; its first sentence is established | the owner, 2026-12-28, for the first sentence |
| [0003](0003-a-speaker-and-bases-for-every-statement.md) | A speaker and bases for every statement | Proposed | |
| [0004](0004-no-score-and-no-ranking.md) | No score and no ranking of people | Proposed | |
| [0005](0005-only-the-person-attaches-a-name.md) | Only the person attaches a name, and personal data stays out of signed history | Proposed | |
| [0006](0006-records-live-in-prikk-history.md) | Signed records live in Prikk history | Established for the first records; its validation goes on | the owner, 2026-12-30 |
| [0007](0007-regn-holds-no-key-and-signs-nothing.md) | regn holds no key and signs nothing | Proposed | |
| [0008](0008-prikk-through-its-command.md) | Prikk through its command, from 0.74.0 | Proposed; the lowest version is established, with one exception for the guide of 0.2.0 | the owner, 2026-12-28 and 2026-12-29, for the lowest version; 2026-12-31, for the exception |
| [0009](0009-the-record-first-a-host-second.md) | The record and the tool first, a host second | Proposed | |
| [0010](0010-one-program-sqlite-first.md) | One program, and SQLite first | Proposed | |
| [0011](0011-pages-rendered-on-the-server.md) | Pages rendered on the server | Proposed | |
| [0012](0012-sign-in-is-not-signing.md) | Sign-in is not signing | Proposed | |
| [0013](0013-many-hosts-by-copying-records.md) | Many hosts by copying records; protocols at a decision point | Proposed | |
| [0014](0014-an-actor-is-not-an-account-and-not-a-key.md) | An actor is not an account and not a key | Proposed; the identifier is open | |
| [0015](0015-the-shared-rules.md) | The shared rules | Established | the owner's shared project rules |
| [0016](0016-a-record-names-its-own-keys.md) | A record is identified by its root, and names its own keys | Established, with RFC 002; one key to change the keys holds for the first format | the owner, 2026-12-30 |
| [0017](0017-the-architect-builds-the-ground.md) | The architect builds the ground | Established; what it covers and the rest of how the build is reviewed are proposed | the owner, 2026-12-28, for who builds; 2026-12-29, for a third reading before the tag |
| [0018](0018-the-schedule-holds-no-calendar.md) | The schedule is an order with conditions, and holds no calendar | Established; what counts as a necessary date, and what a cycle is without a length, are proposed | the owner, 2026-12-29 |

## The principles, and where each is argued

| Principle of the [charter](../project/charter.md) | Records |
|---|---|
| 1. People, not scores | 0004 |
| 2. Say who says it | 0003, 0016 |
| 3. Only you say who you are | 0005, 0014 |
| 4. Your record is yours | 0006, 0013, 0016 |
| 5. Publishing is a one-way door | 0005 |
| 6. A secret never travels, and regn signs nothing | 0007, 0012 |
| 7. Carry the weight; do not absorb the neighbours | 0002, 0008 |
| 8. Small, plain, and late to decide what can wait | 0009, 0010, 0011, 0013 |

## The form of a record

```text
# ADR NNNN: the decision, as a sentence

| Status | Date | Decided by | Concerns |

## Context        what made a decision necessary
## Decision       what is decided, in sentences that can be checked
## Alternatives   what else was weighed, and why not
## Consequences   what follows, the costs included
## What would change it
```

A new record takes the next number. A number is never reused.
| [0019](0019-the-architect-builds-the-base-crates.md) | The architect builds the base crates | Established; what it covers and how it is reviewed are proposed | the owner, 2026-12-30 |
| [0020](0020-the-foundation-is-authorized.md) | The foundation is authorized | Established | the owner, 2026-12-31 |
| [0021](0021-every-release-is-named-and-no-number-decides.md) | Every release up to 1.0 is named, and no number decides a step | Established; the reading of "v0 to v1" and the releases that the roadmap names are proposed | the owner, 2027-01-02 |
