# ADR 0017: The architect builds the ground

| | |
|---|---|
| **Status** | Established: who builds the ground. Proposed: what that covers, and how the build is reviewed. |
| **Date** | 2026-12-28 |
| **Decided by** | The owner, on 2026-12-28, for who builds. The rest awaits the owner. |
| **Concerns** | RFC 001; the roadmap, section 5; [ADR 0015](0015-the-shared-rules.md). It answers the open question OQ-13. |

## Context

The shared rules divide the work: the architect designs, hands over and reviews, and a development team builds ([ADR 0015](0015-the-shared-rules.md)). When the foundation was published, regn had no development team, and the question of who builds the ground was put to the owner as OQ-13. The architect leaned towards waiting for the team, because nobody should review their own code.

## Decision

**The architect builds the ground: the workspace, the gates, CI and the first command, as RFC 001 designs them.**

The owner's words, on 2026-12-28:

> I would like you to **build the foundation on the codebase** when the documentation, the architecture, and design at our first stage are ready.

and, later the same day, about that build:

> Proceed carefully on it. Besides, update the documentation together with the implementation if necessary or reasonable.

This is established. With it RFC 001 is accepted, and its build starts.

What follows is the architect's reading and proposal. It holds until the owner says otherwise.

1. **"The foundation on the codebase" is RFC 001, and nothing more.** No crate of RFC 002 or of a later RFC is created by it. Those RFCs are proposed, and questions of the owner's are open in them.
2. **The other documents of the foundation stay proposed.** This decision does not authorize the charter, the requirements, the development plan or the roadmap. Nothing in the ground depends on a question that is open: the ground knows no statement, no record and no key.
3. **The rule that nobody reviews their own code is kept in another way.**
   - The build follows a handoff with units, as a development team's would. Each unit ends with a review request that says what was run and what it gave.
   - **Each gate is delivered with a planted fault on which it fails.** A check then does not rest on its author's word.
   - **Before the architect asks for the tag of 0.1.0, a reviewer who did not build the ground reads all of it** against the RFC, and without the builder's account of it. The outcome is written into the handoff. The owner may be that reviewer, or name one.
   - **The development team, when it starts, reads the ground first** and writes what it finds, before it builds on it.
4. **Where the build proves the design wrong, the design is corrected first**, in the RFC and in a commit that says why. The history of the RFC lists each correction.
5. **The tag of 0.1.0 stays the owner's**, as every tag does.

## Alternatives

- **The development team builds the ground.** This was the architect's leaning in OQ-13. The owner decided otherwise. The team does not exist yet, and the ground would have waited for it.
- **The architect builds more: the crates of the model and of the record format as well.** They rest on RFC 002, which is not accepted and holds open questions of the owner's. Code written before those answers would decide them by the back door.

## Consequences

- The ground exists before the team does. The team starts on real code, and can see every gate fail on its planted fault.
- The first cycle of the roadmap no longer has to build the ground. The roadmap says what the cycle is used for instead, as a proposal.
- While the architect builds, the measurements that RFC 002 and RFC 003 wait for do not advance. They stay the architect's (the roadmap, dependency D-9).
- A design that its own author builds is tested less hard than one that a stranger must understand. Points 3 and 4 are there for that, and they are weaker than a second pair of hands. The team's first reading is the real test.

## What would change it

The owner's word. If the independent reading of point 3 finds the ground unfit to build on, 0.1.0 waits, and the team's reading comes first.
