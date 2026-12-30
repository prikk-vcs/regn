# Open questions

| | |
|---|---|
| **Document** | What is not decided, and whose decision it is. |
| **Status** | A working list, started by the architect on 2026-12-28 and revised on the same day after two reviews. Nothing under *The questions* is decided. A question leaves that list when it is decided; the decision is then written into a [decision record](../adr/index.md) or an RFC, and the section *Decided* points to it. |
| **Not** | The architect's own design questions. Those are in the [architecture](../design/architecture.md), section 14, and are settled in RFCs. |

## How to read this page

Each question belongs to **the owner**. For each, the page gives why it matters, the options, the architect's leaning, and when an answer is needed. A leaning is a recommendation, not a decision.

**This book keeps three things apart:**

- **Established:** the owner, or a rule that the owner's projects share, decided it. The [decision records](../adr/index.md) say which and when. A page retells such a decision without adding to it; what the architect adds or reads into it is a proposal, and is marked as one.
- **Proposed:** the architect recommends it, with reasons and alternatives. It holds only when the owner authorizes it.
- **Open:** listed here, or in the architecture's design questions.

## The questions

### OQ-1. Where do signed statements live?

**Why it matters.** It is the central decision of the architecture, and every format follows from it.

**Options.** They carry the letters of the [architecture](../design/architecture.md), section 3.1. (A) In a host's database. (B) In signed documents of regn's own. (C) In Prikk history, with hosts as indexes.

**Leaning.** (C). The argument and the costs are in the [architecture](../design/architecture.md), section 3, and in [ADR 0006](../adr/0006-records-live-in-prikk-history.md). The costs are real: Prikk's signatures say less than a first design assumed, so a statement must name its speaker's key and its record, and a record must name its own keys ([ADR 0016](../adr/0016-a-record-names-its-own-keys.md)). The owner set the Prikk release that is to bring `prikk remote` as the Prikk to develop against: 0.74.0 or higher since 2026-12-29. The architect reads this as fitting (C), with `remote` as one way in which a record travels between its owner and a host. **That reading is the architect's, and it needs the owner's confirmation.**

**Reviewed on 2026-12-30, after the measurements.** The [architecture](../design/architecture.md), section 3.5, names three findings that would change this decision. The first was put to the test: Prikk's reports do not yet let regn judge every statement, the owner conveyed the request, and Prikk answered that the missing report is to come. In every measured case regn's rules gave no wrong answer: where they could not decide, they said so. The second finding is the one to watch: Prikk changes fast and promises no stable format before its 1.0, so the first format is a trial and the first records are the ecosystem's own. The leaning stays (C).

**A second part of the same question: what the owner means `prikk remote` to do for regn.** As designed, `remote` is ssh between two sides that arranged it; it has no reading by anyone unnamed. So it can serve regn in two ways. (i) A host *pulls* records from where their owners keep them. (ii) People *push* their records to a host, which keeps a copy with no signing key. The architect leaves the choice to the RFC on following, after `remote` is released and measured ([architecture](../design/architecture.md), DQ-11). If the owner has one of the two in mind, it should be said now. One difference is known before any measurement: to pull over ssh, a host must hold a secret of its own that every place which it follows trusts; a host that is pushed to holds none.

**Needed by.** Before RFC 002 is accepted.

### OQ-2. Whose projects come first?

**Why it matters.** With (C) above, a project needs a Prikk repository to keep a record.

**Options.** (a) Only projects whose source is kept in Prikk, until decision point 2. (b) Any project from the start, with a small Prikk repository kept for the record alone.

**Leaning.** (b), and it is hardly a choice: on 2026-12-28 Prikk, Planeter and regn themselves publish their source as Git repositories. The ecosystem's own projects are the first users, and each would keep its record in a Prikk repository of its own. What (a) would add, facts derived from the source's own history, comes when a project keeps its source in Prikk.

**Reviewed on 2026-12-30: (b) is more than a way around.** A record that shares a branch with source shares its fate. A rollback of Prikk empties the whole branch, and the record with it (RFC 003, M-36). And a repository that adopts keys for the sake of its source can come to hold a change of keys that no key of the record sealed ([threat model](../design/threat-model.md), RR-12). A repository that holds the record and nothing else adopts the record's keys and no others, and nobody rolls its branch back for the sake of code. **So the history of a record is kept apart from the history of code.** For a project whose source is elsewhere, that is the repository of (b). For a project whose source is in Prikk, the architect's first wording, "a repository for the record alone", reached too far and was corrected on the same day: a record in another repository cannot be checked against the patches that its statements point to, and a project then has two places to know. A branch of its own in the source's repository may serve better. Which of the two, is measured when a project first keeps its source in Prikk; today none does.

**Needed by.** Before RFC 002 is accepted.

### OQ-3. How is the work of automated agents shown?

**Why it matters.** Much of the work in this ecosystem is done by AI agents under a person's direction. A network that connects *people* must not show an agent's work as a person's, and should not hide that it was done.

**Options.** (a) An agent is an actor of its own sort, with the actor who answers for it; it appears on a project's pages and is left out of the discovery of people. (b) An agent's work is shown as the work of the person who directs it, with a mark. (c) Agents are not shown at all.

**Leaning.** (a). It says what happened, and it keeps people and agents apart where people look for people.

**Needed by.** Before the RFC on actors and keys is accepted.

### OQ-4. Will there be a host run for others?

**Why it matters.** It brings duties: answering for personal data, handling abuse, being available. It also decides how far the project invests in what only such a host needs.

**Options.** (a) No; the project publishes software only. (b) A public host for the ecosystem's own projects. (c) A host as a service for others, run by the owner or by another party.

**Leaning.** None yet. The architecture keeps all three possible and gives no feature to (c) alone.

**Needed by.** Decision point 2.

### OQ-5. How is the project governed when others take part?

**Why it matters.** Today the owner decides, the architect proposes, and a development team builds. A contribution network should say how it treats its own contributors.

**Options.** To be drawn up: the owner's sole decision as today; named maintainers; rules of conduct for the project's own spaces; protection of the name.

**Leaning.** As today until the first release, and a short written statement before others are invited.

**Needed by.** Before contributions from outside are invited.

### OQ-6. Where does "these keys are one person" live?

**Why it matters.** Prikk has an accepted design for a statement that a new key continues an old one, deferred until somebody asks. regn needs the same fact for its actors. Two mechanisms for one thing would confuse.

**Options.** (a) In regn: the binding of keys to an actor, in a personal record. Prikk's part stays unbuilt. (b) In Prikk: regn asks for it and reads it. (c) Both, with a written rule of which holds where.

**Leaning.** (a). It is about people, and that weight is regn's to carry.

**Needed by.** Before the RFC on actors and keys is accepted.

### OQ-7. May a browser ever sign?

**Why it matters.** People without Prikk cannot sign. A key kept by the browser would let them, and would make the page that serves the script a party that must be trusted.

**Options.** (a) Never. (b) Not now; looked at again at decision point 2, with what people without keys said. (c) Yes, as a marked, weaker basis.

**Leaning.** (b).

**Needed by.** Decision point 2.

### OQ-8. May a host hold a key of its own, to vouch for what it saw?

**Why it matters.** Between hosts, an observation is only worth something if the receiver can tell that the sender made it. Such a key would never sign for a person, but it is a key on a server.

**Options.** (a) Never. (b) Only if decision point 3 chooses an exchange between hosts that needs it.

**Leaning.** (b).

**Needed by.** Decision point 3.

### OQ-9. What does a host do when a source disappears or becomes private?

**Why it matters.** From outside, a removed repository, a private one and one that never existed look the same. The host still holds a copy.

**Options.** (a) Go on showing what it holds, marked as no longer reachable. (b) Stop showing after a short time, and say that the source went away. (c) Delete the copy at once.

**Leaning.** (b). It respects a project's wish to withdraw without making a brief outage destroy anything.

**Needed by.** With the RFC on following.

### OQ-10. Are the crates published, and under which names?

**Why it matters.** A name on a public registry is taken once. The architect has not looked whether `regn` and `regn-*` are free there, because looking means asking an outside service about this project's name.

**Options.** (a) Publish from the first release. (b) Publish from decision point 1. (c) Do not publish; ship programs only.

**Leaning.** The look-up, of the one name `regn`, as soon as the owner agrees to it. **No empty crate to reserve a name** (changed on 2026-12-29): a crate that carries the project's name and does nothing tells its user something untrue, a published version is never removed, and publishing needs a secret of the owner's. The first thing published under the name is a true release, and an RFC on publishing comes before it: who publishes, from which workflow, and with which credential. If the name is taken, that RFC chooses the name of the package, and the command stays `regn`.

**Needed by.** The look-up: before RFC 002 is accepted, because that RFC names more crates, and another name is cheapest before they exist. The decision on publishing: before the first release that publishes a crate. The tag of 0.1.0 did not wait for either: the owner authorized that tag on 2026-12-29, 0.1.0 publishes no crate, and a gate holds `publish = false`.

### OQ-11. Which repositories keep the first records?

**Why it matters.** Decision point 1 needs at least three records in real use.

**Options.** regn's own project, and others of the ecosystem that the owner names.

**Leaning.** regn's own from its first release that can check a record; two more by the fourth release. Where each record is kept and how others reach it (an ssh host, a forge, a published file) is the owner's to say for each project.

**Needed by.** Before 0.3.0, for regn's own record; before 0.4.0, for the others.

### OQ-12. Which languages come first?

**Why it matters.** The shared rules ask for English in all documentation and code comments, and for a user interface whose words can be translated. Which languages a page of regn is first written in decides who can read a record, and what must be translated before a release.

**Options.** (a) English and Japanese, as Planeter. (b) English only until decision point 1.

**Leaning.** (a) for pages, with the tool's own text in English. Who reads the Japanese is the owner's to say.

**Needed by.** Before the RFC on pages is accepted.

### OQ-14. Who keeps the core list of kinds of work?

**Why it matters.** The list decides which work has a word of its own on every page. A list that one project changes alone can drift from what others mean by the same word.

**Options.** (a) The project, by RFC; communities add their own words beside it. (b) A shared body outside the project.

**Leaning.** (a). **Reviewed twice on 2026-12-30.** A statement that was signed with a word must go on meaning what it meant. The first review added a rule that a word never changes its meaning, and let the list grow. That was not enough: a word that enters the list later would give a meaning to statements that were signed before it had one. RFC 002 already has the rule that settles it: a changed meaning is a new format. **So the core list belongs to the format.** `regn-statement-v0` has its fourteen words for good, a statement with any other word is kept and shown as its speaker's own word, and a later format may have another list. The project keeps the list by RFC, with each format. (b) would make every page of regn depend on a body that does not exist.

**Needed by.** Before RFC 002 is accepted.

### OQ-15. Who reviews the duties of an operator, and when?

**Why it matters.** Before anyone runs a host for the public, what is told to people and what the operator owes under the law must be read by someone qualified. The architect is not.

**Options.** (a) A qualified person whom the owner names reads the operator's duties before decision point 2. (b) The project publishes software only and leaves every duty to whoever runs a host, with a plain notice that nobody qualified has read it. (c) The review waits until someone wants to run a host for others.

**Leaning.** (a) if a host for the public is among the options at decision point 2 (OQ-4); otherwise (b), said openly. The architect cannot judge which law applies to whom.

**Needed by.** Before decision point 2.

### OQ-16. Is one key enough to change the keys of a record?

**Why it matters.** A record names the maintainer keys that speak for its project, and a later *project* statement changes them. In the first format, any one key in force can do that. Whoever steals one such key can name keys of their own, and a reader cannot tell the theft from an honest change: Prikk keeps no time, so "which came first" cannot settle it. This is residual risk RR-11 of the [threat model](../design/threat-model.md). Accepting a risk of this weight is the owner's.

**Options.** (a) One key in force is enough, as in the first format; the way out of a theft is a new record, and telling readers. (b) The record names how many of its keys must agree, and a change of keys counts when its block carries that many seals. (c) A change of keys takes effect only after a number of further blocks, so that the other holders can object. (d) The record names how many of its keys must agree, and each agreement is a statement of its own in the history, sealed by the holder who agrees.

**Leaning.** (a) for the first format, with the risk said in plain words wherever keys are shown, and (d) as a later change of the format, in an RFC of its own before decision point 1 ([architecture](../design/architecture.md), DQ-13). **Examined on 2026-12-30, by design and by measurement** (RFC 003, section 3.6). (b) is not sound. Prikk can put the seals of two keys on one block, but the second seal comes after the block exists, and nothing in a history fixes when: the change would wait inside the history while blocks are built on it, a proposal that was given up would wait for ever for whoever later holds enough keys of that time, and a holder could agree without seeing it, because sealing a proposal is the same act as accepting any work. (c) counts blocks where people mean time, and can be defeated by whoever makes blocks. (d) gives every agreement a place in the history, and needs one seal for each block, as today; it is a new kind of statement, so it changes the format. The same examination found a second risk: a seal that comes later can make an old proposal count ([threat model](../design/threat-model.md), RR-12). A second review on the same day placed it rightly: it is no risk of the one-key rule alone. It comes from Prikk keeping seals outside what a history fixes, so it belongs to the choice of Prikk history (OQ-1). One key makes it cheap, agreement of several keys makes it dear, and only Prikk can end it.

**Needed by.** Before RFC 002 is accepted.

### OQ-17. Which requests go to Prikk and to Planeter, and when?

**Why it matters.** regn asks nothing of its neighbours by itself: the architect writes a request with its evidence, and the owner conveys it or does not. Coordination between the projects is the owner's. Three requests concern the first phase.

**Options.** (a) Convey now the requests that phase 1 gains from: to Prikk, every AUTHOR signature of a patch (UD-3), the public key beside each sealing key id (UD-8), and a test file that holds a patch with more than one signature. Leave the requests to Planeter (UD-5, UD-6, UD-9) until the forge connection is designed. (b) Convey all of them now. (c) Convey none until decision point 1.

**Leaning.** (a), with one change of 2026-12-29: the test file is no longer asked for, because the architect made the test tool. regn is safe without any of the requests: where a report is missing it says *not judged*. But the measurement of that day shows that the first decides more than how often (RFC 003, section 3.5). Prikk's own design of signatures is easier to extend before its 1.0 than after. The architect wrote that request, with the second beside it, as a letter for the owner.

**Decided in part on 2026-12-29.** The owner conveyed the two requests to Prikk on that day ([Upstream](upstream.md), section 2.4). Prikk's architect answered on the same day: both are to come in Prikk 0.73.0, a release before `prikk remote`, and are not yet built. What stays open is whether and when the requests to Planeter go. The requests are in [Upstream](upstream.md), sections 2.4 and 3.

**Needed by.** Before RFC 003 is accepted.

## Decided

A question that is decided leaves the list above, and keeps its number.

| Question | Decided | Where |
|---|---|---|
| OQ-13 | **Who builds the ground?** The architect. The owner, 2026-12-28. | [ADR 0017](../adr/0017-the-architect-builds-the-ground.md) |

## Things noticed while preparing the foundation

They are not questions of design, and they are the owner's to act on or to leave.

- The preliminary studies describe Prikk 0.68.0 and Planeter 0.13.0. Both have moved. Prikk 0.68.0 is among the versions that a published advisory affects. Nothing in this book rests on the studies' version-specific statements without a fresh check.
- Review and discussion, the largest kinds of work that leave no patch, are recorded by the forge and not by Prikk. Showing them well will need two things from Planeter that do not exist today ([Upstream](upstream.md), section 3).
- `SECURITY.md` asks for reports through GitHub's private vulnerability reporting. That setting was off when the foundation was published. The architect turned it on, with the owner's permission, on 2026-12-28.
