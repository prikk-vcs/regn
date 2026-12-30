# ADR 0019: The architect builds the base crates

| | |
|---|---|
| **Status** | Established: the architect builds the foundation of the codebase before a development team exists. Proposed: what that covers, and how it is reviewed. |
| **Date** | 2026-12-30 |
| **Decided by** | The owner, on 2026-12-30. The rest awaits the owner. |
| **Concerns** | RFC 002 and its handoff; the roadmap, sections 5 and 8; [ADR 0015](0015-the-shared-rules.md); [ADR 0017](0017-the-architect-builds-the-ground.md). |

## Context

The architect built the ground, RFC 001, by the owner's decision ([ADR 0017](0017-the-architect-builds-the-ground.md)), and that record covers RFC 001 and nothing more. On 2026-12-30 the owner accepted RFC 002, and the architect wrote its handoff in seven units. The build of 0.2.0 then waited for two things of the owner's: the authorization of the foundation, and a development team. regn still has no team.

## Decision

**The architect builds the foundation of the codebase now, and the development team is organized later.**

The owner's words, on 2026-12-30:

> Is it available and reasonable for you to carefully build the foundation of the development environment and the codebase now ? I will organize dev team later. However, I would like you to build it, the foundation, carefully for long-term development and maintenance.

The architect answered that it is, within a boundary. This is established.

What follows is the architect's reading and proposal. It holds until the owner says otherwise.

1. **The foundation of the codebase is the two crates that depend on nothing, and on which every later crate stands:** `regn-json` and `regn-model`, units 01 and 02 of the handoff of RFC 002. One reads a text that is already in memory. The other has no input and no output at all. Neither prints a sentence that a person reads, and every rule in them can be tested to its end. A careful build counts most there, and a build by the design's own author does the least harm there.
2. **Units 03 to 07 stay with the development team:** the reader of records with its set of prepared files, the two commands, every sentence that a person acts on, the pages, and the release. They wait for the authorization of the foundation and for the team, as before.
3. **The foundation of the development environment is the ground of RFC 001, which is built.** The two crates add one planted fault to it. What the build shows to be missing for a team is named in the review request, and not built on the side.
4. **The rule that nobody reviews their own code is kept as in ADR 0017.** The build follows the handoff's units. Each test is shown to fail on the fault that its unit names. Before the two units count as done, a reviewer who did not build them reads both against the RFC and the units, without the builder's account. The development team, when it starts, reads them first and writes what it finds.
5. **Where the build proves the design wrong, the design is corrected first,** in the RFC and in a commit that says why.
6. **This is no release.** No tag is made, the version stays, and no crate is published.
7. **The other documents of the foundation stay proposed.** This decision does not authorize the charter, the development plan or the roadmap.

## Alternatives

- **Wait for the development team.** The base would wait with it, and the team would start with nothing proven under it.
- **The architect builds all of 0.2.0.** The sentences that `regn write` prints are the ones people act on: they are better worded by one and reviewed by another. And a handoff is tested only when somebody other than its author builds from it; units 03 to 07 keep that test.
- **Empty crates only, as a frame.** An empty crate proves nothing, and is one more thing to keep.

## Consequences

- The team starts at unit 03, on a base that is built, tested and read.
- Units 01 and 02 of the handoff are not tested by a stranger's build. The independent reading of point 4 stands in for it, and is weaker.
- While the architect builds, the RFC on agreement by several keys waits. It is needed before decision point 1, and no earlier.

## What would change it

The owner's word: to stop earlier, or to let the architect go on to a further unit.
