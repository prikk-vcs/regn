# Roadmap

| | |
|---|---|
| **Document** | The schedule of regn: its phases, its releases with their themes and target dates, the release cycle, and the order of the RFCs. |
| **Status** | **PROPOSED by the architect on 2026-12-28. Not authorized.** The owner reviews and authorizes the roadmap. Until then nothing here is a commitment. One thing is built ahead of it, by the owner's word of 2026-12-28: the ground (section 5). |
| **Changes** | By the owner's decision only. Each change is recorded in section 10, with its date and its reason. |
| **Strategy** | Why the work has this order is argued in the [development plan](docs/src/project/development-plan.md). This file says when. |

## 1. Where things stand

**2026-12-29: phase 0, the foundation.** The ground is built, and is not released. There is no release.

- The charter, the requirements, the model, the architecture, the threat model, seventeen decision records, the development plan and this roadmap are **proposed**. What the owner had already decided is marked as established in each of them.
- **RFC 001 is accepted** since 2026-12-28: the owner told the architect to build the ground ([ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md)). RFC 002 and RFC 003 are **proposed**. Each of the three was revised before the first publication, after three independent reviews; each lists what changed in its own history.
- The book is published from `main` by a workflow, at <https://prikk-vcs.github.io/regn/docs/>.
- The central idea was **measured twice** on the published Prikk 0.71.0. A statement written as a file is signed by its author's key and sealed by a maintainer's key, and a copy that holds no key reads both back. The second measurement, and Prikk's own reference, set the limit: a signature is kept beside its patch and names no repository, and every copy chooses the keys that it adopts. So a statement names its speaker's key and its record, and a record names its own keys. RFC 003 holds the results and what is still to be measured.
- **The ground exists**, built by the architect in six units ([the handoff](rfcs/handoffs/001-the-ground/README.md)): a workspace with the command `regn`, which prints its version and its help; the gates, each proven on planted faults; the guard for heavy runs; and CI on Linux, macOS and Windows. **It was read twice** by reviewers who did not build it, on 2026-12-29, and corrected after each reading. The owner had named no reviewer, so the architect chose both. Section 7 of the handoff lists what each reading found, and every answer.
- **Next:** the owner says whether the two readings are the reading that [ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md) asks for, or names another reviewer. Then the tag of 0.1.0 is the owner's to authorize (section 9). The owner's review of the foundation goes on beside it.

## 2. The rules of the schedule

1. **Design leads the build by one cycle.** The RFC of a cycle is accepted before the cycle starts. A cycle whose design is not accepted does not start.
2. **One theme for each release.** A release is a theme delivered, with its tests and its documentation.
3. **Quality gates are never traded for a date.** A date that moves is recorded in section 10 with its reason.
4. **A date is a target.** Each counts from a start, T0, that is defined in section 5.
5. **The owner authorizes** this roadmap, the acceptance of each RFC, each release tag, and the way on at each decision point.
6. **Nothing beyond the next decision point is scheduled in detail.** What lies beyond is named, so that nobody is surprised, and planned when the decision point is passed.

## 3. The release cycle

**A cycle is two weeks and ends with one release.**

| When | What happens | Who |
|---|---|---|
| Before the cycle | The RFC of the cycle is accepted. Its handoff is written. | The owner accepts. The architect writes. |
| Week 1, and the first three days of week 2 | The units of the handoff are built, each with its tests and its documentation, and each is reviewed as it arrives. | The development team builds. The architect reviews. |
| The last two days | The release candidate: every gate on CI, the changelog, the security review, the threat model brought up to date. | The team and the architect. |
| The last day | The tag. | **The owner authorizes it.** |
| All through the cycle | The RFC of the next cycle is written, and what it needs is measured. | The architect. |

**The ground is the exception.** The owner decided on 2026-12-28 that the architect builds it ([ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md)). It is built before the first cycle, and section 5 says what that cycle is then used for.

**Versions.** `0.N.0` for a theme, `0.N.P` for a correction. Before 1.0 a minor version may change anything, and the changelog says what. A tag is the bare version, with no letter before it.

**Why two weeks.** The neighbouring projects release more often than that. regn's cycle is set by three things: each cycle asks the owner for one acceptance and one authorization, and not more; the record format must rest between changes, because repositories will hold it; and the team is new to the project. The owner can shorten the cycle when these no longer hold.

## 4. Phases and decision points

| Phase | Purpose | Releases | Ends at | Target |
|---|---|---|---|---|
| **0. Foundation** | Agree what regn is. | none | The owner's authorization. | By T0: 2027-01-11, assumed |
| **1. The record and the tool** | Show that a project wants such a record, and that a record in Prikk history can be read without claiming more than its signed text says. | 0.1.0 to 0.5.0 | **Decision point 1:** is the record worth a host? | The releases in the first quarter of 2027; the decision point on 2027-04-02 |
| **2. A host** | Show that people want to decide how they appear. Reach people who do not use Prikk. | Four, by today's estimate. | **Decision point 2:** a public host, and a host run for others? | The second and third quarters of 2027, if decision point 1 says go on |
| **3. The network** | Show that relations across projects help people. | To be planned. | **Decision point 3:** many hosts, and bridges? | Not before the fourth quarter of 2027 |
| **4. Many hosts** | Make "potentially federated" real, as far as the owner decides. | To be planned. | | After decision point 3 |
| **1.0** | | | An explicit decision of the owner, against the goals of the charter. | Not scheduled |

What the architect brings to each decision point, and when it is enough, is fixed in advance in the [development plan](docs/src/project/development-plan.md), section 5.

## 5. The releases of phase 1

**T0** is the first Monday on which both hold: the owner has authorized the foundation, and a development team can start. **The dates below assume T0 = Monday 2027-01-11.** If T0 moves, every date moves with it.

**The ground does not wait for T0.** The architect builds it from 2026-12-28 on ([ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md)). *Proposed:* the dates of the other releases stay as they are, and the first cycle is used for what the ground no longer needs it for. The team reads the foundation and the ground, and writes what it finds. The architect corrects the ground, and makes the measurements that RFC 002 waits for (D-9). 0.1.0 is tagged when the owner authorizes it, at the latest on the last day of cycle 1. *The alternative is the owner's to choose:* every later release moves forward by one cycle. It needs RFC 002 accepted by T0, and so the owner's four answers and the architect's measurement two weeks earlier than planned.

Cycle *n* begins on the Monday T0 + 2(*n* − 1) weeks and ends on the Friday of its second week. **A release's target is the last day of its cycle.**

| Release | Theme | Design | Needs | Target | It is done when |
|---|---|---|---|---|---|
| **0.1.0** | **The ground.** | RFC 001 | Nothing. The architect builds it. | At the latest the last day of cycle 1: **Friday 2027-01-22** | The workspace builds on Linux, macOS and Windows. Every gate runs on CI, and each was seen to fail on a planted fault. The book builds and its links are checked. From this release the site is published from the release tag. |
| **0.2.0** | **A statement on paper.** The model and the record format. | RFC 002 | The owner's answers to OQ-1, OQ-2, OQ-14 and OQ-16. | The last day of cycle 2: **Friday 2027-02-05** | The tool writes a statement file and checks the structure of a record. A prepared set of right and wrong records exists, and every rule of the format has a test that can fail. |
| **0.3.0** | **Whose word, and the project's seal.** Reading Prikk. | RFC 003 | **Prikk 0.73.0, published.** The owner's answer to OQ-17. | The last day of cycle 3: **Friday 2027-02-19** | The tool checks a record through Prikk and reports each statement with its speaker and its bases, each contribution with its standing, and every fault, for people and for programs. regn's own record exists and passes. |
| **0.4.0** | **People, keys and consent.** | An RFC on actors and keys, to be written. | The owner's answers to OQ-3 and OQ-6. | The last day of cycle 4: **Friday 2027-03-05** | Personal records, actors, bindings made from both sides, acceptance and withdrawal. The format was changed once on purpose, and the way forward for existing records worked. |
| **0.5.0** | **A page a project can publish.** | An RFC on pages, to be written. | The owner's answer to OQ-12. | The last day of cycle 5: **Friday 2027-03-19** | Static pages from a checked record, in the languages that the owner names. An automated check finds any fact on a page that lacks its speaker or its bases. The test with readers is prepared. |
| **Decision point 1** | Is the record worth a host? | The architect's review. | 0.5.0 in use; records of at least three projects; readers for the test. | The last day of cycle 6: **Friday 2027-04-02** | The owner has decided how to go on. |

The open questions `OQ-1` to `OQ-17` are in [Open questions](docs/src/project/open-questions.md).

## 6. After decision point 1

**Indicative. Not scheduled, and not numbered for good.** It is planned in detail when decision point 1 is passed, with what phase 1 taught.

| Phase | Theme of a release | Needs |
|---|---|---|
| 2 | **Following.** Sources, copies with no signing key, observations, storage. A host reaches a record through `prikk remote` or from a file; reaching it from a forge waits for phase 3. | An RFC on following. `prikk remote` measured on a released Prikk. The owner's answer to OQ-9. |
| 2 | **A host that shows.** Pages and a read API, served. | An RFC of the host. |
| 2 | **People at a host.** Sign-in, accounts, each person's choices, profile text. | A sign-in provider to test against. |
| 2 | **Running a host.** Export, deletion, moderation, backup, rebuilding. | |
| | **Decision point 2.** | Thirty days of a host in use. The owner's answer to OQ-15, given before it. The owner's answers to OQ-4 and OQ-7. |
| 3 | **Finding each other.** Discovery without ranking; needs and offers. | |
| 3 | **More voices.** Disputes and endorsements; records and work that a forge holds. | From Planeter: a way to feed a copy that holds no key, a way to learn of changes, and a way for a person to show that a forge account is theirs. None exists today. |
| | **Decision point 3.** | A second operator with a real need. The owner's answer to OQ-8. |

What is deferred beyond this is listed in the [requirements](docs/src/project/requirements.md), section 10.

## 7. The RFC plan

The order is the priority.

| Order | RFC | State on 2026-12-28 | Accepted by | Built in |
|---|---|---|---|---|
| 1 | [001: The ground](rfcs/accepted/001-the-ground.md) | **Accepted.** The architect builds it. | 2026-12-28 | 0.1.0 |
| 2 | [002: Statements and the record format](rfcs/proposed/002-statements-and-the-record-format.md) | Proposed, in its second version, revised after review. Its open points are listed in it; one measurement blocks its acceptance (D-9). | T0 + 2 weeks: 2027-01-25 | 0.2.0 |
| 3 | [003: Reading Prikk](rfcs/proposed/003-reading-prikk.md) | Proposed, in its second version, revised after review. Its measurements go on from now, because RFC 002 rests on them. | T0 + 4 weeks: 2027-02-08 | 0.3.0 |
| 4 | On actors and keys | Not written. | T0 + 6 weeks: 2027-02-22 | 0.4.0 |
| 5 | On pages | Not written. | T0 + 8 weeks: 2027-03-08 | 0.5.0 |
| later | On following; of the host; on operation | Not written. | After decision point 1 | Phase 2 |

An RFC gets its number when its file is first written. The lifecycle is in [`rfcs/done/000-rfc-lifecycle-policy.md`](rfcs/done/000-rfc-lifecycle-policy.md), and [`rfcs/README.md`](rfcs/README.md) is the index.

## 8. What the schedule depends on

| ID | Dependency | Whose | If it is late |
|---|---|---|---|
| D-1 | The authorization of the foundation. | The owner | T0 moves. |
| D-2 | A development team for regn. | The owner | T0 moves. The ground does not wait for it. |
| D-3 | **Prikk 0.73.0, published.** On 2026-12-28 Prikk 0.71.0 is published, 0.72.0 is being built, and the build of 0.73.0 starts after it. Prikk's roadmap gives no date. | Prikk | 0.1.0 and 0.2.0 do not need it. 0.3.0 waits for it, or the owner allows a lower Prikk for that one release. |
| D-4 | The design of `prikk remote` is not frozen. | Prikk | Phase 1 starts no `remote` command, so it is not affected. Phase 2 is designed against the release, not against the proposal. |
| D-5 | Projects that keep the first records. | The owner (OQ-11) | Decision point 1 lacks its evidence and moves. |
| D-6 | Readers for the test of the pages. | The owner and the architect | Decision point 1 moves. |
| D-7 | From Planeter: a way to feed a copy that holds no key; a way to learn of changes; a way to show that an account is one's own. | Planeter | Parts of phase 3 wait. Nothing earlier is affected. |
| D-8 | From Prikk: every signer of a patch, and the public key of every sealing key, in its reports; a published test file for a patch whose signature was replaced. | Prikk, if the owner conveys the requests (OQ-17) | Nothing waits. regn says *not judged* in more cases, and makes the test file with a tool of its own (D-9). |
| D-9 | The measurements that RFC 003, section 4, marks *before acceptance*. The first of them needs a test tool that the architect makes, and RFC 002 waits for it too. | The architect | The acceptance of RFC 002 and of RFC 003 moves, and 0.2.0 and 0.3.0 with it. While the architect builds the ground, these measurements do not advance. |

The risks to the plan, and what is done about each, are in the [development plan](docs/src/project/development-plan.md), section 9.

## 9. What the owner is asked to decide, and by when

| By | Decision |
|---|---|
| **T0**: 2027-01-11 | Authorize, or change: the charter, the development plan, this roadmap and the cycle. Say whether the dates stay, or move forward by one cycle (section 5). |
| Before 0.1.0 is tagged: 2027-01-22 at the latest | Answer OQ-10 (names on the registry). Say whether the site moves to the release tag, as RFC 001 proposes, and whether its environment then stops allowing `main`. Name the reviewer of the ground, or take the two readings of 2026-12-29 by reviewers of the architect's choosing for that reading ([ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md)). |
| T0 + 2 weeks: 2027-01-25 | Accept RFC 002. Answer OQ-1 (where signed statements live, and the role of `prikk remote`), OQ-2 (whose projects come first), OQ-14 (who keeps the list of kinds of work) and OQ-16 (whether one key is enough to change the keys of a record). |
| T0 + 4 weeks: 2027-02-08 | Accept RFC 003. Answer OQ-17 (which requests go to Prikk and to Planeter). |
| Before 0.3.0 is tagged: 2027-02-19 | Answer OQ-11 for regn's own record: which repository keeps it. |
| T0 + 6 weeks: 2027-02-22 | Accept the RFC on actors and keys. Answer OQ-3 (automated agents) and OQ-6 (where "these keys are one person" lives). |
| Before 0.4.0 is tagged: 2027-03-05 | Answer OQ-11 for the other projects that keep the first records. |
| T0 + 8 weeks: 2027-03-08 | Accept the RFC on pages. Answer OQ-12 (languages). |
| Each release | Authorize the tag. |
| Decision point 1: 2027-04-02 | Go on, change course, or stop. |
| With the RFC on following | OQ-9 (a source that disappears or becomes private). |
| Before others are invited | OQ-5 (how the project is governed). |
| Before decision point 2 | OQ-15 (who reviews the duties of an operator). |
| Decision point 2 | OQ-4, OQ-7. |
| Decision point 3 | OQ-8. |

## 10. Changes to this roadmap

| Date | Change | Reason |
|---|---|---|
| 2026-12-28 | First proposal. | The start of the project. Two reviews and a second measurement corrected the foundation before it was published; what they changed is in the history of the charter and of each RFC. |
| 2026-12-28 | The ground is built by the architect, and does not wait for T0. RFC 001 is accepted. T0 no longer depends on it. The use of the first cycle is proposed anew (section 5). | The owner's decision of the same day on who builds the ground ([ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md)), and the owner's word to proceed with it. |
| 2026-12-28 | The ground is built: units 01 to 06 of its handoff. 0.1.0 is not tagged: it waits for the reading by a reviewer who did not build it, and for the owner. | The build of RFC 001. What the build corrected in the design is in the history of the RFC. |
| 2026-12-29 | The ground was read twice by reviewers who did not build it, and corrected after each reading. No date moves. 0.1.0 waits for the owner: for the word on the reviewer, and for the tag. | The readings that ADR 0017 asks for before the tag. What they changed in the design is in the history of RFC 001, and every finding with its answer is in the handoff. |
