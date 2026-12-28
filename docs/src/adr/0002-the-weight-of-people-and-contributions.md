# ADR 0002: regn carries the weight of people and contributions

| | |
|---|---|
| **Status** | Proposed. The first sentence of the decision is established. |
| **Date** | 2026-12-28 |
| **Decided by** | The owner, 2026-12-28, for the first sentence. The rest awaits the owner. |
| **Concerns** | The charter, sections 1, 4, 5 and 6; requirements PU-7, INT-1 to INT-3; non-goals NG-3, NG-4. |

## Context

Prikk knows keys and no people. Planeter knows accounts on one forge and defers portable identity and federation. Neither records work that leaves no patch in a form that travels. The preliminary studies described a "contribution graph" and asked where it should live.

The ecosystem already has a pattern: each companion carries a weight that Prikk refuses, so that Prikk stays small.

## Decision

1. **regn is a separate companion project beside Prikk and Planeter.** *(Established. The owner: "regn is conceived as a separate companion project that cooperates with Prikk VCS and Planeter Forge, while maintaining clear architectural and organizational boundaries.")*
2. The weight that regn carries is **people and what they did**: the meaning of a statement about a contribution, the record format, actors and their keys, consent and visibility, views of people and projects, discovery.
3. **Dependencies point one way.** regn depends on Prikk and may read Planeter. Neither depends on regn.
4. **regn uses only public interfaces:** Prikk's command and its reports; Planeter's read API and its HTTPS transport. It reads no internal file, no library crate and no database of either.
5. **regn works without Planeter.**
6. **Requests go through the owner.** What regn would like from a neighbour is written with its evidence and conveyed by the owner.

## Alternatives

- **A feature of Planeter.** It would tie people's records to one forge, which is the opposite of portable, and it would load the forge with a weight that it has chosen to defer.
- **A feature of Prikk.** Prikk refuses identity on purpose, and it should.
- **A project with no tie to Prikk.** It would have to bring its own signing, keys and history. See [ADR 0006](0006-records-live-in-prikk-history.md).

## Consequences

- regn follows Prikk's releases and repeats its measurements for each ([Upstream](../project/upstream.md)).
- Some things regn would like are not there, and regn waits or asks instead of reaching in.
- regn can be explained in one sentence beside its neighbours, and each stays small.

## What would change it

A decision of the owner about the shape of the ecosystem.
