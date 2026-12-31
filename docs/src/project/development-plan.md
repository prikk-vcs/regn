# Development plan

| | |
|---|---|
| **Document** | The strategy of the work: what is built in which order, what each step is meant to show, and where the owner decides how to go on. |
| **Status** | **Authorized** by the owner on 2026-12-31 ([ADR 0020](../adr/0020-the-foundation-is-authorized.md)). The architect proposed it on 2026-12-28, and revised it on the same day after two reviews and a second measurement. On 2026-12-29 the calendar was taken out of it, by the owner's decision ([ADR 0018](../adr/0018-the-schedule-holds-no-calendar.md)). The schedule, with the versions and the conditions of each release, is in `ROADMAP.md` at the root of the repository. |
| **Basis** | The [charter](charter.md), the [requirements](requirements.md) and the [architecture](../design/architecture.md). |
| **Not** | A calendar. The plan and the roadmap say what comes after what, and on which conditions. They name no day for anything that is still to come. |

## 1. In brief

**Build the thing that lasts first, and widen only after the narrower thing has shown its worth.**

1. **The record and the tool.** A project keeps a record of contributions in a Prikk repository, and the `regn` command checks it and makes pages from it. No server, no accounts.
2. **A host.** One service that follows many records, takes in people who do not use Prikk, and lets each person decide how they appear.
3. **The network.** Discovery across records, needs and offers, and work that a forge observed.
4. **Many hosts.** Moving between hosts, hosts that exchange what only they hold, bridges to other networks.

Between the phases stand **decision points**. At each, the architect brings evidence, and the owner decides: go on, change course, or stop.

## 2. What the plan assumes

| Assumption | If it does not hold |
|---|---|
| The owner authorizes the charter, this plan and the roadmap, or changes them. **Authorized on 2026-12-31.** | Nothing is built before that, with one exception that the owner made on 2026-12-28: the ground ([ADR 0017](../adr/0017-the-architect-builds-the-ground.md)). |
| A development team is there when the build of 0.2.0 is to start. The owner organizes it. **A team builds since 2026-12-31.** | That build waits for the team. The ground did not wait: the architect built it. |
| Prikk 0.74.0, which is to bring `prikk remote`, is published before regn first needs it. | Work that does not need `remote` goes on. A release that names 0.74.0 as its lowest Prikk waits for it, or the owner allows a lower version for that release. |
| Prikk's design of `remote` may still change. It is not frozen. | Everything built on it is confirmed against the release. Nothing that needs `remote` is built before the release. |
| The work goes in cycles of one release each, without a fixed length, and the design of a release is accepted before its build starts. | A build whose design is not accepted does not start. |

## 3. The strategy

### 3.1 What must be shown first

regn's worth rests on four suppositions. None is proven. The plan is ordered so that the cheapest work tests the most basic one first.

| ID | Supposition | Tested in |
|---|---|---|
| H1 | A project finds it worthwhile to keep an honest, checkable record of who contributed what, including work that leaves no patch. | Phase 1 |
| H2 | A record kept in Prikk history can be read through Prikk's reports so that regn says whose word a statement is, and whether the project sealed it, without claiming more than the signed text itself says. | Phase 1 |
| H3 | People want to decide how they appear, and the rules of consent are not too heavy to live with. | Phase 2 |
| H4 | Relations across projects help people find work and one another. | Phase 3 |

If H1 or H2 fails, a host would not save the project, and no host needs to be built to find out.

**H2 has already been tested once, and it failed in its first form.** The first design took the speaker from Prikk's report of who signed, and the project's seal from the keys that a copy adopts. A review and a second measurement showed that both can be arranged by whoever passes a copy on. The model was corrected before anything was built: a statement names its speaker's key and its record, and a record names its own keys ([ADR 0016](../adr/0016-a-record-names-its-own-keys.md)). What is still unmeasured is listed in RFC 003.

### 3.2 Why the record comes before the host

The preliminary studies proposed a central service first, in modules, with portability to follow. The architect proposes the reverse, for four reasons.

- **The record is what lasts.** Hosts will come and go; a format that many repositories hold must be right. It deserves the first and calmest attention.
- **Portability cannot be added afterwards.** A service that is the origin of the data shapes every identifier around itself. Networks that started so have found moving a person between servers hard ever since.
- **It tests the most with the least.** The first phase needs no accounts, no sign-in, no moderation and no personal data at rest. Those are the costly parts, and H1 and H2 can be tested without them.
- **It fits the neighbours.** Prikk's interface is its command, and its users work at a command line.

What this order costs: the first phase reaches only people who use Prikk, and what makes regn a *network* is not visible until the second and third phases. Decision point 1 exists so that this cost is looked at with evidence in hand.

### 3.3 Alternatives that were set aside

| Alternative | Why not |
|---|---|
| A host first, records later. | Section 3.2. |
| The record, the host and discovery together. | Three unproven things at once, and no early point at which to stop cheaply. |
| A protocol between hosts first. | It designs the meeting of hosts that do not exist, on standards that are still moving. |
| Records without any tool for pages. | A record that nobody can look at would not test H1. |

## 4. The phases

### Phase 0: foundation

**Purpose.** Agree what regn is before anything is built.

**Contains.** The charter, the requirements, the model, the architecture, the threat model, the decision records, this plan, the roadmap and the first RFCs.

**Ends when** the owner has authorized them, or changed them. **It ended on 2026-12-31:** the owner authorized the foundation. [ADR 0020](../adr/0020-the-foundation-is-authorized.md) says how far that word is read.

### Phase 1: the record and the tool

**Purpose.** Test H1 and H2.

**Builds.** The workspace with its gates. The statement model and the record format. The reading of Prikk. Personal records, bindings and acceptance. The checks. Static pages, in the languages that the owner names ([OQ-12](open-questions.md)).

**Does not build.** Any server, account, database or network code.

**Shows its worth on** the project itself first: regn keeps its own record with regn. Then on the other projects that the owner names ([OQ-11](open-questions.md)).

**A fact to plan with.** On 2026-12-28 Prikk, Planeter and regn publish their source as Git repositories. A record needs a Prikk repository, so each of these projects would keep its record in a small Prikk repository of its own. Facts that regn derives from history (who signed which patch) need source that is kept in Prikk, and will have little to show at first. The statements carry the first phase.

**Ends at decision point 1.**

### Phase 2: a host

**Purpose.** Test H3, and make regn usable by people who do not use Prikk.

**Builds.** Following of records, through `prikk remote` and from files. Storage of host state and observations. Pages and a read API. Sign-in, accounts, the choices of each person. Export, deletion, moderation. What an operator needs to install, upgrade, back up and rebuild.

**A limit to plan with.** As designed, `prikk remote` is ssh between two sides that arranged it. A host of phase 2 therefore follows records whose owners gave it a way in, or pushed to it, or handed it a file. Whether such a record is *public* is the owner's choice at the host, apart from how the copy travels. Following a record that anyone may fetch from a forge needs something from Planeter that is not there today (UD-9), and is work of phase 3.

**Does not build.** Discovery beyond one record; anything between hosts.

**Ends at decision point 2.**

### Phase 3: the network

**Purpose.** Test H4.

**Builds.** Discovery across the records that a host follows. Needs and offers. Disputes and endorsements. Records that a forge holds, and work that a forge observed: both need things from Planeter that are not there today ([Upstream](upstream.md)).

**Ends at decision point 3.**

### Phase 4: many hosts

**Purpose.** Make "potentially federated" real, as far as the owner decides.

**Builds.** What decision point 3 settles: moving between hosts, exchange between hosts, bridges.

## 5. The decision points

At a decision point the architect gives the owner a written review: what was built, what the evidence says about each supposition, what it cost, what is at risk, and the options. The owner decides.

### Decision point 1: is the record worth a host?

| The architect brings | It is enough when |
|---|---|
| Records in use | regn's own project and at least two others keep a record that passes its check. |
| Breadth | The records hold acknowledged contributions of at least four kinds of work that leave no patch. |
| Honesty | A prepared test with readers who have never seen regn: for each of a fixed list of pages, they say who states the thing and what was checked. No statement is misread. |
| The reading of Prikk | Every item of RFC 003, section 4, is answered by measurement on Prikk 0.74.0 or higher, except the one on `prikk remote`, which belongs to phase 2. An item that Prikk's own commands cannot make a case for is named, with what regn says in that case. What regn needs from Prikk and does not get is written as a request. |
| The format | The record format has been changed once on purpose, and the way forward for existing records worked. The rule for changing the keys of a record is decided for the first format (the owner, 2026-12-30: one key is enough). Agreement by several keys is designed in an RFC of its own (RFC 004, proposed on 2026-12-30), and the owner has decided on it. |
| What it cost | The effort of each release, against its estimate. |

**The owner's options:** go on to phase 2; go on, with changes to the model or the format; stay in phase 1 for more use; stop.

### Decision point 2: a public host, and a host run for others?

| The architect brings | It is enough when |
|---|---|
| A host in use | One host has followed the first records in real use, through at least one upgrade of the host and one restore of its backup, without loss of host state. |
| Consent in use | People with keys and people without have accepted, hidden and withdrawn, and say that they understood what each act did. |
| Recovery | The projections were deleted and rebuilt from records, host state and observations. A backup was restored. Everything about one person was exported and deleted. |
| Security | The threat model is current, and the security review of the host has no open finding that the owner has not accepted. |
| Duties | A written account of what an operator answers for, read by someone qualified ([OQ-15](open-questions.md)). |

**The owner's options:** open a host to the public; run one for others, and who does ([OQ-4](open-questions.md)); go on to phase 3 with private hosts only; stop.

### Decision point 3: many hosts, and bridges?

| The architect brings | It is enough when |
|---|---|
| A real need | A second operator exists and says what they need between hosts. |
| The standards, read again | The state of ActivityPub and ForgeFed, of the AT Protocol, of credential formats, and of what Planeter decided for itself. |
| A design of whose word is whose | For each thing a host would send to another: who says it, and how the receiver checks. |

**The owner's options:** which exchange between hosts, if any; which bridges, if any; the order.

### 1.0

An explicit decision of the owner, against the goals G-1 to G-6 of the [charter](charter.md).

## 6. How the work flows

1. **An RFC** carries every change of substance. The architect writes it; the owner accepts it. It says what is true today, what is decided, what is not in it, and which checks must be able to fail.
2. **A handoff** turns an accepted RFC into units of work. It lives beside the RFCs, under `rfcs/handoffs/`.
3. **The development team** builds one unit at a time, with its tests, and writes a review request that says exactly what was run. *The ground is the exception: the architect builds it, in the same form, and a reviewer who did not build it reads it ([ADR 0017](../adr/0017-the-architect-builds-the-ground.md)).*
4. **The architect reviews** against the RFC and the requirements, with one of six outcomes: approved; conditionally approved; corrections required; design revision required; requirements clarification required; the owner's decision required.
5. **A release** is a theme delivered. The owner authorizes every tag.

Where a design cannot be built as written, the design is changed first, by the architect.

## 7. Evidence

- **Measured, not assumed.** A claim about Prikk, about cost or about behaviour is measured, and the measurement is written down with its date and version. RFC 003 begins so.
- **A check that cannot fail checks nothing.** Each rule that the threat model or an RFC states has a test with a planted wrong input.
- **Tests check the design.** A test names the requirement that it holds. A requirement that no test names is listed.
- **Three levels, cheapest first:** the rules of the model alone; reports from prepared repositories; pages. Most tests are of the first kind.
- **A set of prepared records** grows with the format. Every version of the format keeps its set, so that an old record is always tested against a new program.
- **Readers are tested, too.** The words of each basis are tried on people before decision point 1.

## 8. Documentation

Documentation is part of each unit of work, not a later task.

| For | Pages | From |
|---|---|---|
| Someone new | What regn is; a first record in ten minutes; what each basis means. | Phase 1 |
| Someone who uses it | Keeping a project's record; keeping a personal record; accepting and withdrawing; publishing pages. | Phase 1 |
| An operator | Installing, upgrading, backing up, rebuilding; what a host holds; duties. | Phase 2 |
| A maintainer or contributor of regn | This part of the book; the design; the decision records; the RFCs. | Now |

## 9. Risks to the plan

| ID | Risk | What is done about it |
|---|---|---|
| RISK-1 | Prikk 0.74.0 is not published when regn needs it, or `remote` changes. | Phase 1 does not need `remote`. The floor is named, and the owner can lower it for one release. |
| RISK-2 | Prikk's reports turn out not to be enough to decide whether the key that a statement names signed it. | It has happened once, and the model was corrected. regn says *not judged* where a report does not decide, and a request to Prikk for what is missing is prepared for the owner to convey. RFC 003 measures first. The fallback is in the [architecture](../design/architecture.md), section 3.5. |
| RISK-3 | Prikk changes faster than regn can follow. | A tested range, a fixed procedure for each Prikk release, and everything that knows Prikk in one crate. |
| RISK-4 | People without Prikk find their part unfair or unclear. | It is looked at on purpose at decision point 2, with those people. |
| RISK-5 | Few projects keep a record, so the network has nothing to show. | The first phase is useful to one project alone. The ecosystem's own projects are the first users. |
| RISK-6 | The scope grows: federation, scores, a social network. | The non-goals of the charter; the decision points; every feature needs a requirement. |
| RISK-7 | Running a host for others brings duties that the project cannot carry. | Nothing public before decision point 2, and a qualified review first. |
| RISK-8 | The words are misread in spite of care. | The test with readers, and one glossary that binds every surface. |
| RISK-9 | The team's capacity is not known. | The schedule is an order with conditions, and promises no day. Quality gates are never traded for speed. The effort of each release is estimated, and compared with what it took (decision point 1). |
