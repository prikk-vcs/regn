# Requirements

| | |
|---|---|
| **Document** | What regn must do and must not do, each with an identifier. |
| **Version** | 0.1 |
| **Status** | **Proposed** by the architect on 2026-12-28. A requirement marked *E* is established already: the owner or a shared rule of the owner's projects decided it, and the requirement retells it without adding to it. One marked *P* is the architect's proposal and awaits the owner. Where one requirement holds both, each part says which. The page was revised again after a third review. The page was revised on the same day, after two reviews and a second measurement. |
| **Basis** | The [charter](charter.md); [Concepts](../design/concepts.md); [Privacy and consent](../design/privacy.md); the [threat model](../design/threat-model.md). The preliminary studies' requirement lists were read and reworked; their identifiers are not kept. |
| **Not** | A design. A requirement says what must hold, not how. |
| **Identifiers** | `PU-` purpose, `NG-` non-goal (in the charter), `CAP-` capability, `EV-` evidence and honesty, `PRV-` privacy and consent, `SEC-` security and trust, `INT-` integration, `STD-` standards, `OPS-` operation, `UX-` words and use, `DEF-` deferred, `UD-` upstream dependency, `OQ-` open question of the owner. An identifier is never reused. |

**Phases.** *1*: the record and the tool. *2*: a host. *3*: the network. *4*: many hosts. The [development plan](development-plan.md) defines them.

## 1. Purposes

These are the needs of the people regn is for. Everything below traces to one of them.

**Each purpose is the architect's wording of the owner's direction of 2026-12-28.** The direction is established. The wording is proposed. The owner authorized the charter on 2026-12-31 with no word on this page ([ADR 0020](../adr/0020-the-foundation-is-authorized.md)), so the wording stays proposed until the owner confirms or changes it. The last column quotes the words of the owner that a purpose rests on, and says where a purpose goes beyond them.

| ID | Purpose | For whom | The owner's words that it rests on |
|---|---|---|---|
| PU-1 | A project can acknowledge every kind of contribution, not only code, in a form that lasts. | projects | "diverse forms of contribution" |
| PU-2 | A contributor can hold and show what they did across projects, under an identity that they control, and take it elsewhere. | contributors | "portable"; "identity, trust, and data sovereignty" |
| PU-3 | A reader can tell who says a thing and how far it was checked. | readers | None. The architect adds it: without it the rest cannot be trusted. |
| PU-4 | People and projects can find one another for collaboration. | all | "helping people discover meaningful relationships and opportunities for collaboration" |
| PU-5 | A person stays in control of how they appear: consent, pseudonyms, withdrawal. | contributors | "human-centred, privacy-conscious" |
| PU-6 | Anyone can run it: with no host, with their own, or with one run for them. | operators | "hosting flexibility, including self-hosting and optional managed deployment". *With no host* is the architect's addition. |
| PU-7 | regn carries the weight of people and contributions, so that Prikk and Planeter stay small. | neighbouring projects | "a separate companion project that cooperates with Prikk VCS and Planeter Forge, while maintaining clear architectural and organizational boundaries". *Carries the weight* is the architect's reading ([ADR 0002](../adr/0002-the-weight-of-people-and-contributions.md)). |
| PU-8 | A small team can maintain regn for many years. | the project | "long-term maintainability, interoperability, and sustainable operation" |

## 2. Capabilities

### Phase 1: the record and the tool

| ID | regn shall | Traces to | St. |
|---|---|---|---|
| CAP-1 | define the statements of the first model: *project*, *contribution*, *actor*, *binding*, *acceptance* and *withdrawal*, each with a fixed set of fields, and a way to replace a statement by a later one. Every signed statement names its record and the key of its speaker. | PU-1, PU-2 | P |
| CAP-2 | name kinds of work from an open list with a documented core, keep a kind of work that it does not know, and show it as written. | PU-1 | P |
| CAP-3 | write a statement as a file into a working copy, for the person to commit and seal with Prikk. | PU-1, PU-5 | P |
| CAP-4 | check a record: its structure; the keys that it names; that each statement was written once; the speaker and the bases of each statement; the standing of each contribution; and every fault. It reports for people, and for programs in a versioned form. | PU-3 | P |
| CAP-5 | derive from a repository's history on which patches a signature by a given key stands, and which key sealed them, as facts with their bases. It says with each that a signature does not show who wrote a patch. | PU-1, PU-3 | P |
| CAP-6 | make static pages from a checked record: a project's page, a statement's page, a key's or an actor's page. | PU-1, PU-6 | P |
| CAP-7 | let a person keep a personal record: an actor, bindings to keys that are made from both sides, and several personas that stay apart. | PU-2, PU-5 | P |

### Phase 2: a host

| ID | A host shall | Traces to | St. |
|---|---|---|---|
| CAP-8 | follow records from their sources, check them again when they change, and note what it saw and when. | PU-4, PU-6 | P |
| CAP-9 | let people sign in through a sign-in provider, and link an account to an actor only by the person's own act. | PU-2, PU-5 | P |
| CAP-10 | let a person accept, hide and withdraw, for each statement about them and for each of their keys. | PU-5 | P |
| CAP-11 | let a person write a name and a description that they can change and delete. | PU-5 | P |
| CAP-12 | let a person who has no key be acknowledged, and decide how they appear. | PU-1, PU-5 | P |
| CAP-13 | offer a read API with a published description and one shape for every error. | PU-6, PU-8 | P |
| CAP-14 | give a person everything it holds about them, and delete it on their request. | PU-5 | P |
| CAP-15 | let its operator stop showing a statement, a text or a record, and let people report. | PU-5 | P |
| CAP-16 | build its projections again from records, host state and observations. | PU-6, PU-8 | P |

### Phase 3: the network

| ID | regn shall | Traces to | St. |
|---|---|---|---|
| CAP-17 | let people find people and projects by kind of work, by topic, and by shared history, without ranking. | PU-4 | P |
| CAP-18 | let a project state a need and an actor state an offer, and bring them together. | PU-4 | P |
| CAP-19 | show work that a forge observed, such as reviews, as that forge's word. | PU-1 | P |
| CAP-20 | carry disputes and endorsements as statements of their own. | PU-3, PU-5 | P |

### Phase 4: many hosts

| ID | regn shall | Traces to | St. |
|---|---|---|---|
| CAP-21 | let a person move between hosts and lose nothing that is theirs; two hosts that hold the same history of one record, with the same signatures, and that adopt the keys that the record names, derive the same statements and the same signed bases from it. A host that holds less says *not judged*, and never more. | PU-2, PU-6 | P |
| CAP-22 | export what it holds in documented open formats, and bridge to other networks where the owner decides so. | PU-4 | P |

## 3. Evidence and honesty

| ID | Requirement | Traces to | St. |
|---|---|---|---|
| EV-1 | Every fact that regn shows carries its speaker and its bases. | PU-3 | P |
| EV-2 | The set of bases is fixed and small. Each has one sentence for what it means and one for what it does not mean, and every surface uses them unchanged. | PU-3 | P |
| EV-3 | A label that regn derives is never stronger than every basis under it. | PU-3 | P |
| EV-4 | An unknown, missing or failed check is shown as such and never counts as passed. Where Prikk's reports do not let regn decide, regn says *not judged*, and why. | PU-3 | P |
| EV-5 | A key is compared, stored and shown by its public key. Where a reader may compare a key, all 64 digits are shown. A key id is a label beside it. | PU-3 | P |
| EV-6 | A date is shown as the word of whoever gave it: the speaker's, or the host's. regn never writes that something was signed or proved at a time. | PU-3 | P |
| EV-7 | No list orders people by an amount, and no surface compares one person's amount with another's. | PU-5, NG-1 | P |
| EV-8 | The standing of a contribution, and what has happened to it since ([Concepts](../design/concepts.md), section 5), are shown in the same way on every surface that shows the statement. A statement that was *withdrawn* or *removed* is not shown on a page. A check of a record lists it as ended, and says how. | PU-3, PU-5 | P |
| EV-9 | An automated agent is shown as an agent, with the actor who answers for it, wherever it appears. | PU-3 | P |
| EV-10 | A name is a label. A page that shows a project's name shows its record id, the keys that the record names, and on whose word the record was chosen. | PU-3 | P |
| EV-11 | regn concludes nothing that the signed text does not itself say. Prikk's signatures are checked against keys that the text names, and are never the source of a name. | PU-3 | P |
| EV-12 | No sentence of regn says more than its basis. In particular it does not say who holds a key, who chose the keys of a copy, or who wrote a patch. | PU-3 | P |

## 4. Privacy and consent

| ID | Requirement | Traces to | St. |
|---|---|---|---|
| PRV-1 | The record format has no field for a name, a handle or an address of a person: it names people by identifiers with no name in them. Free text is short, and when the tool makes a file that holds any, it says that a name in it would be permanent: before anything is committed. | PU-5 | P |
| PRV-2 | A statement is shown with its subject only after the subject accepted. Only the person concerned can attach a name to a key or to a statement. | PU-5 | P |
| PRV-3 | Nothing is linked by guessing. No e-mail address is used to find, link or merge anyone. | PU-5 | P |
| PRV-4 | Several actors of one person stay apart: regn offers nothing that reveals or suggests the link. | PU-5 | P |
| PRV-5 | Before anything becomes permanent, the person sees all of it and is told what will be permanent. The tool never commits and never seals. | PU-5 | P |
| PRV-6 | A host holds as little personal data as its features need, and no e-mail address. A log holds no secret, no token and no network address. | PU-5, PU-6 | P |
| PRV-7 | A withdrawal is honoured by every host that reads it. The limits are stated where the act is offered: copies that others hold remain, and a withdrawal in a project's record reaches the readers of that record when a maintainer seals it. | PU-5 | P |
| PRV-8 | A person can export and delete what a host holds about them. | PU-5 | P |
| PRV-9 | A host shows nothing more widely than its source does. To someone who may not see a thing, it looks as if it did not exist. | PU-5 | P |
| PRV-10 | A page loads nothing from a third party, and a host keeps no profile of what readers look at. | PU-5 | P |

## 5. Security and trust

| ID | Requirement | Traces to | St. |
|---|---|---|---|
| SEC-1 | regn holds no private key, signs nothing, and starts no Prikk command that reads a seed. | PU-7, PU-8 | P |
| SEC-2 | The speaker of a signed statement is the key that the statement names, and it counts only when Prikk reports a `sound` signature by exactly that key on the patch that created the statement. Neither the name alone nor a signature alone makes a speaker. | PU-3 | P |
| SEC-3 | A binding counts only when both the actor and the key made it. | PU-2, PU-3 | P |
| SEC-4 | Everything that comes from a repository, a file, a source or a forge is untrusted: bounded in size and time, parsed strictly, and printed with control characters made visible. | PU-6 | P |
| SEC-5 | On a host, Prikk runs confined, and the machine holds no seed. | PU-6 | P |
| SEC-6 | Every route of a host asks one authorization function, and that function denies by default. | PU-6 | P |
| SEC-7 | A host connects outward only to destinations that its operator allowed. | PU-6 | P |
| SEC-8 | With every release the code is audited for security flaws. Where a change brings a new data flow, an integration with something outside, or logic of signing in or of permission, the threat model is brought up to date; otherwise the existing controls are checked to hold still. | PU-8 | E |
| SEC-9 | Every dependency is measured, justified and locked. There is no standing exception to an advisory. | PU-8 | P |
| SEC-10 | Signing in is never shown as signing a statement. | PU-3 | P |
| SEC-11 | Paths and other details of the local machine that Prikk's reports contain never reach a report of regn, a page or the API. | PU-5, PU-6 | P |
| SEC-12 | A statement names its record and counts in no other, wherever its patch is copied. | PU-3 | P |
| SEC-13 | A seal counts as a project's only when the record names the sealing key at that point of its history. The keys that a copy adopts are never taken as the project's. | PU-3 | P |
| SEC-14 | What regn reports about a record is derived from history as Prikk reports it, never from the files of a working folder. Where a listing is cut short, a block comes without its operations, a path is not resolved or a report is of a version that regn does not know, the check stops: regn says that it could not run, and judges nothing. That is not a fault of the record, and it is never a pass. | PU-3, PU-6 | P |

## 6. Integration

| ID | Requirement | Traces to | St. |
|---|---|---|---|
| INT-1 | regn uses Prikk only through the `prikk` command and its reports *(P; Prikk itself rules that this is the interface to build on)*. The lowest Prikk version is **0.74.0** *(E: the owner, 2026-12-29)*. regn names the range of Prikk versions that it was tested with, and repeats its measurements for each Prikk release *(P)*. | PU-7 | P; E in part |
| INT-2 | regn needs no change to any Prikk format. What it would like from Prikk is asked through the owner. | PU-7 | P |
| INT-3 | regn uses Planeter only through its read API and its HTTPS transport, and works fully without Planeter. | PU-7 | P |
| INT-4 | A repository can reach regn from a local path, from a file, from a Prikk remote over ssh, and from a forge over HTTPS. | PU-6 | P |
| INT-5 | Sign-in is through OpenID Connect. An account is keyed by issuer and subject. | PU-6 | P |
| INT-6 | Every output for programs names its schema version. Within one version, changes only add. | PU-8 | P |

## 7. Standards

| ID | Requirement | Traces to | St. |
|---|---|---|---|
| STD-1 | Where an existing list or format says the same thing, regn maps to it and says so, instead of inventing another: for kinds of work, for the description of the API, for exports. | PU-4, PU-8 | P |
| STD-2 | Pages are plain HTML that works without scripts, and aim at WCAG 2.2 level AA. The aim is stated as an aim, not as a claim of conformance. | PU-6 | P |
| STD-3 | The read API is described by an OpenAPI document that a test holds to the routes. | PU-8 | P |
| STD-4 | No federation protocol and no bridge is built before decision point 3 settles which, and whether. | NG-10 | P |

## 8. Operation

| ID | Requirement | Traces to | St. |
|---|---|---|---|
| OPS-1 | A host is one program with one database file by default. It needs no other service than `prikk`, and a sign-in provider if people sign in. | PU-6, PU-8 | P |
| OPS-2 | Running one's own host is the first-class way: installing, upgrading, backing up, restoring and rebuilding are documented and tested. | PU-6 | P |
| OPS-3 | A host run for others is the same program. No feature exists only there. | PU-6 | P |
| OPS-4 | Hosts run on Linux. The tool runs where Prikk can write: Linux, macOS and Windows. | PU-6 | P |
| OPS-5 | What a host stores moves forward only: an older program refuses host state that a newer one wrote. A statement in a format that a program does not know is not judged by it, and what the statement ends is still honoured. From decision point 1 on, a change to the record format ships with a tested way forward. | PU-8 | P |
| OPS-6 | Every followed source has limits on size, time and frequency. | PU-6 | P |
| OPS-7 | What an operator needs to see is available without personal data in it. | PU-5, PU-6 | P |

## 9. Words and use

| ID | Requirement | Traces to | St. |
|---|---|---|---|
| UX-1 | One word for one thing: every document, message and page uses the [glossary](../reference/glossary.md), and avoids the words it lists as belonging to others. | PU-3 | P |
| UX-2 | A reader who has never seen regn can tell, from a page alone, who says a thing and what was checked. A prepared test with readers holds this before decision point 1 is passed. | PU-3 | P |
| UX-3 | A graphical interface supports several languages (E). Every word of a page comes from a catalogue of messages, and a missing message is visible as missing (P). Which languages come first is OQ-12. | PU-6 | P; E in part |
| UX-4 | Less is more: a page shows limited information and follows a considered workflow; a fuller view may be offered to those who know the tool (E). Nothing is on a page that no requirement asks for (P: this is how the architect proposes to hold the rule). | PU-8 | E; P in part |
| UX-5 | When the tool refuses, it says what happened, that nothing changed, and the way on. Its exit codes are 0 for "it holds", 1 for "it does not", and 2 for a command it did not understand, as Prikk's are. | PU-3 | P |
| UX-6 | The tool's own text is English. | PU-8 | P |

## 10. Deferred

A deferred item is not forgotten and not promised. Each names what would bring it back.

| ID | Deferred | Comes back when |
|---|---|---|
| DEF-1 | A protocol between hosts. | Decision point 3. |
| DEF-2 | Bridges to ActivityPub, ForgeFed, the AT Protocol, or credential formats. | Decision point 3. |
| DEF-3 | Signing in a browser. | The owner asks ([OQ-7](open-questions.md)). |
| DEF-4 | A key of a host's own, to vouch for its observations. | Decision point 3 ([OQ-8](open-questions.md)). |
| DEF-5 | Records that were not registered as public. | A design of visibility exists. |
| DEF-6 | Groups and organizations as actors with members. | The RFC on actors and keys is done. |
| DEF-7 | Notifications, by e-mail or otherwise. | A real need at a host. It would bring e-mail addresses into host state. |
| DEF-8 | Work recorded in systems other than Prikk and Planeter. | A project asks, after decision point 2. |

## 11. Upstream dependencies

What regn needs from others. [Upstream](upstream.md) says how each is followed.

| ID | From | Need | State on 2026-12-28 |
|---|---|---|---|
| UD-1 | Prikk | `prikk remote`: pull by name, with reports for programs. | Designed in Prikk's RFC 176, proposed, not frozen. Planned for 0.74.0. |
| UD-2 | Prikk | Reports whose meaning stays, or changes with notice. | A tested contract page exists. No promise of stability before Prikk 1.0. |
| UD-3 | Prikk | For a patch: every AUTHOR signature, each with its key id, its public key and its outcome. | A report names one signer (read). A patch with two signers could not be made with Prikk's commands (measured). A request is prepared. Until it is answered, regn says *not judged* where the named key is not the one reported. |
| UD-4 | Prikk | Retiring an AUTHOR key. | In design for 0.72.0. It is local to one repository. |
| UD-5 | Planeter | A way to learn of changes without asking for everything again. | Not there. Signed webhooks are planned by Planeter. |
| UD-6 | Planeter | A way for a person to show that a forge account is theirs. | Not there. Planeter's roadmap defers portable identity until a standard interoperates. |
| UD-7 | A sign-in provider | Correct OpenID Connect behaviour. | The ecosystem's preferred provider, sui-id, is itself before its 1.0. |
| UD-8 | Prikk | The public key beside each sealing key id that `verify` reports, also for a key that the copy has retired. | Not there (measured on 0.71.0). A request is prepared. Until it is answered, regn says *not judged* for a seal whose key it cannot name. |
| UD-9 | Planeter | A documented way to feed a copy that holds no key from a forge, so that the copy can list the operations of a branch. | A copy fed from Planeter 0.15.0 holds a received branch, and Prikk's `log --paths` does not read one (read in Planeter's source; the refusal measured on Prikk 0.71.0). Needed for phase 3. |

## 12. Open questions of the owner

They are listed, with options and the architect's leaning, in [Open questions](open-questions.md): `OQ-1` to `OQ-18`.

## 13. Traceability

Every requirement names the purpose it serves, in its row. The other direction:

| Purpose | Served by |
|---|---|
| PU-1 | CAP-1, CAP-2, CAP-3, CAP-5, CAP-6, CAP-12, CAP-19 |
| PU-2 | CAP-1, CAP-7, CAP-9, CAP-21, SEC-3 |
| PU-3 | CAP-4, CAP-5, CAP-20, EV-1 to EV-6, EV-8 to EV-12, SEC-2, SEC-3, SEC-10, SEC-12 to SEC-14, UX-1, UX-2, UX-5 |
| PU-4 | CAP-8, CAP-17, CAP-18, CAP-22, STD-1 |
| PU-5 | CAP-3, CAP-7, CAP-9 to CAP-12, CAP-14, CAP-15, CAP-20, EV-7, EV-8, PRV-1 to PRV-10, SEC-11, OPS-7 |
| PU-6 | CAP-6, CAP-8, CAP-13, CAP-16, CAP-21, PRV-6, SEC-4 to SEC-7, SEC-11, SEC-14, INT-4, INT-5, STD-2, OPS-1 to OPS-4, OPS-6, OPS-7, UX-3 |
| PU-7 | SEC-1, INT-1, INT-2, INT-3 |
| PU-8 | CAP-13, CAP-16, SEC-1, SEC-8, SEC-9, INT-6, STD-1, STD-3, OPS-1, OPS-5, UX-4, UX-6 |

Threats trace to requirements in the [threat model](../design/threat-model.md), section 7. From RFC 001 on, each test names the requirement that it holds. A later RFC adds the check that lists requirements which no test names.
