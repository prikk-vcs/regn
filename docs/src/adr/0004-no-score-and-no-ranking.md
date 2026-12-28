# ADR 0004: No score and no ranking of people

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, principle 1 and non-goal NG-1; requirement EV-7; threat T-13. |

## Context

The best-known picture of contribution is a grid of squares that counts activity by day, on one platform, for code alone. Counting has known effects. Where a visible count or a reward depends on the number of contributions, contributions are made for the count: maintainers have been flooded with worthless changes during events that rewarded the number of contributions. Counts also press on people: a gap in the grid reads as absence, whatever its reason.

regn's purpose is to help people find each other. A score answers a different question: who is worth more.

## Decision

1. **regn computes no number for a person:** no score, no reputation, no level, no streak.
2. **No list orders people by an amount,** and no surface compares one person's amount with another's. Lists of people are ordered by name, by time, or by relevance to the reader's question.
3. **A plain fact may contain a number** where the number is the fact: "this record holds fourteen statements", or "the record names two maintainer keys". It is shown with the thing it belongs to, never as a rank and never in a table that invites comparison. Nothing is counted for a person.
4. **regn offers no feature whose purpose is to judge a person** for hiring, payment or rank.

## Alternatives

- **A score that people opt into.** Those who opt out are then read as having something to hide, and the pressure returns.
- **Scores for projects only.** Lists of "most active contributors" follow at once.
- **Badges for milestones.** A count in another form.
- **Leave it to each host.** The model would then have to carry what a host needs to rank, and a network of hosts would be judged by its harshest one.

## Consequences

- regn will look less exciting than a leaderboard. That is intended.
- Discovery must work by kind of work, topic and shared history, without "top" lists. This is harder to design and is the work of phase 3.
- A host's operator who changes the program to rank people acts against the charter; regn does not help them, and the read API offers no ordering by amount.

## What would change it

Nothing short of a change of the charter by the owner.
