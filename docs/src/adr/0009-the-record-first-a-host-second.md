# ADR 0009: The record and the tool first, a host second

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner, with the roadmap. |
| **Concerns** | The charter, principle 8; the [development plan](../project/development-plan.md); requirements CAP-1 to CAP-7. |

## Context

The owner asked for "a realistic development strategy that validates the project's essential value without premature complexity", and to "optimize for long-term soundness, not implementation speed or short-term convenience".

The preliminary studies recommended a central web service as the first step, designed in modules, with a decision point before federation.

regn's worth rests on suppositions that are not proven: that a project wants such a record at all (H1), that a record in Prikk history can be read without claiming more than its signed text says (H2), that people want the control that regn gives them (H3), and that relations across projects help people (H4).

## Decision

1. **Phase 1 builds the record and the tool, and nothing that serves:** the statement model, the record format, the reading of Prikk, personal records, the checks, and static pages.
2. **Phase 2 builds a host**, after the owner's decision at decision point 1.
3. **Phase 3 builds the network; phase 4, many hosts.** Each begins after a decision point.
4. **regn keeps its own record with regn**, from the first release that can check one.
5. **At a decision point the architect brings evidence and the owner decides:** go on, change course, or stop. The evidence for each is fixed in advance, in the development plan.

## Alternatives

- **A host first.** It shows something to click sooner, and it reaches people without Prikk at once. But it makes the host the origin of the data, and portability cannot be added to such a system afterwards. It also spends the first months on accounts, sign-in, moderation and personal data, which test neither H1 nor H2.
- **Everything at once.** Three unproven things together, and no early point at which to stop cheaply.
- **A protocol between hosts first.** It designs the meeting of hosts that do not exist.

## Consequences

- The first phase reaches only people who use Prikk. The network is not visible until phases 2 and 3.
- The record format gets the first and calmest attention, which is right for the part that must last.
- If H1 or H2 fails, the project learns it after a few small releases and before a server exists.
- The pages that the tool makes and the pages that a host serves share their templates, so phase 1's work is not thrown away.

## What would change it

The owner deciding that reaching people without Prikk early matters more than proving the record first. Then phases 1 and 2 would overlap, at the cost of the early stopping point.
