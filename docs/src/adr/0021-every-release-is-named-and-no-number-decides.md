# ADR 0021: Every release up to 1.0 is named, and no number decides a step

| | |
|---|---|
| **Status** | Established. The owner asked for the detailed schedule and said that the step from v0 to v1 needs the owner's decision; the architect wrote the schedule and its two rules; and the owner authorized them, all on 2027-01-02. |
| **Date** | 2027-01-02 |
| **Decided by** | The owner, on 2027-01-02. |
| **Concerns** | `ROADMAP.md`, sections 2, 4 and 6 to 9; the [charter](../project/charter.md), section 8; [ADR 0018](0018-the-schedule-holds-no-calendar.md). |

## Context

The roadmap that the owner authorized on 2026-12-31 ([ADR 0020](0020-the-foundation-is-authorized.md)) named the five releases of phase 1 and stopped there. Its sixth rule said that nothing beyond the next decision point is scheduled in detail. Beyond decision point 1 it held a list of themes, without numbers, which was "planned when the decision point is passed".

Two things in it could be read as a course that runs by itself. The list of releases ended at 0.5.0, so a reader could take 1.0 for what follows 0.9.0. And the plan of 0.4.0 said that the record format "was changed once on purpose", as a thing to be done, with no decision of the owner named for it.

## Decision

The owner said, on 2027-01-02:

- **A more detailed schedule is required,** and the roadmap is to consider 0.10.0 and later as well. The aim is robust structures and sophisticated designs, suitable for long-term development and operation.
- **The update from v0 to v1 is not determined mechanically.** It requires the owner's clear confirmation and decision.

These are established. What follows was the architect's reading and proposal. **The owner authorized it on the same day,** as the roadmap held it.

1. **The roadmap names every release up to the decision on 1.0:** its theme, its design, what it needs, and when it is done. The sixth rule of the schedule is changed to say so.
2. **A release beyond the next decision point is the plan for the case that the owner says *go on* there.** The decision points stay what they were: at each the owner may go on, change course or stop, and a change of the plan is recorded. A detailed plan does not make the decision.
3. **"From v0 to v1" is read of two steps, and both are the owner's.** The words fit the version of regn, where 1.0 follows a `0.N.0`, and the format of the record, where `regn-statement-v1` follows `regn-statement-v0`. The architect did not know which was meant, and wrote the rule for both. The owner authorized the rule so. Neither reading takes anything from the owner.
   - **The version.** After 0.9.0 comes 0.10.0. No count and no finished list leads to 1.0: the owner decides it, against the goals of the charter.
   - **The format.** The RFC that defines a format of the record asks the owner, by name and apart from its other points, whether that format takes the place of the one before.
4. **Three things changed in the order, for the long run.** What a host shows can be built again from the first release that shows anything. No release keeps something about a person that it cannot give back and delete. The project's own host runs from the first release that shows a page, so that the decision on a public host looks at a host that went through upgrades.
5. **One release before 1.0 adds no capability.** It writes down what 1.0 promises and holds the program to it. The owner says when it is built.
6. **The handoff of a release, with its units, is still written only when its RFC is accepted.** Detail in the schedule is no design.

## Alternatives

- **Keep the sixth rule, and add numbers to the list of themes.** It would give the numbers and not what the owner asked for: what each release needs and when it is done.
- **Plan each phase in detail when its decision point is passed.** That was the rule, and its reason stands: what a phase teaches should shape the next. The reason is kept in another way. The plan beyond a decision point is one that the decision point can change, and no RFC of a phase is written before the decision point that the phase waits for.
- **Read "v0 to v1" of the version alone, or of the format alone.** Either could leave the other step to run by itself, against the owner's word if the other was meant.

## Consequences

- **The roadmap is longer, and more of it can turn out wrong.** A release far ahead is named on what is known today. The roadmap says so, and its history records each change.
- **A reader can see what 1.0 would need,** and that no release is 1.0 by its number.
- **The owner is asked for one more decision with every format of the record.** It is asked together with the acceptance of that format's RFC, so it costs no further wait.
- **Until decision point 2 no host is open to the public, and no release is offered for running one.** The architect added this after the authorization, on the owner's word to check the schedule carefully: the releases before 0.9.0 lack what a public host needs, and a schedule that puts a running host early must say what that host is not.

## What would change it

The owner's word. A decision point changes the releases that lie beyond it, and the roadmap records that.
