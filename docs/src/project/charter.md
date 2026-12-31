# Project charter

| | |
|---|---|
| **Document** | The charter of regn: why it exists, what it is and is not, who decides. |
| **Status** | **Authorized** by the owner on 2026-12-31 ([ADR 0020](../adr/0020-the-foundation-is-authorized.md)). The architect proposed it on 2026-12-28. A sentence in quotation marks that is marked *(owner)* is in the owner's own words. Section 9 retells what the owner and the shared rules gave, and says where a line adds to it. A line that is marked as the architect's reading or proposal, as an open question, or as put to the owner on its own is as it was: the authorization closes no open question. |
| **Basis** | The owner's assignment of 2026-12-28. The preliminary studies of December 2026: a project proposal, a concept study, an architecture study, a design review and a hosting study. Prikk at its 0.71.0 release, with its accepted and proposed RFCs. Planeter 0.15.0. |
| **Not** | A design. The model is in [Concepts](../design/concepts.md), the system in [Architecture](../design/architecture.md), and each decision in the [decision records](../adr/index.md). |

## 1. Background

**A prikk is a dot. Many prikker fall as regn (rain).**

Prikk is a version control system that records which key signed what, and can prove it. It knows no people, and that is deliberate. Its documentation says that a repository is anonymous, that a key id is a name and not an identity, that one person on two machines is two authors whom nothing joins, and that it proves who signed, never when.

Planeter is the forge that hosts Prikk repositories and the collaboration around them. It has accounts, proposals and reviews. It holds no signing key, and it leaves portable identity and federation to a later time.

Between the two is a gap that neither should fill: **people, and what they did.**

- A project cannot say, in a form that lasts and travels, who contributed what. This is most true of work that leaves no patch: review, design, translation, support, care for a community.
- A person cannot carry what they did from one project or one host to another, and cannot decide how they appear.
- Nobody can see, across projects, the people and the work that they might join.

The ecosystem around Prikk follows one pattern: each companion carries a weight that Prikk refuses, so that Prikk stays small. *stikk* explains Prikk to people. *brygge* carries the weight of other systems' histories. *Planeter* carries the weight of hosting. **regn carries the weight of people and contributions.**

## 2. Purpose

*(owner)* "The project aims to create a human-centred, privacy-conscious, portable and potentially federated contribution network. Its purpose is to connect people, projects, communities, and diverse forms of contribution, helping people discover meaningful relationships and opportunities for collaboration."

*(owner)* "regn is conceived as a separate companion project that cooperates with Prikk VCS and Planeter Forge, while maintaining clear architectural and organizational boundaries."

In one sentence, as the architect reads it: **regn lets a project say who contributed what, lets each person hold and show their part of it under a name they choose, and lets every reader see who says so and how far it was checked.**

## 3. Principles

Every later decision is measured against these eight. Each is argued in a [decision record](../adr/index.md).

1. **People, not scores.** regn connects people. It does not measure them. There is no number for a person, no ranking of people and no streak.
2. **Say who says it.** Everything regn shows is a statement with a speaker and a basis. regn never makes a statement stronger than its basis, and each basis says what it does not mean.
3. **Only you say who you are.** regn attaches a name to a key or to a statement only by the act of the person concerned. Pseudonyms and several personas are ordinary. Nothing is linked by guessing.
4. **Your record is yours.** What is signed lives in repositories that their owners hold. A host is an index, and it can be replaced. What a host holds about you can be exported and deleted.
5. **Publishing is a one-way door, so it is narrow and well lit.** Signed history that others have copied cannot be recalled. So personal data stays out of it, and regn says what will be permanent before anything is published.
6. **A secret never travels, and regn signs nothing.** regn holds no private key. People sign with Prikk, on their own machines.
7. **Carry the weight; do not absorb the neighbours.** regn uses Prikk and Planeter through their public interfaces only. It asks for no change to their formats, and it works without Planeter.
8. **Small, plain, and late to decide what can wait.** One program, few dependencies, pages that work without scripts, words that cannot be misread. Federation and bridges to other networks are settled at a decision point of the plan, not assumed.

## 4. What regn is

regn is three things. Each rests on the one before it:

1. **A model and a format:** what a statement about a contribution is, who its speaker is, which keys speak for a project, what was checked, and how it is written into a record that Prikk signs.
2. **A tool:** the `regn` command. It writes statements for a person to sign, checks a record, and makes pages from it. It needs no server.
3. **A host:** a service that follows many records, shows people and projects, and lets people decide how they appear. Anyone can run one.

A network is what several records and several hosts form together. It is not a fourth program.

## 5. What regn is not

These are non-goals. Each has an identifier, and the [requirements](requirements.md) refer to them.

| ID | regn is not | Why |
|---|---|---|
| NG-1 | a score, a reputation system or a ranking of people | Counting visible work invites gaming and hurts people. Projects that tried it met spam and harm. Principle 1. |
| NG-2 | an identity provider, or proof of legal identity or personhood | regn can show that an actor and a key named each other. It cannot show who a person is. |
| NG-3 | a forge | Hosting, proposals, review, issues and CI are Planeter's. |
| NG-4 | a part of Prikk | regn adds nothing to Prikk's objects and never signs or seals. |
| NG-5 | a general social network | No feeds, posts, likes, direct messages, or following of people. |
| NG-6 | a payment, reward or token system | Money changes what people record. |
| NG-7 | a tool to watch people | regn shows what people chose to show. It measures no activity and tracks no reader. |
| NG-8 | a judge of truth | regn shows who says what. It records a dispute; it does not decide one. |
| NG-9 | a keeper of keys | No private key of any person is ever held by regn or by a host. |
| NG-10 | federation first | No federation protocol is built before the decision point that settles which one, and whether. |
| NG-11 | a global ledger or registry | No blockchain, no global consensus, no single list of all people. |
| NG-12 | a guesser of identity | Names and addresses found in other systems' histories are text. regn never uses them to say who someone is. |

## 6. Boundaries

| Concern | Belongs to | regn's part |
|---|---|---|
| Signed history, keys, signature checks, exchange of repositories, remotes | **Prikk** | Drives the `prikk` command and reads its reports. No Prikk library, no Prikk format, no key. |
| Hosting repositories; accounts on a forge; proposals, reviews, deliveries | **Planeter** | Reads Planeter's read API and fetches over its HTTPS transport. Shows what the forge says as the forge's word. Optional. |
| Signing in | **An OpenID Connect provider** | A client only. Signing in is never shown as signing a statement. |
| Explaining history to people | **stikk** | None. |
| Carrying history from other systems | **brygge** | None. |
| The meaning of a contribution statement; the record format; which keys speak for a record; actors and bindings; consent and visibility; views of people and projects; discovery | **regn** | All of it. |

Three rules keep the boundaries:

- **Dependencies point one way.** regn depends on Prikk, and may read Planeter. Neither depends on regn.
- **Requests go through the owner.** Where regn needs something from a neighbour, the architect writes the request and the owner conveys it. regn never works around a neighbour's interface.
- **No shared storage.** regn reads no database and no internal file of another project.

## 7. Who it is for

| Who | What they need from regn |
|---|---|
| A **contributor** | To hold what they did, across projects, under a name they choose; to decide what is shown; to take it elsewhere. |
| A **project** and its maintainers | To acknowledge every sort of contribution in a form that lasts; to do it with the tools and the review they already use. |
| A **community** of projects | To see how its people and projects relate, and where help is wanted. |
| A **reader** | To know, for anything shown, who says it and what was checked. |
| A **host operator** | To run a host with little effort and little liability: no keys to guard, little personal data, a state that can be rebuilt. |
| The **neighbouring projects** | To stay small: nothing regn needs is pushed into them. |
| The **regn project** itself | To be maintainable by a small team for many years. |

## 8. What "done" means

regn 1.0 is an explicit decision of the owner. The architect proposes that it is reached when all of these hold:

| ID | Goal | It holds when |
|---|---|---|
| G-1 | A project can keep and publish an honest record of who contributed what, for every sort of contribution. | Several independent projects keep a record, and no reader in a prepared test misreads who says what. |
| G-2 | A person can hold, show, move and withdraw their part of it, under names they choose. | A person moves between two hosts and loses nothing that is theirs, and a withdrawal is honoured by every host that reads it. |
| G-3 | For every fact shown, a reader can see who says it and how it was checked. | No page and no report shows a fact without its speaker and its basis; an automated check holds this. |
| G-4 | People and projects can find each other without being ranked. | Discovery works across the records a host follows, and no list orders people by amount. |
| G-5 | regn runs with no host, with one's own host, and with a host run for others, from the same records and the same program. | The three ways are documented and tested, and a host's projections can be rebuilt from records. |
| G-6 | The project can last. | The record format has a written compatibility rule and a conformance suite; the threat model is current; every decision is recorded. |

## 9. Constraints

These are given, by the owner or by the rules that the owner's projects share, and they are established. Each line retells what was given. What the architect adds to a line stands in italics, in brackets, and is a proposal like the rest of this charter. [ADR 0015](../adr/0015-the-shared-rules.md) holds the rules in full.

- **Rust**, 2024 edition, for the implementation.
- **Apache-2.0** for the license. The author of record is nabbisen.
- **English** for all documentation and all comments in code.
- **A graphical interface supports several languages.** *(That its words come from a catalogue is the architect's proposal. Which languages come first is an [open question](open-questions.md), OQ-12.)*
- **Design before implementation:** requirements, external design, internal design, program design, implementation, tests, in that order. Tests check the design.
- **RFC-compliant:** RFCs are kept under the lifecycle policy in `rfcs/done/000-rfc-lifecycle-policy.md`. *(That every change of substance is an RFC is the architect's reading.)*
- **Schedule first:** a roadmap, milestones and a release cycle are made and managed "first of all". The architect makes them, and the owner reviews and authorizes them. *(That they exist before any code is the architect's reading.)*
- **Documentation** "is extremely important for this project" *(owner)*. The full documentation is an mdBook under `docs/src/`, and `README.md` stays short.
- **Prikk 0.74.0 or higher** is the Prikk that regn develops against: the release that is to bring `prikk remote`. The owner, on 2026-12-28: "our development assumption is prikk 0.73, where extension about `prikk remote` will be released, or higher". On 2026-12-29 Prikk moved `prikk remote` to 0.74.0, and the owner moved regn's lowest version with it. That release is designed and not yet published.
- **The repository is public.** It never holds the name of a machine or of an account on one, a private path, a network or hardware address, a secret, or a file that is not the project's. *(This rule is not in the shared rule files. The owner wrote it for the development team of another of their projects, and the architect proposes that regn holds it from its first commit. The one name that the repository holds on purpose is the author of record.)*

## 10. Who decides

| Who | Decides |
|---|---|
| The **owner** | Direction, priorities, scope, milestones, the timing of major versions, the acceptance of significant risk, every release, and every question this book marks as the owner's. |
| The **architect** | An AI agent that works under the owner's direction. Proposes the roadmap and the release cycle; writes requirements, designs and RFCs; hands work over; reviews it. Does not finalize the roadmap alone, and decides nothing that this table gives to the owner. |
| The **development team** | Implements, tests, verifies and reports what a handoff describes. Does not decide architecture. |
| The **neighbouring projects** | Everything of their own. regn asks; it does not assume. |

A decision that belongs to the owner is named as such where it arises, and left there.

## 11. How the project lasts

- **A small surface.** regn has no cryptography of its own, no key to guard and no protocol stack to maintain.
- **Hosts are replaceable.** The project needs to run no service for regn to be useful. If a host disappears, the records remain with their owners.
- **Decisions are written.** A [decision record](../adr/index.md) says what was decided, by whom, why, and what would change it.
- **Formats have a rule.** From the first decision point on, a change to the record format ships with a tested way forward.
- **One owner today.** How the project is governed when more people take part is an [open question](open-questions.md) for the owner.

## 12. History

| Date | What happened |
|---|---|
| 2026-12-17, 2026-12-18 | The preliminary studies were written, under the working title "Prikk Contribution Graph", against Prikk 0.68.0 and Planeter 0.13.0. |
| 2026-12-28 | The owner started regn as a project of its own and asked the architect for its foundation. |
| 2026-12-28 | The owner set Prikk 0.73.0 or higher as the Prikk to develop against. |
| 2026-12-29 | The owner changed the Prikk to develop against to 0.74.0 or higher, after Prikk moved `prikk remote` to that release. |
| 2026-12-28 | The architect checked the studies against Prikk 0.71.0 and Planeter 0.15.0, measured the central mapping on the published Prikk 0.71.0, and drafted this foundation. |
| 2026-12-28 | Two independent reviews read the draft before anything was published. One showed that the first design took more from Prikk's signatures than they say: whoever passes a copy on could have changed whose word a statement is. The architect measured again and corrected the model: a statement names its speaker's key and its record, and a record names its own keys ([ADR 0003](../adr/0003-a-speaker-and-bases-for-every-statement.md), [ADR 0016](../adr/0016-a-record-names-its-own-keys.md)). The foundation was then proposed. |
| 2026-12-31 | The owner authorized the foundation: this charter, the development plan and the roadmap ([ADR 0020](../adr/0020-the-foundation-is-authorized.md)). A development team builds regn since that day. |

## 13. Where to read next

- [Concepts](../design/concepts.md): the model, in plain words.
- [Requirements](requirements.md): what regn must do, each with an identifier.
- [Architecture](../design/architecture.md): how it is built, and what else was considered.
- [Development plan](development-plan.md): the order of the work and its decision points.
- [Upstream](upstream.md): what regn relies on from Prikk and Planeter, and how each fact is known.
- [Open questions](open-questions.md): what is not decided, and whose decision it is.
