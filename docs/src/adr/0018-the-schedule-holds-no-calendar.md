# ADR 0018: The schedule is an order with conditions, and holds no calendar

| | |
|---|---|
| **Status** | Established: the roadmap and the schedule need no calendar, and hold no window of dates unless one is necessary and reasonable. Proposed: what the architect takes for necessary and reasonable, and what a cycle is without a length. |
| **Date** | 2026-12-29 |
| **Decided by** | The owner, on 2026-12-29. The rest awaits the owner. |
| **Concerns** | `ROADMAP.md`; the [development plan](../project/development-plan.md); [ADR 0001](0001-decisions-are-recorded.md); [ADR 0015](0015-the-shared-rules.md). |

## Context

The project is schedule-first ([ADR 0015](0015-the-shared-rules.md)): a roadmap, milestones and a release cycle exist before code, and the owner authorizes them.

The roadmap that the architect proposed on 2026-12-28 was a calendar. It counted from a start that it assumed to be a certain Monday, gave every release and every acceptance of an RFC a day, set the cycle at two weeks, and asked the owner for each decision "by" a day. When the ground was built ahead of that start, the architect asked the owner whether the dates stay or move.

## Decision

**The schedule of regn is an order with conditions. It holds no calendar.**

The owner's words, on 2026-12-29:

> as to the dates, our road map and schedule do not require calendar. No date window unless necessary and reasonable.

This is established. What follows is the architect's reading and proposal. It holds until the owner says otherwise.

1. **The roadmap says what comes after what, and on which conditions.** A phase, a release and an RFC each have conditions for their start and for being done. The roadmap names no day for anything that is still to come, and no day on which the work starts.
2. **A cycle is one release, and has no length.** It is the steps from an accepted design to a tag, each with the condition that ends it. No step is a number of days.
3. **The owner is asked for a decision before an event**, never by a day: before the build of a release starts, before a tag, at a decision point.
4. **"Schedule first" is kept.** The roadmap, its milestones and the cycle exist before code and are managed. What is managed is the order, the scope of each release, and the conditions.
5. **Where a date or a span of time is necessary and reasonable, it stands with its reason beside it.** The architect takes these for such:
   - **A record of what happened:** the day of a decision, of a release, of a measurement. It says when something was, and promises nothing. The changelog, the histories and these records keep such days.
   - **A day that somebody outside the project sets:** a law, or a release of a neighbour.
   - **A span that a promise to a person needs:** how soon a report of a vulnerability is answered, for example. No document of the project holds such a span today. One that is proposed goes to the owner with its reason.

   A time that is the matter itself is no schedule and is not touched by this: the period of work that a statement names, for example.
6. **How fast the work goes is told afterwards, and by what is done.** Section 1 of the roadmap says where things stand, what is waited for, and whose it is. The changelog gives each release its day.

## Alternatives

- **The calendar as it was proposed: target days, counted from an assumed start.** The owner decided otherwise. The architect's own account of it: every day rested on two things that nobody knew, when a development team can start and when the Prikk that regn needs is published, and Prikk's roadmap gives no date. An assumption that is printed as a day is read as a promise.
- **Cycles of a fixed length, without days.** A fixed length is a window. It also turns the project's rule around: to fit the window, the scope or the gates would give way, and the rule is that they do not.
- **No schedule.** It would break "schedule first". An order with conditions is a schedule.

## Consequences

- **Nobody can read from the roadmap when a release comes.** That is true to what is known.
- **No missed day shows that the work has stalled.** What shows it instead is in the roadmap itself: where things stand, what each next step waits for, and whose that is. A wait that belongs to nobody is a defect of the roadmap.
- The owner's decisions are asked for in the order of what they hold up, and the roadmap says for each what waits for it.
- The parts of the first roadmap that argued for two weeks are kept as conditions where they still hold: one acceptance and one authorization are asked of the owner for each release, and the record format rests between releases.

## What would change it

The owner's word. A day that the world outside sets, such as a legal duty or an event with others, enters the roadmap with its reason.
