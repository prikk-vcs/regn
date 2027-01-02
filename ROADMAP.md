# Roadmap

| | |
|---|---|
| **Document** | The schedule of regn: its phases, its releases with their themes and their conditions, the release cycle, and the order of the RFCs. It is an order, and holds no calendar ([ADR 0018](docs/src/adr/0018-the-schedule-holds-no-calendar.md)). |
| **Status** | **AUTHORIZED by the owner on 2026-12-31** ([ADR 0020](docs/src/adr/0020-the-foundation-is-authorized.md)). The architect proposed it on 2026-12-28. It is the project's commitment to an order and to conditions, and to no day. What the owner has decided about the schedule is in section 9. **The detail beyond decision point 1** (section 6), the rules 6 and 8 (section 2) and the rows that sections 7 to 9 gained with them **were authorized by the owner on 2027-01-02**, the day on which the owner asked for them and the architect wrote them ([ADR 0021](docs/src/adr/0021-every-release-is-named-and-no-number-decides.md)). |
| **Changes** | By the owner's decision only. Each change is recorded in section 10, with its date and its reason. |
| **Strategy** | Why the work has this order is argued in the [development plan](docs/src/project/development-plan.md). This file says in which order, and on which conditions. |

## 1. Where things stand

**2026-12-31: phase 1, the record and the tool. 0.1.0, the ground, is released, and 0.2.0 is being built.** The owner authorized the tag of 0.1.0 on 2026-12-29, and the architect made it on the same day. The owner authorized the foundation on 2026-12-31, and phase 0 ended with it. **A release is its tag.** This file runs ahead of the newest tag.

- **The charter, the development plan and this roadmap are authorized** (the owner, 2026-12-31; [ADR 0020](docs/src/adr/0020-the-foundation-is-authorized.md)). The requirements, the model, the architecture, the threat model and most decision records are **proposed**, and each is decided with the RFC that builds on it. What the owner has decided is marked as established in each of them.
- **RFC 001 is implemented**, and was accepted on 2026-12-28: the owner told the architect to build the ground ([ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md)). **RFC 002 is accepted** (the owner, 2026-12-30), and its build is under way. RFC 003 and RFC 004 are **proposed**. RFC 001, 002 and 003 were each revised before the first publication, after three independent reviews, and RFC 004 after three readings by one reviewer; each lists what changed in its own history.
- The book is published by a workflow, at <https://prikk-vcs.github.io/regn/docs/>, from a release tag. Between two releases the site stands still, and this file and the changelog say where the work stands.
- The central idea was **measured twice** on the published Prikk 0.71.0. A statement written as a file is signed by its author's key and sealed by a maintainer's key, and a copy that holds no key reads both back. The second measurement, and Prikk's own reference, set the limit: a signature is kept beside its patch and names no repository, and every copy chooses the keys that it adopts. So a statement names its speaker's key and its record, and a record names its own keys. RFC 003 holds the results and what is still to be measured.
- **The ground exists**, built by the architect in six units ([the handoff](rfcs/handoffs/001-the-ground/README.md)): a workspace with the command `regn`, which prints its version and its help; the gates, each proven on planted faults; the guard for heavy runs; and CI on Linux, macOS and Windows. **It was read three times** by reviewers who did not build it, on 2026-12-29, and corrected after each reading. The owner had named no reviewer, so the architect chose the first two; the third read the last corrections before the tag, as the owner decided. Section 7 of the handoff lists what each reading found, and every answer.
- **The third reviewer read the answers to its own findings** and approved them on three small conditions, which are answered. The release is prepared: its changelog, its security review, and the site's workflow.
- **The site shows the book of the tag `0.1.0`**, and its environment no longer allows `main`: a run on a branch cannot publish.
- **The attack that the model is built against is measured** (2026-12-29, on Prikk 0.72.0): a patch whose signature was replaced, and one with a second signature. No statement got a speaker that its text does not name. Two further observations were conveyed to the Prikk team, who confirmed them; their details are held back at the request of the Prikk team until a Prikk release corrects what they show ([RFC 003](rfcs/proposed/003-reading-prikk.md), section 3.5).
- **The schedule names every release up to the decision on 1.0** (section 6), since 2027-01-02, when the owner asked for more detail ([ADR 0021](docs/src/adr/0021-every-release-is-named-and-no-number-decides.md)). The owner authorized that detail on the same day.
- **Next, and whose it is.** The owner accepted RFC 002 on 2026-12-30 and answered the four questions that it waited for (section 9). **Step 1 of the cycle of 0.2.0 is done:** [the handoff of RFC 002](rfcs/handoffs/002-statements-and-the-record-format/README.md) is written, in seven units. Writing it made the RFC exact in several places, which its history lists. **The owner told the architect on the same day to build the foundation of the codebase now, with a development team to come later** ([ADR 0019](docs/src/adr/0019-the-architect-builds-the-base-crates.md)). The architect reads that as units 01 and 02 of the handoff, the two crates that depend on nothing. **Both are built and read:** `regn-json` and `regn-model` are on `main`, and no command uses them yet. A reviewer who did not build them read them three times on 2026-12-30. The first two readings each found one place where the rules for keys said a yes or a no that regn cannot know, in the design before the code; the third approved both crates on conditions that were sentences of the design, and those are written. **The development team started on 2026-12-31.** It read units 03 to 07 before it built anything, and RFC 002 was made exact where that reading found it open; its history lists each place, and the one rule of the format that changed with it. **Unit 03, the reader of records, is built and approved. Unit 04, the writer and `regn write`, is built, and its conditions were met in a second round (2027-01-01); the point that followed from them is met. Unit 05, the check of the form and the help, is built and approved (2027-01-01). Both commands of 0.2.0 exist. Unit 06, the pages, is built and approved (2027-01-02). Unit 07, the release, is the team's last; the request for its tag waits for Prikk 0.73.0 (section 8, D-10).** **After them the architect wrote the RFC on agreement by several keys:** [RFC 004](rfcs/proposed/004-agreement-of-several-keys.md) is proposed, with a measurement of two holders who seal in turn (RFC 003, section 3.8). It builds nothing. It designs a rule that rests on a seal, and finds what such a rule cannot give: a seal has no place in a history, so a change of keys could count backwards also in a project's own repository. It was read three times by a reviewer who did not write it, and revised each time before it was published. **It recommends that the rule is not decided yet:** the Prikk project is asked one question first, and the owner decides after its answer, before the build of 0.4.0 in any case. **The measurement for it found a gap in RFC 003:** after a merge, two copies with the same newest block need not list one line. The rule is designed: regn reads the line that each merge was made into, and stops on the other (RFC 003, section 7.5). **The architect's, when the next release of Prikk can be measured:** the one part of that rule that is held back. **The architect's, when the release of 0.2.0 is prepared:** the steps of its guide that are Prikk's, run on Prikk 0.73.0 or later (section 8, D-10). **The owner's:** the decision on RFC 004, and with its rule a third promise about later formats; the one rule of the format that changed after the acceptance of RFC 002 (section 9); the two promises about later formats that the readings brought into RFC 002 (OQ-18); the acceptance of RFC 003, once that part is written, with that rule and a residual risk that it brings (RR-13).

## 2. The rules of the schedule

1. **The schedule is an order with conditions. It holds no calendar.** A release is made when its conditions hold, and nothing here names a day for it. The owner decided so on 2026-12-29 ([ADR 0018](docs/src/adr/0018-the-schedule-holds-no-calendar.md)). A date or a span of time stands in this file only where it records what happened, or where somebody outside the project sets it, and then it says which.
2. **Design leads the build.** The RFC of a release is accepted before the build of that release starts. A build whose design is not accepted does not start.
3. **One theme for each release.** A release is a theme delivered, with its tests and its documentation.
4. **Quality gates are never traded for speed.** No step is cut short to make a release come sooner.
5. **The owner authorizes** this roadmap, the acceptance of each RFC, each release tag, and the way on at each decision point.
6. **Every release up to the decision on 1.0 is named:** its theme, its design, what it needs, and when it is done (sections 5 and 6). The owner asked for it on 2027-01-02 ([ADR 0021](docs/src/adr/0021-every-release-is-named-and-no-number-decides.md)). What lies beyond the next decision point is the plan for the case that the owner says *go on* there. A decision point can change it, and section 10 records the change. The handoff of a release, with its units, is written only when its RFC is accepted.
7. **Every wait has a name.** Where a step cannot start, this file says what it waits for and whose that is (sections 1, 8 and 9).
8. **No step follows from a number.** After 0.9.0 comes 0.10.0. Version 1.0 is reached by the owner's explicit decision and in no other way. The same holds for every step from one format of the record to the next, from `regn-statement-v0` to `regn-statement-v1` first: the RFC that defines a format asks the owner for that step by name. The owner said on 2027-01-02 that the step from v0 to v1 is not determined mechanically, and needs the owner's clear confirmation and decision ([ADR 0021](docs/src/adr/0021-every-release-is-named-and-no-number-decides.md)). The words fit the version and the format, and the rule holds both: the owner authorized it so on the same day.

## 3. The release cycle

**A cycle is one release: the steps from an accepted design to a tag. It has no fixed length.**

| Step | What happens | Who | It ends when |
|---|---|---|---|
| 1. The design | The RFC of the release is accepted. Its handoff is written. | The owner accepts. The architect writes. | The RFC is accepted, and its handoff is on `main`. |
| 2. The build | The units of the handoff are built, each with its tests and its documentation, and each is reviewed as it arrives. | The development team builds. The architect reviews. | Every unit is approved. |
| 3. The release candidate | Every gate on CI, the changelog, the security review, the threat model brought up to date. A guide that holds commands of Prikk is run again, on the newest published Prikk. | The team and the architect. | CI is green on the commit of the release, and the security review is written. |
| 4. The tag | | **The owner authorizes it.** | The tag is on that commit. |
| Beside steps 2 and 3 | The RFC of the next release is written, and what it needs is measured. | The architect. | |

**The ground is the exception.** The owner decided on 2026-12-28 that the architect builds it ([ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md)). So a reviewer who did not build it reads it before its tag, in place of the architect's review of each unit.

**Versions.** `0.N.0` for a theme, `0.N.P` for a correction. N counts on past 9, and no count leads to 1.0 (rule 8). Until 1.0, only the newest release is corrected. Before 1.0 a minor version may change anything, and the changelog says what. A tag is the bare version, with no letter before it.

**What a cycle asks of the owner.** One acceptance and one authorization for each release, and the answers that section 9 names for it. **The record format rests between releases**, because repositories will hold it.

## 4. Phases and decision points

| Phase | Purpose | Releases | Ends at |
|---|---|---|---|
| **0. Foundation** | Agree what regn is. | none | The owner's authorization. |
| **1. The record and the tool** | Show that a project wants such a record, and that a record in Prikk history can be read without claiming more than its signed text says. | 0.1.0 to 0.5.0 | **Decision point 1:** is the record worth a host? |
| **2. A host** | Show that people want to decide how they appear. Reach people who do not use Prikk. | 0.6.0 to 0.9.0 (section 6.1). | **Decision point 2:** a public host, and a host run for others? |
| **3. The network** | Show that relations across projects help people. | 0.10.0 to 0.13.0 (section 6.2). | **Decision point 3:** many hosts, and bridges? |
| **4. Many hosts** | Make "potentially federated" real, as far as the owner decides. | 0.14.0 and 0.15.0, and what decision point 3 adds (section 6.3). | The candidate for 1.0 (section 6.4). |
| **1.0** | | | An explicit decision of the owner, against the goals of the charter. |

A phase starts when the decision point before it says go on. What the architect brings to each decision point, and when it is enough, is fixed in advance in the [development plan](docs/src/project/development-plan.md), section 5.

## 5. The releases of phase 1

**The order.** The releases are built one after another, in the order of the table. The build of a release starts when the release before it is tagged, its own RFC is accepted, and what the column *Needs* names is there.

**The ground came first, and out of this order.** The architect built it from 2026-12-28 on ([ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md)). The reading of section 1 is answered, and the owner authorized the tag of 0.1.0 on 2026-12-29.

**RFC 002 is accepted** (2026-12-30), **and the build of 0.2.0 is under way.** The owner authorized the foundation, and a development team builds (2026-12-31; section 8, D-1 and D-2; [ADR 0020](docs/src/adr/0020-the-foundation-is-authorized.md)). The handoff of RFC 002 is written. Its units 01 and 02, the two base crates, were built by the architect ahead of the team, by the owner's word of 2026-12-30 ([ADR 0019](docs/src/adr/0019-the-architect-builds-the-base-crates.md)). The team builds units 03 to 07. It began by reading them, and wrote what it found.

| Release | Theme | Design | Needs | It is done when |
|---|---|---|---|---|
| **0.1.0** | **The ground.** | RFC 001 | Nothing. The architect built it. | The workspace builds on Linux, macOS and Windows. Every gate runs on CI, and each was seen to fail on a planted fault. The book builds and its links are checked. From this release the site is published from the release tag. |
| **0.2.0** | **A statement on paper.** The model and the record format. | RFC 002, accepted | The owner's answers to OQ-1, OQ-2, OQ-14 and OQ-16: given on 2026-12-30. For the tag: Prikk 0.73.0 or later, published (D-10). | The tool writes a statement file and checks the structure of a record. A prepared set of right and wrong records exists, and every rule of the format has a test that can fail. |
| **0.3.0** | **Whose word, and the project's seal.** Reading Prikk. | RFC 003 | **Prikk 0.74.0, published.** The owner's answer to OQ-17. | The tool checks a record through Prikk and reports each statement with its speaker and its bases, each contribution with its standing, and every fault, for people and for programs. regn's own record exists and passes. |
| **0.4.0** | **People, keys and consent.** | An RFC on actors and keys, to be written. RFC 004, proposed, for the keys of a project record: its rule is part of this release only if the owner accepts it. | The owner's answers to OQ-3 and OQ-6. | Personal records, actors, bindings made from both sides, acceptance and withdrawal. The format was changed once on purpose, and the way forward for existing records worked. |
| **0.5.0** | **A page a project can publish.** | An RFC on pages, to be written. | The owner's answer to OQ-12. | Static pages from a checked record, in the languages that the owner names. An automated check finds any fact on a page that lacks its speaker or its bases. The test with readers is prepared. |
| **Decision point 1** | Is the record worth a host? | The architect's review. | 0.5.0 in use; records of at least three projects; readers for the test. | The owner has decided how to go on. |

The open questions `OQ-1` to `OQ-18` are in [Open questions](docs/src/project/open-questions.md).

## 6. After decision point 1

**Every release up to the decision on 1.0 is named here** (rule 6). **The owner authorized this section on 2027-01-02.** It is the plan for the case that each decision point says *go on*. The numbers are those of today's plan: a decision point may add a release, take one away or change the order, and section 10 records it. Within a phase the releases are built one after another, in the order of their table, as in phase 1. What a phase is to show, and what each decision point is given, is in the [development plan](docs/src/project/development-plan.md), sections 4 and 5.

### 6.1 Phase 2: a host

**Three rules of the order.** Each is for the long run, and each costs an earlier release some work.

- **What a host shows can be built again, from the first release that shows anything.** Rebuilding is not left to a late release: projections that were never built again cannot be trusted to be rebuildable.
- **No release keeps something about a person that it cannot give back and delete.** Export and deletion come with the release that first holds an account.
- **The project's own host runs from 0.7.0 on,** privately, on the first records. Decision point 2 then looks at a host that went through upgrades, and not at one that was started for the review.
- **Until decision point 2, no host is open to the public, and no release is offered for running one that is.** *Privately* means: the host answers only people whom the project let in, and holds nothing about anyone else beyond what the followed records say. The releases 0.6.0 to 0.8.0 lack what a public host needs: a way to stop showing something comes with 0.9.0, and the duties of an operator are read before decision point 2. Their pages say so, and the RFC of the host says how the program itself holds to it.

| Release | Theme | Design | Needs | It is done when |
|---|---|---|---|---|
| **0.6.0** | **Following.** A host that reads, and shows nothing yet. | An RFC on following and storage. | Decision point 1 says *go on*. `prikk remote` measured on a released Prikk (D-4). The owner's answer to OQ-9. | A host follows regn's own record and the first records, from a source through `prikk remote` and from a file, in a copy that holds no signing key. It checks a record again when its source changes, and notes what it saw and when; a note is never rewritten. In a prepared test it went through a change of keys, a removal, and a source that disappeared. It holds no account, and nothing about a person beyond what the records say. |
| **0.7.0** | **A host that shows.** Pages and a read API, served. | An RFC of the host. | A machine for the project's own host (D-11). | Pages and a read API show the followed records, every fact with its speaker and its bases, and the automated check of 0.5.0 runs on the served pages. The API has a published description and one shape for every error. One function decides every request, and denies by default. The projections were deleted and built again, and the pages were the same. The project's own host runs, privately. |
| **0.8.0** | **People at a host.** Sign-in, and each person's choices. | An RFC on accounts and choices. | A sign-in provider to test against (D-12). | A person signs in, links the account to an actor by their own act, accepts, hides and withdraws, and writes a name and a description. A person who has no key is acknowledged, and decides how they appear. Nothing is shown with a person who did not accept it, and a test holds that. A person gets everything that the host holds about them, and has it deleted. People with keys and people without did each of these in a prepared test, and said what each act did. |
| **0.9.0** | **Running a host.** | An RFC on operation. | The owner's answer to OQ-15, and the reader whom it names (D-13). | Installing, upgrading, backing up and restoring are documented, and were done by someone who did not write the pages. The project's host was upgraded from 0.8.0, and restored from its backup, with no loss of host state. An operator can stop showing a statement, a text or a record, and people can report. The security review of the host has no open finding that the owner has not accepted. The duties of an operator are written, and were read by someone qualified. |
| **Decision point 2** | A public host, and a host run for others? | The architect's review. | 0.9.0 in use. The owner's answers to OQ-4 and OQ-7. | The owner has decided how to go on. |

### 6.2 Phase 3: the network

**One rule of the order: the statements that this phase adds are designed together,** in one RFC, so that the record format changes once in the phase and not twice. Every format that is released after decision point 1 is read for good (requirement OPS-5), so each format costs for as long as regn lives.

| Release | Theme | Design | Needs | It is done when |
|---|---|---|---|---|
| **0.10.0** | **Finding each other.** Discovery without ranking. | An RFC on discovery. | Decision point 2 says *go on*. | People and projects are found by kind of work, by topic and by shared history, across the records that a host follows. No list orders people by an amount, and an automated check holds that. The release adds no kind of statement and changes no format. |
| **0.11.0** | **Needs and offers.** | An RFC on the statements of the network: needs, offers, disputes and endorsements, and the one format that holds them. | The owner's decision on that format (rule 8). | A project states a need and an actor an offer, as statements, and a host brings them together without ranking. The new format has its prepared set, and every rule of it has a test that can fail, for all its kinds. The way forward for the records that exist worked. |
| **0.12.0** | **Disputes and endorsements.** | The same RFC. | | A dispute and an endorsement are statements of their own. Each is shown as the word of whoever says it, and never as a finding of regn. The threat model names the harm that a dispute can do, and what answers it. |
| **0.13.0** | **What a forge holds.** | An RFC on forges. | From Planeter: the three things of D-7. None exists today. | A host follows a record that anyone may fetch from a forge, and shows work that the forge observed, such as reviews, as that forge's word. **This release waits for a neighbour, and holds nothing up:** where Planeter does not have what it needs when 0.12.0 is tagged, decision point 3 comes first, and the release is built when it can be, under the next free number. |
| **Decision point 3** | Many hosts, and bridges? | The architect's review. | A second operator with a real need (D-14). The owner's answer to OQ-8. | The owner has decided which exchange between hosts, which bridges, and their order. |

### 6.3 Phase 4: many hosts

| Release | Theme | Design | Needs | It is done when |
|---|---|---|---|---|
| **0.14.0** | **Moving between hosts.** | An RFC on moving. | Decision point 3 says *go on*. | A person takes what is theirs from one host to another and loses nothing. Two hosts that hold the same history of a record derive the same statements and the same signed bases from it, and a suite that both run holds that. A withdrawal is honoured by every host that reads it. None of this needs a protocol between hosts. |
| **0.15.0** | **Open formats out.** | An RFC on exports. | | What a host holds is exported in documented open formats, and in an established one wherever such a format says the same thing (requirement STD-1). |
| not numbered | **Exchange between hosts:** what only a host holds, which is the public part of a profile, its observations, and its decisions to hide. | An RFC, if the owner decides for it at decision point 3 (DEF-1, DEF-4). | That decision. | Set by that RFC. |
| not numbered | **Bridges** to other networks. | An RFC for each, if the owner decides for it (DEF-2). | That decision. | Set by that RFC. |

### 6.4 The candidate for 1.0, and 1.0

**One release adds no capability.** It is built when the owner says that the releases before it are enough to ask the question, and it takes the next free number.

| Release | Theme | Design | It is done when |
|---|---|---|---|
| **The candidate** | **Holding still.** What 1.0 promises, written and tested. | An RFC on what 1.0 promises: which formats are read and for how long, which outputs and which parts of the API are held stable, and which versions are corrected. | The compatibility rule of the record format is written, and a conformance suite holds every released format to it (G-6). The three ways to run regn are documented, and tested from the same records (G-5). The threat model and every security review are current. No decision record on which something built rests is still proposed. The architect's review sets what was shown against each of the goals G-1 to G-6 of the [charter](docs/src/project/charter.md). |
| **1.0** | | | **The owner decides it, explicitly** (rule 8). Where the owner does not, the next release is the next `0.N.0`, and the review says what is missing. |

### 6.5 The formats of the record, and what else carries a version

**The record format rests between releases** (section 3). The plan holds these changes and no others. Each needs the owner's decision by name (rule 8).

| Format | Released with | What it holds | The owner's decision |
|---|---|---|---|
| `regn-statement-v0` | 0.2.0 | The statements *project*, *contribution* and *withdrawal*. It is a trial (RFC 002, section 9). | Given: RFC 002 was accepted on 2026-12-30. |
| The second, `regn-statement-v1` | 0.4.0 | The statements of people: *actor*, *binding* and *acceptance*; and what the use of `v0` taught. **That will be little:** in this order `v0` is used by regn's own record, from 0.3.0, and by no other before the second format is designed. With it comes the way forward for the records that are written in `v0`. | **Open.** Asked by name, with the RFC on actors and keys, before the build of 0.4.0 starts. |
| The third | 0.11.0 | Statements for needs, offers, disputes and endorsements. | **Open.** Asked by name, with its RFC, after decision point 2. |

What regn prints for programs carries a version of its own, and changes by its own rule (within one version, changes only add): the report of `regn check --files-only` from 0.2.0, the report of the check from 0.3.0, and the read API from 0.7.0.

### 6.6 The requirements, by release

The capabilities are those of the [requirements](docs/src/project/requirements.md), section 2. H1 to H4 are the suppositions of the [development plan](docs/src/project/development-plan.md), section 3.1, and G-1 to G-6 the goals of the charter.

| Release | Capabilities | It serves |
|---|---|---|
| 0.2.0 | CAP-1 for three kinds of statement, CAP-2, CAP-3, and the form in CAP-4 | H1, H2 |
| 0.3.0 | CAP-4, CAP-5 | H2, G-3 |
| 0.4.0 | The rest of CAP-1, CAP-7 | G-2 |
| 0.5.0 | CAP-6 | H1, G-1, G-3 |
| 0.6.0 | CAP-8 | G-5 |
| 0.7.0 | CAP-13, CAP-16 | G-3, G-5 |
| 0.8.0 | CAP-9 to CAP-12, CAP-14 | H3, G-2 |
| 0.9.0 | CAP-15, and the requirements of operation (section 8 there) | G-5 |
| 0.10.0 | CAP-17 | H4, G-4 |
| 0.11.0 | CAP-18 | H4, G-4 |
| 0.12.0 | CAP-20 | H4 |
| 0.13.0 | CAP-19 | G-1 |
| 0.14.0 | CAP-21 | G-2 |
| 0.15.0 | CAP-22 | G-5 |
| The candidate | None that is new | G-6, and the review of all six |

What is deferred beyond this is listed in the [requirements](docs/src/project/requirements.md), section 10. None of it has a release.

## 7. The RFC plan

The order is the priority.

| Order | RFC | State on 2026-12-30 | Accepted before | Built in |
|---|---|---|---|---|
| 1 | [001: The ground](rfcs/done/001-the-ground.md) | **Implemented.** Accepted on 2026-12-28; the architect built it. | Done. | 0.1.0 |
| 2 | [002: Statements and the record format](rfcs/accepted/002-statements-and-the-record-format.md) | **Accepted** by the owner on 2026-12-30, with the answers to OQ-1, OQ-2, OQ-14 and OQ-16. Its [handoff](rfcs/handoffs/002-statements-and-the-record-format/README.md) is written. | Done. | 0.2.0 |
| 3 | [003: Reading Prikk](rfcs/proposed/003-reading-prikk.md) | Proposed, in its second version, revised after review. A point of design that a measurement opened on 2026-12-30, the reading of a branch with a merge, has its rule (its section 7.5). One part of the rule is not written yet: it rests on two things about Prikk that are held back. The Prikk project was told and has answered. The architect writes the part together with a measurement on the next release of Prikk, to which the rule is tied. Until then, the RFC is not ready for acceptance. | The build of 0.3.0 starts. | 0.3.0 |
| 4 | [004: Agreement of several keys](rfcs/proposed/004-agreement-of-several-keys.md) | **Proposed** on 2026-12-30. It recommends no decision on its rule yet: an answer of the Prikk project comes first (its section 14). | The build of 0.4.0 starts. | 0.4.0, if the owner accepts its rule. It proposes no release. |
| 5 | On actors and keys | Not written. | The build of 0.4.0 starts. | 0.4.0 |
| 6 | On pages | Not written. | The build of 0.5.0 starts. | 0.5.0 |
| 7 | On publishing: how someone outside the project gets the program | Not written. | Anything is published to a registry, or as a program to download. The architect recommends: before 0.4.0 is tagged, since the first records of other projects follow it. | Set by the owner's answer to OQ-10. |
| 8 | On following and storage | Not written. | The build of 0.6.0 starts. | 0.6.0 |
| 9 | Of the host | Not written. | The build of 0.7.0 starts. | 0.7.0 |
| 10 | On accounts and choices | Not written. | The build of 0.8.0 starts. | 0.8.0 |
| 11 | On operation | Not written. | The build of 0.9.0 starts. | 0.9.0 |
| 12 | On discovery | Not written. | The build of 0.10.0 starts. | 0.10.0 |
| 13 | On the statements of the network | Not written. | The build of 0.11.0 starts. | 0.11.0 and 0.12.0 |
| 14 | On forges | Not written. | The build of 0.13.0 starts. | 0.13.0 |
| 15 | On moving between hosts | Not written. | The build of 0.14.0 starts. | 0.14.0 |
| 16 | On exports | Not written. | The build of 0.15.0 starts. | 0.15.0 |
| 17 | On what 1.0 promises | Not written. | The build of the candidate starts. | The candidate for 1.0 |

The owner authorized the rows from 7 on with section 6, on 2027-01-02. Each of those RFCs is written beside the build of the release before its own, and none before the decision point that its phase waits for: what a phase taught goes into the design of the next.

An RFC gets its number when its file is first written. The lifecycle is in [`rfcs/done/000-rfc-lifecycle-policy.md`](rfcs/done/000-rfc-lifecycle-policy.md), and [`rfcs/README.md`](rfcs/README.md) is the index.

## 8. What the schedule depends on

| ID | Dependency | Whose | What waits for it |
|---|---|---|---|
| D-1 | The authorization of the foundation. **Given on 2026-12-31** ([ADR 0020](docs/src/adr/0020-the-foundation-is-authorized.md)). | The owner | Nothing any more. The build of 0.2.0 waited for it. |
| D-2 | A development team for regn. **A team builds since 2026-12-31.** | The owner | Nothing any more. Units 03 to 07 of 0.2.0 waited for it. The ground did not, and neither did the two base crates (ADR 0019). |
| D-3 | **Prikk 0.74.0, published.** On 2026-12-29 Prikk 0.72.0 is published. 0.73.0 comes next, and 0.74.0, with `prikk remote`, after it. Prikk gives no date. | Prikk | 0.3.0, unless the owner allows a lower Prikk for that one release. 0.1.0 and 0.2.0 do not need it. |
| D-4 | The design of `prikk remote` is not frozen. | Prikk | Nothing in phase 1: it starts no `remote` command. Phase 2 is designed against the release, not against the proposal. |
| D-5 | Projects that keep the first records. | The owner (OQ-11) | Decision point 1: it lacks its evidence without them. |
| D-6 | Readers for the test of the pages. | The owner and the architect | Decision point 1. |
| D-7 | From Planeter: a way to feed a copy that holds no key; a way to learn of changes; a way to show that an account is one's own. | Planeter | Parts of phase 3. Nothing earlier. |
| D-8 | From Prikk: every signer of a patch, and the public key of every sealing key, in its reports. | Prikk. **The owner conveyed the requests on 2026-12-29.** Prikk's architect answered on the same day: both are to come in Prikk 0.73.0, a release before `prikk remote`, and are not yet built. | No release waits. Until then regn says *not judged* in more cases. |
| D-9 | The measurements that RFC 003, section 4, marks *before acceptance*. **The first, on a replaced and an added signature, is made** (2026-12-29, on Prikk 0.72.0), and with it the measurement that blocked RFC 002. So are the one on a moved or deleted folder of statements, and the one on a rollback (2026-12-30). **None is left.** | The architect | The acceptance of RFC 003, and with it 0.3.0. |
| D-10 | **Prikk 0.73.0, published.** The guide of 0.2.0 holds commands of Prikk, and is run on the newest Prikk that is published when the release is prepared, and on none below 0.73.0 ([ADR 0008](docs/src/adr/0008-prikk-through-its-command.md), point 2). | Prikk | The tag of 0.2.0. Its build does not wait, and nothing after it waits longer by this: the acceptance of RFC 003 waits for the same release. |
| D-11 | A machine for the project's own host. | The owner | 0.7.0: it is done only when that host runs. |
| D-12 | A sign-in provider to test against. | The owner and the architect | 0.8.0. |
| D-13 | A reader who is qualified to read the duties of an operator (OQ-15). | The owner | 0.9.0, and with it decision point 2. |
| D-14 | A second operator with a real need. | Nobody can make one. | Decision point 3. Phase 3 can be built without one, and cannot end without one. |

The risks to the plan, and what is done about each, are in the [development plan](docs/src/project/development-plan.md), section 9.

## 9. What the owner is asked to decide, and before what

| Before | Decision |
|---|---|
| 0.1.0 is tagged | Authorize the tag. **Authorized on 2026-12-29.** |
| A crate is published | Answer the rest of OQ-10 (whether crates are published, and which). **The owner holds the name `regn` on the registry, as a placeholder** (2026-12-30), so no look-up is needed. The tag of 0.1.0 did not wait for it: 0.1.0 publishes no crate, and a gate holds that. A name there is taken once. |
| The build of 0.2.0 starts | Authorize, or change: the charter, the development plan, this roadmap and the cycle. **Authorized on 2026-12-31** ([ADR 0020](docs/src/adr/0020-the-foundation-is-authorized.md)). **Done on 2026-12-30:** RFC 002 is accepted, and OQ-1, OQ-2, OQ-14 and OQ-16 are answered. |
| 0.2.0 is tagged | Authorize the tag, when the release is prepared. **Decided on 2027-01-01:** the one rule of the format that was added after the acceptance of RFC 002 is accepted: a contribution that gives its speaker's own key as the key of its subject is refused (RFC 002, section 7.6). **Decided on 2026-12-31:** on which Prikk the guide of 0.2.0 is run ([ADR 0008](docs/src/adr/0008-prikk-through-its-command.md), point 2). |
| The build of 0.3.0 starts | Accept RFC 003. Answer OQ-17 for Planeter. (For Prikk it is answered: the owner conveyed the requests on 2026-12-29.) |
| 0.3.0 is tagged | Answer OQ-11 for regn's own record: which repository keeps it. Answer OQ-18: what an older regn may take as true of every later format. |
| The build of 0.4.0 starts | Accept the RFC on actors and keys. Answer OQ-3 (automated agents) and OQ-6 (where "these keys are one person" lives). Decide on RFC 004: its rule for the agreement of several keys with a third promise about later formats, or one key also in the next format. |
| The build of 0.4.0 starts, also | **Decide, by name, that a second format takes the place of `regn-statement-v0`** (rule 8, section 6.5). The RFC on actors and keys asks for it apart from its other points. |
| 0.4.0 is tagged | Answer OQ-11 for the other projects that keep the first records. |
| The build of 0.5.0 starts | Accept the RFC on pages. Answer OQ-12 (languages). |
| Each release | Authorize the tag. |
| At decision point 1 | Go on, change course, or stop. With *go on*: authorize or change the releases of phase 2 (section 6.1). |
| The RFC on following is accepted | OQ-9 (a source that disappears or becomes private). |
| Others are invited | OQ-5 (how the project is governed). |
| The build of each release from 0.6.0 on starts | Accept its RFC (section 7). |
| Decision point 2 | OQ-15 (who reviews the duties of an operator), given before 0.9.0 is done. At it: OQ-4, OQ-7; and with *go on*, the releases of phase 3 (section 6.2). |
| The build of 0.11.0 starts | Decide, by name, on the third format of the record (rule 8, section 6.5). |
| At decision point 3 | OQ-8. Which exchange between hosts, which bridges, and their order; with them the releases of phase 4 (section 6.3). |
| The candidate for 1.0 is built | Say that the releases so far are enough to ask the question (section 6.4). |
| 1.0 | **Decide it, explicitly, against the goals G-1 to G-6.** No number and no finished list decides it. |

**Decided by the owner.**

| On | Decision | Where it is recorded |
|---|---|---|
| 2026-12-28 | The architect builds the ground. | [ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md) |
| 2026-12-29 | The answers to the second reading of the ground are read by a third reviewer before the tag of 0.1.0. The architect starts that reading. | [ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md) |
| 2026-12-29 | From 0.1.0 the site is published from the release tag, as RFC 001 designs it, and with that tag the site's environment stops allowing `main`. | [RFC 001](rfcs/done/001-the-ground.md), section 7.9 |
| 2026-12-29 | The schedule holds no calendar. | [ADR 0018](docs/src/adr/0018-the-schedule-holds-no-calendar.md) |
| 2026-12-30 | **RFC 002 is accepted.** | [RFC 002](rfcs/accepted/002-statements-and-the-record-format.md) |
| 2026-12-30 | The architect builds the foundation of the codebase now; the development team is organized later. | [ADR 0019](docs/src/adr/0019-the-architect-builds-the-base-crates.md) |
| 2026-12-30 | The owner holds the name `regn` on the registry of crates, as a placeholder. | [Open questions](docs/src/project/open-questions.md), OQ-10 |
| 2026-12-31 | **The foundation is authorized,** and a development team builds regn. The owner confirmed how far that word is read: the charter, the development plan and the roadmap. | [ADR 0020](docs/src/adr/0020-the-foundation-is-authorized.md) |
| 2026-12-31 | The guide of 0.2.0 is run on the newest Prikk that is published when the release is prepared, and on none below 0.73.0: one exception to the lowest version, for a release that starts no Prikk. | [ADR 0008](docs/src/adr/0008-prikk-through-its-command.md), point 2 |
| 2027-01-02 | The schedule is to be more detailed, and to consider 0.10.0 and later. The step from v0 to v1 is not determined mechanically: it needs the owner's clear confirmation and decision. | [ADR 0021](docs/src/adr/0021-every-release-is-named-and-no-number-decides.md) |
| 2027-01-02 | **The detailed schedule is authorized:** the releases beyond decision point 1 (section 6), the rules 6 and 8, and what sections 7 to 9 gained with them. Rule 8 holds the version 1.0 and every format of the record to the owner's explicit decision. | [ADR 0021](docs/src/adr/0021-every-release-is-named-and-no-number-decides.md) |
| 2027-01-01 | A contribution that gives its speaker's own key as the key of its subject is refused. The rule was added to the format after the acceptance of RFC 002, and the owner accepted it. | [RFC 002](rfcs/accepted/002-statements-and-the-record-format.md), section 7.6 |
| 2026-12-30 | Signed statements live in Prikk history, for the first records (OQ-1). Any project may keep a record from the start (OQ-2). The project keeps the core list of kinds of work, with each format (OQ-14). One key is enough to change the keys of a record in the first format (OQ-16). The owner accepted two residual risks with these: RR-11 for the first format, and RR-12 until Prikk ends it. | [Open questions](docs/src/project/open-questions.md), section *Decided*; [ADR 0006](docs/src/adr/0006-records-live-in-prikk-history.md); [ADR 0016](docs/src/adr/0016-a-record-names-its-own-keys.md) |

## 10. Changes to this roadmap

| Date | Change | Reason |
|---|---|---|
| 2026-12-28 | First proposal. | The start of the project. Two reviews and a second measurement corrected the foundation before it was published; what they changed is in the history of the charter and of each RFC. |
| 2026-12-28 | The ground is built by the architect, and does not wait for T0. RFC 001 is accepted. T0 no longer depends on it. The use of the first cycle is proposed anew (section 5). | The owner's decision of the same day on who builds the ground ([ADR 0017](docs/src/adr/0017-the-architect-builds-the-ground.md)), and the owner's word to proceed with it. |
| 2026-12-28 | The ground is built: units 01 to 06 of its handoff. 0.1.0 is not tagged: it waits for the reading by a reviewer who did not build it, and for the owner. | The build of RFC 001. What the build corrected in the design is in the history of the RFC. |
| 2026-12-29 | The ground was read twice by reviewers who did not build it, and corrected after each reading. 0.1.0 waits for the owner: for the word on the reviewer, and for the tag. | The readings that ADR 0017 asks for before the tag. What they changed in the design is in the history of RFC 001, and every finding with its answer is in the handoff. |
| 2026-12-29 | **The calendar is taken out.** The start T0, every target day, the cycle of two weeks and the days by which the owner was asked to decide are gone. Each is replaced by what it stood for: the order of the releases, the condition on which a build starts, the steps of a cycle, and the event before which a decision is needed. For decision point 2, a span of days in use became what the use must have gone through. | The owner's decision of the same day: the roadmap and the schedule need no calendar ([ADR 0018](docs/src/adr/0018-the-schedule-holds-no-calendar.md)). |
| 2026-12-29 | The owner's decisions on the reviewer of the ground and on the site are recorded (section 9). A third reading comes before the tag of 0.1.0. | The owner's answer of the same day to the architect's questions. |
| 2026-12-29 | The third reading is done and answered: every answer to the second reading held, and one way past a gate that was older than those answers is closed. 0.1.0 waits for the reviewer's look at these answers, and then for the owner's tag. | The reading that the owner asked for before the tag. The handoff of RFC 001 lists every finding and its answer. |
| 2026-12-29 | The release 0.1.0 is prepared: the third reviewer approved the last answers on three conditions, which are answered; RFC 001 is implemented; the site is published from a release tag. The tag waits for the owner. | The reading that the owner asked for before the tag is done. A release is its tag, and every tag is the owner's. |
| 2026-12-29 | The owner authorized the tag of 0.1.0 and told the architect to make it. The open question on the names on the registry (OQ-10) no longer stands before that tag. | The owner's word of the same day. 0.1.0 publishes no crate, and the gate `repo` holds `publish = false`, so the names bind a later release. |
| 2026-12-29 | 0.1.0 is released: the tag stands, the site's workflow published the book from it, and the site shows the book of the tag. On the tag, every gate passed on Linux and the tests passed on Windows; the job for macOS was cancelled twice by the service, which had no machine for it, and passed at its third start; the tests on macOS had passed on the same commit in the run on `main` before the tag was made. The site's environment no longer allows `main`. | The owner's authorization of the same day, and the owner's decision on the site ([RFC 001](rfcs/done/001-the-ground.md), section 7.9). The last acceptance criterion of RFC 001 is shown with it. |
| 2026-12-29 | The attack that the model is built against is measured, on Prikk 0.72.0, and the owner conveyed two requests to Prikk: every signer of a patch, and the public key of every sealing key, in its reports. | [RFC 003](rfcs/proposed/003-reading-prikk.md), section 3.5: the rule for a speaker held, and the request for every signer weighs more than was assumed. |
| 2026-12-29 | The Prikk team answered: both requests are proposed for 0.73.0, and neither is decided. Three results of the measurement are held back at the request of the Prikk team until a Prikk release corrects what they show. | The Prikk team's answer of that day. It confirmed two observations and asked that their details stay out of public places. |
| 2026-12-29 | **The history of `main` was rewritten on this day,** by the owner's decision. The release 0.1.0 and its tag are older and were not touched. | The owner's decision of that day. A trunk is not rewritten; this is an exception, made on purpose and said here. |
| 2026-12-29 | **The lowest Prikk version is 0.74.0,** and no longer 0.73.0. 0.3.0 waits for it as it waited for 0.73.0, unless the owner allows a lower Prikk for that release. | The owner's decision. Prikk moved `prikk remote` to 0.74.0. 0.73.0 comes before it, and is to bring what regn's two requests asked for. |
| 2026-12-30 | **The rule for changing a record's keys is examined.** Several seals on one block are refused; agreement as statements in the history is recommended as a later change of the format; a second risk of the first format is named (RR-12). RFC 002 and the threat model hold it. | OQ-16, which RFC 002 waited for. A measurement on Prikk 0.72.0 showed that a seal can reach an old block later. |
| 2026-12-30 | **RFC 003: the rollback is measured, and the two open points of design are closed.** Only what the project sealed is the record's; a fault is listed for good and can be settled in the open. | The measurement V-2 and the open points that RFC 003's acceptance waited for. One is left: the fields of the report for programs. |
| 2026-12-30 | The fields of RFC 003's report for programs are written, and RFC 002's last open point of the architect is closed. The architect reviewed the four questions that RFC 002 waits for (OQ-1, OQ-2, OQ-14, OQ-16): the leanings stay, with a repository for the record alone now recommended for every project, and a rule that a word of the core list never changes its meaning. | The owner asked for the review. Both RFCs wait for the owner's decisions. |
| 2026-12-30 | **The architect's review of the same day is corrected in three places.** A record's history is kept apart from code, and whether by a repository or a branch of its own is left to measurement. The core list of kinds of work belongs to the format. The risk of a late seal (RR-12) is a cost of keeping records in Prikk history, and not of the one-key rule. | The owner asked for a second review of the recommended answers. It found that the first had reached too far once, not far enough once, and had placed one risk wrongly. |
| 2026-12-30 | **RFC 002 is accepted, and four open questions are decided** (OQ-1, OQ-2, OQ-14, OQ-16). The file moved to `rfcs/accepted/`. The build of 0.2.0 now waits for the authorization of the foundation and for a development team, and no longer for a design. | The owner's word of that day, after two reviews of the questions by the architect. |
| 2026-12-30 | **The handoff of RFC 002 is written,** in seven units, and step 1 of the cycle of 0.2.0 is done. RFC 002 was made exact where it could not be built as written; its history lists each place. | The cycle: a design is accepted, and its handoff is written before the build. The build waits for the authorization of the foundation and for a development team. |
| 2026-12-30 | **The architect builds the two base crates, units 01 and 02 of the handoff of RFC 002, ahead of the development team.** Units 03 to 07 wait as before. The name `regn` is held on the registry, so the look-up of OQ-10 falls away. | The owner's word of that day ([ADR 0019](docs/src/adr/0019-the-architect-builds-the-base-crates.md)). |
| 2026-12-30 | **RFC 004, on agreement by several keys, is proposed,** and stands in the RFC plan at order 4. It proposes no release: it recommends that its rule is decided when the Prikk project has answered one question, and before the build of 0.4.0 in any case. The answer to OQ-18 is entered in section 9, before the tag of 0.3.0. | The owner's decision of that day on OQ-16 asked for this RFC before decision point 1. The RFC found that a rule which rests on a seal gives less than was expected, and says so. |
| 2026-12-30 | **RFC 003 has an open point of design again:** the reading of a branch with a merge. Its acceptance, and with it the start of the build of 0.3.0, waits for the architect to close it. | A measurement made for RFC 004 (RFC 003, section 3.8, M-42 to M-47). |
| 2026-12-30 | **The open point of RFC 003 has its rule:** regn reads a branch with a merge along the line that each merge was made into, and stops on the other line. One part of the rule is held back until the Prikk project has been told, and RFC 003 is not ready for acceptance until it is written. The threat model gains RR-13. | A third measurement (RFC 003, section 3.8, M-48 to M-59). |
| 2026-12-30 | The Prikk project has answered the question on what a listing holds after a merge. The held-back part of RFC 003 waits for that project's word, and no longer for a letter of ours. | The answer. |
| 2026-12-30 | The held-back part of RFC 003 is written with a measurement on the next release of Prikk, and no longer waits for a word of the Prikk project. The acceptance of RFC 003 waits for that measurement. | A second answer of the Prikk project. |
| 2026-12-31 | **The foundation is authorized, and a development team builds regn.** The charter, the development plan and this roadmap are authorized, and phase 0 has ended. Nothing waits for D-1 or D-2 any more. Unit 03 of 0.2.0 is built and approved. Section 9 names two points that the build brought up. | The owner's word of that day ([ADR 0020](docs/src/adr/0020-the-foundation-is-authorized.md)). |
| 2026-12-31 | **The tag of 0.2.0 waits for Prikk 0.73.0** (section 8, D-10), and step 3 of the cycle runs a guide with commands of Prikk again for every release. The build of 0.2.0 is not held by it. | The owner's decision of that day on which Prikk the guide of 0.2.0 is run ([ADR 0008](docs/src/adr/0008-prikk-through-its-command.md), point 2). The architect's first recommendation, the newest published Prikk whatever it is, did not stand a second look. |
| 2027-01-01 | **The owner accepted the one rule of the format that was added after RFC 002's acceptance** (section 9). Before the tag of 0.2.0 the owner is asked for the tag alone. OQ-18, on what every later format keeps, stays open, and is needed before 0.3.0. Units 04 and 05 are built and approved. | The owner's word of that day; the reviews of the two units. |
| 2027-01-02 | **Every release up to the decision on 1.0 is named** (section 6, proposed): phase 2 as 0.6.0 to 0.9.0, phase 3 as 0.10.0 to 0.13.0, phase 4 from 0.14.0, and a candidate for 1.0 that adds no capability. Rule 6 is changed and rule 8 is new: no step follows from a number, for the version 1.0 and for each format of the record. Against the earlier outline, rebuilding moves into the first release that shows anything, and export and deletion into the first that holds an account. Section 7 names the RFCs, section 8 four more dependencies. | The owner asked for a more detailed schedule, and said that the step from v0 to v1 needs the owner's decision ([ADR 0021](docs/src/adr/0021-every-release-is-named-and-no-number-decides.md)). |
| 2027-01-02 | **The owner authorized the detailed schedule.** The architect then checked it once more, and made two things exact. Until decision point 2 no host is open to the public and no release is offered for one, and the project's own host answers only people whom the project let in (section 6.1). The second format will have little use of the first to learn from, and the table says so (section 6.5). | The owner's authorization, with the word to verify the schedule carefully. |
