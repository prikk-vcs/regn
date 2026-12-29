# ADR 0001: Decisions are recorded where they can be found

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, section 11; requirement PU-8. |

## Context

regn starts from several preliminary studies that proposed many things at once, some of which contradict each other and some of which rested on older versions of Prikk and Planeter. The owner's assignment for this foundation asks to "distinguish established decisions from proposals that still require validation". A project that is meant to last also needs to know, years later, why something is as it is.

The owner's projects already share a rule: plans are tracked in the roadmap or in RFCs, and changes in RFCs or in the changelog.

## Decision

Four kinds of document carry decisions, and each has one job.

| Document | Its job | Its life |
|---|---|---|
| A **decision record** (this folder) | One decision of lasting effect: what, who, why, what else, what would change it. | Never deleted. Replaced by a newer record that names it. |
| An **RFC** (`rfcs/`) | A change to be built: what is true today, the design, what is not in it, the checks that must be able to fail. | Moves through the folders of the lifecycle policy; never deleted. |
| The **roadmap** (`ROADMAP.md`) | In which order, and on which conditions: phases, versions, the order of RFCs. It holds no calendar ([ADR 0018](0018-the-schedule-holds-no-calendar.md)). | Kept current. The owner authorizes it. |
| **Open questions** (in this book) | What is not decided, and whose decision it is. | A question leaves when it is decided, and points to where. |

Every decision carries a **status** from the fixed list in the [index](index.md). Every statement of fact in a design says how it is known: measured, read, told or assumed.

An RFC that makes a decision of lasting effect adds or changes a decision record in the same change.

## Alternatives

- **RFCs only.** Planeter records decisions inside its RFCs. It works there, but a reader must know which RFC holds which decision, and RFCs are long. A short record per decision is easier to find and to authorize.
- **A single list of decisions.** Easy to scan, hard to argue in: alternatives and consequences need room.
- **Decisions in issues or chat.** Not kept with the source, and not reviewable.

## Consequences

- There are two places to look, records and RFCs. The index of each names the other where they meet.
- A record must be kept true. A decision that changes without its record changing is a defect, and a review looks for it.

## What would change it

If the records and the RFCs drift apart in practice, one of the two is given up, by a new record.
