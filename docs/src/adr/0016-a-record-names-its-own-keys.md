# ADR 0016: A record is identified by its root, and names its own keys

| | |
|---|---|
| **Status** | Established, with RFC 002. Point 5 lets any one key in force change the keys: that holds for the first format. |
| **Date** | 2026-12-28 |
| **Decided by** | The owner, on 2026-12-30: the answers to [OQ-1 and OQ-16](../project/open-questions.md), and the acceptance of RFC 002, which holds these rules. The owner accepted residual risk RR-11 of the [threat model](../design/threat-model.md) for the first format. |
| **Concerns** | The charter, principles 2 and 4; requirements EV-10, EV-11, SEC-12, SEC-13; threats T-5, T-22, T-23, T-25; [ADR 0003](0003-a-speaker-and-bases-for-every-statement.md), [ADR 0006](0006-records-live-in-prikk-history.md). |

## Context

A project acknowledges a contribution by sealing a statement. For that to mean anything, a reader must know **which keys are the project's**.

Prikk does not say. Its reference states: "There is no repository identifier, no peer identity, and no origin field anywhere in a persisted object." Each copy of a repository adopts maintainer keys for itself, and "the adopted set is an admission filter for what this repository keeps, never a trust anchor for anyone else". The record of who was adopted and retired, Prikk's trust chain, "never travels". These are deliberate decisions of Prikk, and sound ones for a version control system.

The first draft of regn's model defined a project as "a repository and the maintainer keys that it adopts". **That is a different thing in every copy.** It was measured on 2026-12-28, on Prikk 0.71.0: a contributor's own working copy adopts the contributor's own maintainer key beside the project's, and seals a new statement with it. By the first draft's rule, `regn check` in that copy would have called the contributor's own statement *acknowledged*.

## Decision

1. **The first statement of a record is its root.** The root of a project record is a *project* statement that names the project's maintainer keys by their full public keys. One of the keys that it names seals it.
2. **The record id is the statement id of the root.** It fixes the root's text, and so the keys: no other text can stand behind the same id. The reverse does not hold. The same text, written again, is another root with another id.
3. **Every other statement names the record id.** It counts in that record, and in no other, wherever its patch is copied.
4. **A seal is the project's when the record names the sealing key** at that point of its history. A seal by any other key says nothing about the project, whatever a copy adopts.
5. **The keys change by the record's own word.** A later *project* statement that replaces the current one names the keys from then on. It counts only if a key that the record named until then sealed it. It holds for the blocks after its own.
6. **A reader takes the record id on somebody's word,** and regn says whose: the basis *record as told*. Everything else follows from signed text and from Prikk's checks.
7. **What a copy adopts is a mechanism, not an authority.** Prikk checks a seal only for a key that the copy adopts. regn reports a key that the copy adopts and the record does not name, and a key that the record names and the copy does not adopt, and tells the reader what each means.

## Alternatives

- **The keys that a copy adopts are the project's keys.** The first draft. Different in every copy; measured to be wrong in a contributor's own copy.
- **Prikk's trust chain as the history of the project's keys.** It is local to a copy and does not travel. Prikk can write a copy's whole trust record to a file for a fresh copy to take, and says of it that "importing it is trusting it whole": that is a way to set up a copy, not a statement that a reader can check.
- **A registry of projects at a host.** It makes the host the authority on whose keys are whose, against principle 4.
- **A random identifier in the root.** It would fix nothing: an imitation could carry the same identifier with other keys.
- **No identity for a record: name the keys in every statement.** One maintainer who keeps two projects with one key could then move a statement from one to the other.
- **More than one key to change the keys, already in the first format.** Examined on 2026-12-30, before the owner decided. Counting the seals on one block is not sound: a seal can come after the block exists, and nothing in a history fixes when (RFC 003, section 3.6). A change that takes effect only after a number of further blocks counts blocks where people mean time, and whoever makes blocks can defeat it. Agreement as statements in the history looked sound, and it is a new kind of statement: it is designed in an RFC of its own before decision point 1 (RFC 002, sections 13 and 14). *Added on 2026-12-30:* RFC 004 is that RFC. It found that such a statement is a key's own only by a seal, so that this way has limits of its own. Its section 14 says what the owner is asked, and when.

## Consequences

- **A project publishes one line:** its record id. Where it does so is its own choice: its README, its site, its forge page.
- **regn has rules of its own for the keys of a record.** They are few, they live in one place in the code, and they are tested with planted wrong inputs.
- **A copy must adopt the keys that the record names** before Prikk will check their seals. regn says which, and with which Prikk command. regn itself changes nothing in a repository.
- **A stolen key can name new keys.** Whoever holds a key that the record names can seal a *project* statement that names keys of their own. The way out is a new record, and telling readers. Prikk states the same limit for itself: it "cannot know when the theft was". The owner accepted this for the first format on 2026-12-30. Agreement of several keys and a waiting time are later work (design question DQ-13).
- **Two continuations of one record,** each naming other keys, are two views. A reader sees the one that their source gives, and finds the other only by comparing. Prikk states the same for a branch.
- **A personal record gets the same shape:** its root is an *actor* statement that names the actor's keys. The RFC on actors and keys designs it.

## What would change it

A Prikk that gave a repository an identity, or that carried a signed trust record which every copy checks. Prikk's own design round leans against the second ("leave it out"). Either would let regn drop rules of its own; neither is assumed.
