# RFC 004 — Agreement of several keys

**Status.** Proposed
**Tracks.** The roadmap: the RFC on agreement by several keys, which is to be written before decision point 1. Requirements CAP-4, SEC-12, SEC-13, OPS-5, UX-1, UX-5. Threat T-25 and residual risks RR-11 and RR-12 of the threat model. Design question DQ-13. Open questions OQ-16 (decided) and OQ-18.
**Touches.** If its rule is accepted: the format `regn-statement-v1` (the `project` statement, and a new kind of statement); `regn-model` (the rules for the keys of a record); `regn-record`; `crates/regn` (`regn write`, `regn check`); the reference page of the record format; the [glossary](../../docs/src/reference/glossary.md); the [threat model](../../docs/src/design/threat-model.md); RFC 003, section 7.6.

| | |
|---|---|
| **Author** | The architect |
| **Date** | 2026-12-30 |
| **Depends on** | [RFC 002](../accepted/002-statements-and-the-record-format.md), accepted: this RFC changes no rule of the first format. [RFC 003](../proposed/003-reading-prikk.md), proposed: its way of reading a history and its measurements. The owner's decision on OQ-18. Its rule for a branch with a merge (its section 7.5), which is proposed with it. An answer of the Prikk project, if the owner asks for one (section 14). |
| **Decision records** | If its rule is accepted, it changes rule 5 of [ADR 0016](../../docs/src/adr/0016-a-record-names-its-own-keys.md). |

**Nothing here is built, and nothing that is built changes.**

**The first two versions of this RFC were not published.** A reviewer who did not write them read each, and found each time that the text claimed more than its rules gave. The published text changes the rules where a rule could mend that, and says plainly what no rule can mend. With that said, the architect does not recommend the rule for the next format today. Section 18 lists the changes.

## 1. In brief

- **The question.** In the first format any one key of a record can replace its `project` statement, and so change its keys. Can a record ask for the agreement of several keys?
- **What Prikk gives to build on.** The one thing that only the holder of a maintainer key can do is to seal a block. A seal covers everything in its block, whoever wrote it. And it is kept outside what a history fixes: it can reach a block at any later time, and a copy can lack it (measured).
- **A rule on that ground** is designed here. A `project` statement says how many agreements it needs. An agreement is a small statement of a kind of its own, **alone in its block**, which names one key and counts only where that key sealed that block. The change counts at the agreement that makes the number full.
- **What it gives.** One key alone can no longer replace the statement of a record that asks for more. After the theft of one key, the holders who still have enough keys can take it out.
- **What it cannot give,** because a seal has no time and covers what others wrote:
  - A holder who seals a block that is nothing but an agreement in their own name has agreed, whoever wrote the file.
  - An agreement that lies in the history under another key's seal waits for ever. If its key ever seals that old block, it counts at its old place, and the record can change backwards. **This can happen in a project's own repository, where the first format is safe from it.**
  - **A merge decides under which block a statement lies** (measured). An agreement that a holder sealed alone lies under the merge block once another holder has merged it into their line, and does not count there. One key in force can build such a line on purpose. It is a second continuation, and it holds every block of the others.
  - A format that is released keeps its rule for good. What Prikk may one day give would not reach the statements written before.
- **The architect's recommendation: do not decide on the rule yet.** It is a real gain against the theft of one key, and it brings a weakness into a project's own repository that the first format does not have there. Which weighs more depends on whether Prikk will one day give a key an act that a history fixes. The question to Prikk is written. Nothing waits for the decision until the build of the next format (section 14).

## 2. Problem and motivation

In the first format any one key in force can replace the `project` statement of a record (RFC 002, rule K-2). The owner accepted that for the first format, with its risk (OQ-16, RR-11). For a project with more than one maintainer two things are wrong with it:

- **Whoever steals one key holds the record.** They name keys of their own, and a reader cannot tell that from an honest change.
- **After a theft there is a race.** The thief and the honest holders can each replace the statement, and the first to do so wins.

RFC 002, section 13, examined the plain answer, several seals on the block of the change, and refused it: a seal can reach a block at any later time, and sealing a proposal is the same act as accepting any work. It concluded that a rule with several keys needs "an act of agreement that has a place in the history", and its section 14 sketched agreement as statements.

**This RFC finds that a statement alone is not that act.** A statement has a place in the history, and anyone can write it in anyone's name. What makes it a key's own is a seal, and a seal has no place. So the question of this RFC is narrower than its title: how much can a rule give that still rests on a seal?

## 3. What is true today

*Measured* means: run by the architect, on Linux, with throwaway keys, on the published Prikk 0.71.0 (M-1 to M-20) or 0.72.0 (from M-21 on). RFC 003, section 3, holds each result under its number.

| Fact | Known |
|---|---|
| The id of a block does not cover its seals, and no later block names them. A second key can seal a block that exists, at any later time: whoever stands at the block before accepts a proposal of the same patches and seals it, and it is the same block. That seal then travels with the history. | measured: M-31, M-32 |
| A seal by a key that a copy does not adopt is `unverifiable` there (M-33). A copy that already holds the block drops such a seal on import (M-34). A new copy keeps it, as `unverifiable`, beside the `sound` seal of a key that it adopts (M-47). | measured |
| A key that a copy has retired: its old seals are still `sound`, and no read gives its public key. | measured: M-7 |
| One block can hold several patches, listed in their order. The kind of a block (`Root`, `Normal`, `Merge`), its patches and their operations are part of what `log --paths` reports. | measured: M-12, M-17, M-38 |
| A patch id is a hash over what the patch holds. So a statement can name a statement of an earlier patch, and never one of its own patch or of a later one. | read: Prikk's data model |
| **Two holders can build the history in turn.** One seals a block; the other takes the branch, seals a block of their own on top, and the first takes that back. A reader with no key sees each block with the seal of the holder who made it. | measured: M-39 |
| **Two holders who build on the same block at once do not get one line by an import.** The branch of the other lands as a received branch. A merge then makes one block of the kind `Merge`, which the merging holder seals. In that holder's copy the listing of the branch puts every patch of the other side under that block, also where that side has several blocks, and leaves the blocks of that side out. | measured: M-40, M-41, M-42 |
| **After a merge two lines lead to the same newest block.** A holder of the side that was taken in, who then adopts the merge block, keeps a line through their own blocks, and so does every copy that takes the branch from that holder. A reader who followed one line does not get the other by an import: it lands as a received branch. | measured: M-43, M-44, M-50, M-51. Two details of M-43 are held back (RFC 003, section 3.8). |
| A block that the holder of the other side builds on the merge block is adopted by the holder who merged, and stands on that holder's line. A merge block names no side, and a merge with a conflict is refused. | measured: M-48, M-51, M-52. One kind of conflict was tried. |
| regn reads a line through a merge block only where the merge was made into that line, and stops on the other. | RFC 003, section 7.5, proposed |
| `show` gives the patches of a block that a copy holds and its listing leaves out. A second holder can seal a merge block that exists, by making the same merge. | measured: M-45, M-46 |
| regn refuses to read a branch that a copy received and did not adopt. So a holder cannot check a branch with regn before merging it. | RFC 003, section 6.3 |
| Prikk has no time: a history holds an order, and no date that anyone checked. | read: Prikk's trust and threat model |
| Prikk's data model defines an object for an attestation, and nothing makes one yet. | read: Prikk's data model |
| regn checks no signature itself, holds no key, and starts no command that reads a seed. | [ADR 0007](../../docs/src/adr/0007-regn-holds-no-key-and-signs-nothing.md), [ADR 0008](../../docs/src/adr/0008-prikk-through-its-command.md) |
| Every later format carries the envelope of RFC 002 and keeps two promises: no `project` statement counts without a seal, on its own block, by a key that was in force when that block began; and the keys of a record change, and a record ends, only through a `project` statement that names the record and the statement whose place it takes. | RFC 002, section 9, rule 4. Both promises wait for the owner (OQ-18). |
| The rules K-1 to K-6 of the first format are built in the crate `regn-model`. A successor is judged there at its own patch. | built |

## 4. Goals

1. One key alone cannot replace the `project` statement of a record that asks for more than one agreement.
2. Where the other holders still have as many keys as the statement asks for, no statement and no act on a file by one key keeps them from replacing it.
3. A change of keys can be read in the history as statements: what was proposed, and which keys are said to agree.
4. No ordinary act is an agreement: not sealing a block of work, not accepting a proposal with many files, not a merge.
5. An older regn never gives a wrong answer about the keys of a record that has moved on.
6. A record of the first format moves to this rule by one statement.
7. regn says exactly what the rule cannot give, where a holder will read it.

## 5. Non-goals

- **An act of a key that a history fixes.** Prikk has none, and regn makes none (section 13). Everything in section 10 that the rule cannot give follows from this.
- **More than one key for the project's ordinary acts.** Sealing a contribution and removing one stay the act of any one key in force.
- **A waiting time** ([ADR 0016](../../docs/src/adr/0016-a-record-names-its-own-keys.md)), **a way to end a record** (DQ-13), and **getting a record back when too many keys are lost.** The way out stays a new record, and telling readers.
- **Personal records.** Whether a person's record uses this rule is for the RFC on actors and keys.
- **Showing a holder what they are about to seal or to merge.** regn reads the sealed history of an adopted branch. Section 14 says why this may have to come first.
- **Who holds a key.** As everywhere in regn, a key is not a person.

## 6. What people and programs see

### 6.1 Statement files

A root of a record whose keys change by agreement:

```json
{
  "format": "regn-statement-v1",
  "kind": "project",
  "speaker": "34ec1bb63e9d0ed4a8e7e681f123483135b668ed1580fbdb7d8068db3749bf50",
  "name": "Example project",
  "maintainers": [
    "b9c7cca85e2f0b139b8312b570e4b554c091bd8f884956eb6f8f85d497010585",
    "144da0bc3b2e3d0a207b697ed322de9ed9f995a3b0b14c9d6028c78c86876590"
  ],
  "agreements_needed": "2"
}
```

An agreement, at `.regn/statements/agreement-00000000000000b1.json`:

```json
{
  "format": "regn-statement-v1",
  "kind": "agreement",
  "record": "6c1a43149b389338214f82cb6fe68f69b442832330c421e2dbc5fdbbfec10ac9/project-0000000000000001",
  "speaker": "34ec1bb63e9d0ed4a8e7e681f123483135b668ed1580fbdb7d8068db3749bf50",
  "agrees_to": "3f32bbc463ed092f448fce38f5306abf3fb8533818081323b46789a152c17968/project-0000000000000002",
  "agreeing_key": "144da0bc3b2e3d0a207b697ed322de9ed9f995a3b0b14c9d6028c78c86876590"
}
```

The maintainer keys and the ids are those of one run of the measurement of 2026-12-30 (RFC 003, section 3.8), which the architect keeps outside the repository. The speaker's key is the one of RFC 002's examples. The files of that run were stand-ins: no regn wrote them.

### 6.2 `regn write project`

One option more, required in this format: `--agreements-needed NUMBER`, from 1 to the number of `--maintainer` keys. regn prints what the number means, after the file's text:

| When | The sentence |
|---|---|
| always | "To replace this statement, NUMBER agreements are needed, each by another one of these N keys, and each by a statement of its own." |
| the number is 1, and there are more keys | "Any one of these keys can replace this statement alone. Whoever steals one of them holds the record." |
| the number is the number of keys, and there are more than one | "Every one of these keys must agree. If one of them is lost, this statement can never be replaced. If one is stolen, the others cannot take it out." |
| there is one key | "This record has one key. If it is lost, this statement can never be replaced. Whoever steals it holds the record." |
| the number is more than 1 and not more than half of the keys | "Two groups of holders that share no key can each replace this statement, each in a copy of their own." |

**For a successor,** `regn write project` reads no history and cannot tell which statement stands. So its sentence is true in both cases: "This is to replace the project statement of the record. It can count only if a key that the record names today seals its block. Where the statement that stands is of the first format, that seal is enough: the keys change with it, the record moves to this format, and nobody can take either back. Where it asks for agreements, this is a proposed change until they are given: seal it, and run `regn check`, which shows it with its id."

A regn that knows this format writes a successor in it. Which format it writes a root and the other kinds in is decided with the rest of this format (section 14).

### 6.3 `regn write agreement`

```text
regn write agreement --record RECORD_ID --speaker KEY --to STATEMENT_ID --agreeing-key KEY
```

`--to` is the id of the successor. `--agreeing-key` is the holder's own public MAINTAINER key: `prikk key public --role maintainer`. regn cannot check that it is theirs.

**This is the one writing that reads the history.** Nobody is to agree to what they cannot see. So `regn write agreement` first checks the record as `regn check` does, through the reading commands of RFC 003 and no others, and shows the successor whole, as its creating patch wrote it: its name, its line of text and its links, each beside what stands today; each key that it names, marked as *named today* or *new*; each key of today that it names no longer; and the number that it asks for.

It then prints the five parts of RFC 002, section 6.2, and these sentences before the last part:

- "This statement says that the holder of the maintainer key … agrees to replace the project statement of this record by the statement …."
- "It counts only where it is alone in its block: commit this file and nothing else, with nothing else waiting to be sealed, and seal. It counts only where this key seals that block. regn cannot see what else waits in this copy: run `regn check` after the seal."
- "Nobody can take it back. It stays an agreement for as long as the record is read, also when the change is given up."
- "It names your author key and this maintainer key together, in public."

**It writes only where the agreement can count.** It refuses, with exit code 1 and with nothing written, in each of these cases, and each has an id of its own in the reference: the record could not be judged; the statement that `--to` names is not a proposed change of the statement that stands; the project has not sealed the block of that successor; the successor is in a format that this regn does not know, so regn cannot show it, and a newer regn is needed; the key of `--agreeing-key` is not one that the statement which stands names; an agreement of that key to this successor already counts.

### 6.4 `regn check`

The part *Keys* of RFC 003, section 6.1, gains one line, and a proposed change is shown with its agreements:

```text
Keys      The record names 2 maintainer keys:
            b9c7cca85e2f0b139b8312b570e4b554c091bd8f884956eb6f8f85d497010585
            144da0bc3b2e3d0a207b697ed322de9ed9f995a3b0b14c9d6028c78c86876590
          To replace the project statement, 2 agreements are needed, each by another one of them.
          This copy adopts both, so Prikk checked their seals here.

  project: "Example project"
    id          3f32bbc463ed092f448fce38f5306abf3fb8533818081323b46789a152c17968/project-0000000000000002
    standing    a proposed change: 1 agreement counts, and 2 are needed
                It would replace the project statement. It does not count.
    agreed      key b9c7cca85e2f0b139b8312b570e4b554c091bd8f884956eb6f8f85d497010585
                  by 58caf83f5cf0f6ea291e45a6b865065913ce16e24840aac9b28b42cbac94a025/agreement-00000000000000a1
```

`regn show` gives the proposed change whole, as section 6.3 does, with the command that writes an agreement to it.

The fixed sentences that are new:

| Where | The sentence |
|---|---|
| A `project` statement of the first format stands. | "This statement is in the first format: the seal of any one of its keys replaces it." |
| An agreement that is alone in its block, and whose key has not sealed that block. | "This agreement names the key …. That key has not sealed the block that holds it, so the agreement does not count in this copy. It counts if that key seals that block, at any later time." |
| An agreement that is not alone in its block, or that lies under a merge. | "An agreement counts only where it is alone in its block. In the history of this copy it is not, so it does not count here. Whoever holds the key writes it again, alone, and seals it." |
| A proposed change, after another statement took the place that it would take. | "The statement that this one would replace no longer stands at the end of this history." And, where an agreement to it waits: "It can still count at its old place, by a later seal: see below." |
| A successor in a format that this regn does not know, with agreements enough. | "Enough keys agreed to a statement in a format that this regn does not know. From the next block on regn does not know the keys of this record. A newer regn can tell." |

**Under a heading of its own, "What a later seal can still change",** regn lists every agreement that waits for the seal of its key, and every successor that waits for the project's seal, each with the block and the key. It says for each whether the seals that are waited for would make a number full, and which other statements would then get another answer. **It is the part of the output that a holder must read after every change of keys** (section 10).

### 6.5 The report for programs

Its fields are written before the rule is accepted, as those of RFC 003 were, in the form of RFC 003, section 6.1. They must do what the list of the first version did not: tell the number of a statement of this format from the one seal of the first format; give every case of sections 7.3 and 7.4 an id of its own, and no fault id to what is no fault; and list everything that a later seal can still change.

## 7. Design

### 7.1 The `project` statement

In `regn-statement-v1` a `project` statement has one key more.

| Key | Value | |
|---|---|---|
| `agreements_needed` | One digit from `1` to `8`, as a text, and not more than the number of `maintainers`. | required, in a root and in a successor |

It says **how this statement is replaced:** by that many agreements, each of another one of its keys. A successor carries a number of its own, for the statement that will replace it in turn.

*Why a text:* the strict form has no numbers (RFC 002, section 7.3). *Why required:* a default would be a rule that the file does not show. *Why any number from 1 on:* a project with two maintainers may want either of them to be able to act, and every project chooses between the loss of a key and the theft of one. regn says what a number means when it is written (section 6.2).

With `1` the rule is not that of the first format: one key is enough, and it agrees by a statement.

### 7.2 Kind `agreement`

"The holder of this maintainer key agrees that the statement which I name takes the place of the project statement of this record."

| Key | Value | |
|---|---|---|
| the envelope | `format`, `kind`, `record`, `speaker`. Neither `replaces` nor `of`. | required |
| `agrees_to` | A statement id: the successor. | required |
| `agreeing_key` | The public MAINTAINER key that agrees: 64 lower-case hexadecimal digits. | required |

It holds no text that a person types.

**What it is, and what it is not.** The file says that a key agrees. Anyone can write that file. **What makes it the key's own is that key's seal on a block that holds nothing else.** So an agreement is as much the holder's act as the seal on that one block is, and no more. It is not proof that the holder wrote the file, and it says nothing of when the holder sealed. It is not an acceptance, and it judges no contribution.

**The speaker of an agreement** is shown and judged like any speaker, and does not decide whether the agreement counts.

**An agreement is never ended.** It cannot be withdrawn or replaced. An agreement that counts keeps counting for its successor at its place in the history, also when that change is given up (section 10).

### 7.3 The rules for the keys of a record

For statements of `regn-statement-v1`. K-1, K-3 and K-4 are those of RFC 002, unchanged: a root counts by the seal of one key that it names, whatever number it asks for; the keys in force at a block are those of the `project` statement that stood when that block began, at the root's block those of the root, and none before; a seal is the project's when a key in force made it.

| Rule | |
|---|---|
| K-2 | **A successor is judged at its own patch, as in the first format.** It names this record, and it replaces the `project` statement that stands at that patch; anything else does not count (K-5). The statement that stands then says how it is replaced (K-7). Where that statement is of the first format, the successor counts at its own patch by the seal of a key in force on its block, as RFC 002 says. Where it is of this format, the successor is **a proposed change**. It counts from the patch of the agreement that makes the number full, and only where a key in force sealed the successor's own block. Which statement stands changes at that patch, and the keys in force change at the next block. |
| K-5 | **A successor that does not count changes nothing.** One that replaces, at its own patch, a statement that stood and no longer stands is the fault `replaces-what-does-not-stand`, with the three answers of RFC 002. One that replaces a proposed change, or a statement that never stood, does not count: it is written again when the change has counted. **One that is written in an older format than the statement that it replaces does not count:** a record does not move back. A proposed change does not count from the patch at which another statement takes the place that it would take; that is no fault. |
| K-6 | As in RFC 002, and **for a proposed change as for a statement that counts:** its file is not deleted. Where the project sealed the deletion, the record has the fault `project-statement-deleted`; where it did not, the deletion waits; where that seal is not judged, the fault is not judged. |
| K-7 | **The statement that stands says what its replacement needs.** A statement of `regn-statement-v0`: the seal alone. A statement of `regn-statement-v1`: agreements that count (K-8), of as many different keys as its `agreements_needed` says. |
| K-8 | **An agreement counts** when all of this holds: it names this record; `agrees_to` names a successor that, at the agreement's own patch, is a proposed change of the `project` statement that stands; **the agreement is alone in its block**, which means that the block is of the kind `Normal` and holds one patch, and that patch does one thing, the creating of this file; `agreeing_key` is a key in force at that block; and that key sealed that block. **A key agrees to a successor once,** however many agreements name it. |
| K-9 | **Nothing that happens to a file afterwards changes the keys.** A proposed change and an agreement are what their creating patches wrote. An edit, a move or a deletion of either file changes neither whether it counts nor whether it counted. Each is a fault of the record, or none, by K-6 and by RFC 003, section 7.6. A fault in the file of a proposed change stays open while it is one: it is settled as that section says when the change has counted and is replaced, or when another statement has taken its place and the project deletes the file. |

**What follows from them.**

- **The seal on the successor's block is no agreement.** It makes the proposed change the project's, and it keeps the first promise of RFC 002. Whoever proposes agrees by a statement like everyone else.
- **A change of keys takes at least one block more than it needs agreements.** A successor and an agreement never share a block. One seal on one block can never carry a whole change.
- **An agreement that a line lists under a merge block counts for no key on that line,** whoever sealed the merge block, and no seal on that block makes it count. The same holds for an agreement that came into the history together with other files. So a merge is no agreement, and accepting a proposal of work is none. Which line regn reads through a merge: section 7.5.
- **In the block of an agreement nothing changes before it.** So the key that it names is in force there exactly when the statement that stands names it.
- **Two proposed changes of one statement** may lie side by side. The one whose number is full first counts.
- **There are no chains.** A successor of a proposed change does not count. That is the first format's own way of judging a successor, kept.

### 7.4 Three answers

**The seal of the key that an agreement names,** on the block that holds the agreement:

| In this copy | The seal of that key |
|---|---|
| One seal of the block has the outcome `sound`, and its key id leads to exactly this public key (RFC 003, section 7.5, step 3). | **Present.** |
| No seal is as above, and this copy adopts this key in a way that lets regn name its seals: with no `defect`, and under one key id (RFC 003, section 7.5, step 3). | **Absent** in this copy. The agreement waits. A copy that adopted the key only after it took the block may have dropped that seal (M-34): it takes the history again. |
| This copy does not adopt this key, or adopts it in a way that lets regn name none of its seals. Or the keys in force at this block are not known. | **Not judged.** A copy drops the seal of a key that it does not adopt, or holds it as one that it cannot check (M-33, M-34, M-47), so this copy cannot show whether the key sealed. regn names the key that the copy would have to adopt. |

*The second row is a proposal until one thing is measured:* that a copy which adopts a key reports every seal of that key which it holds as `sound` (section 12).

So a seal that nobody can check, set on a block by whoever passes a copy on, changes nothing in a copy that adopts the keys which the record names. Where regn does not know which `project` statement stands at the patch of an agreement, that agreement is *not judged* as well.

**The number.** For a proposed change of the statement that stands, where that statement needs *n* agreements: let *sure* be the number of different keys whose agreement counts, and *possible* the number of different keys whose agreement counts or is not judged. **regn walks the history forward, and does not come back:**

| The project's seal on the successor's block | At the first patch at which … | |
|---|---|---|
| present | *sure* reaches *n*, and *possible* did not reach it at an earlier patch | **It counts** from that patch. |
| present, or not judged | *possible* reaches *n*, and *sure* does not at the same patch | **Not judged** from that patch. |
| not judged | *sure* reaches *n* | **Not judged** from that patch. |
| absent | either | It waits for the project's seal on its own block, and changes nothing. |

**From the patch at which a successor is not judged,** regn does not know which `project` statement stands, and from the next block to the end of the history the keys in force are *not known*. Nothing later in that copy mends it: a second agreement is *not judged* too. This is the rule of the first format (RFC 003, section 7.6), kept, and it errs to the side that says less. **It is a state of a copy, and not of a record:** it begins only where a copy does not adopt a key that the record names, or where the keys in force were not known already by a rule of RFC 003. regn says which key. The copy adopts it and takes the history again, since the seals that it dropped do not come back by themselves.

### 7.5 Where an agreement lies

regn walks one line of blocks, and the block that holds an agreement is the block under which that line lists its creating patch.

**After a merge two lines lead to the same newest block** (measured, M-42 to M-59), **and regn reads one of them:** the line that the merge was made into (RFC 003, section 7.5, proposed). On that line the patches of the side that was taken in stand under the merge block. A copy that lists the other line gets no answer from regn. So where an agreement lies is one thing for every copy that regn can read and that ends at the same block: derived, on what RFC 003, section 7.5, says it rests on.

- **An agreement that a merge took in lies under the merge block, and does not count** (K-8). What must stay in every reading: no agreement counts by a seal on a merge block. That would be the seal of whoever merged, on a file that somebody else wrote.
- **Two holders who agree at the same moment** each build a block on the same block, and Prikk then needs a merge (M-40). The agreement of the holder whose block was taken in does not count. That holder writes it again, alone, in a block on the merge block, and seals it: the holder who merged adopts such a block, and it stands on the line that regn reads (M-51). Their own copy lists the other line, so they check in a new copy.
- **One key in force can do the same on purpose:** section 10, item 8.
- *A way that is not taken:* to judge an agreement by the block that first held it, wherever a line lists it. Section 13.

*Why not follow the side of a merge:* a block on the side has no place in the line, so "the keys in force at that block" would have no meaning.

### 7.6 The form, and the rules of a record

The refusals of RFC 002, section 7.11, hold for this format. New, or with a wider reach:

| What is wrong | Refusal id |
|---|---|
| `agreements_needed` is not a text of one digit from `1` to `8`, or is more than the number of `maintainers`. | `bad-agreements-needed` (new; after `bad-maintainers` in the order of the fields) |
| `agreements_needed` is absent from a `project` statement; `agrees_to` or `agreeing_key` is absent from an agreement. | `missing-key` |
| `agrees_to` is not a statement id. | `bad-statement-id` |
| `agreeing_key` is not 64 lower-case hexadecimal digits. | `bad-public-key` |
| An agreement holds `replaces` or `of`, or any key that this kind does not define. | `unknown-key` |
| A number where the text of `agreements_needed` must stand. | `not-a-text-value`, by the strict form |

In a file of `regn-statement-v0`, `agreements_needed` is `unknown-key` and the kind `agreement` is `unknown-kind`, as RFC 002 has it: nothing is added to a format.

**Rule R-5** of RFC 002 reaches `agrees_to`: it leads to a statement of the same record that the history created before, of the kind `project`, with the shape of a successor. An agreement that names a root, a statement of another kind, or an id that this record does not hold before it has the fault `names-no-statement-of-this-record`.

No fault id is new.

### 7.7 The crates

The rules are functions in `regn-model`, as K-1 to K-6 are. They gain one act, "an agreement was created", with its successor, its key, and whether it is alone in its block; a block gains its kind, and whether this copy adopts each key. `regn-record` reads the three new keys and the new kind.

## 8. Data, state and lifecycle

A change of keys with two agreements of three keys, in a history that the holders build in turn:

| Block | Sealed by | Holds | The record then |
|---|---|---|---|
| 1 | key A | The root: keys A, B, C; `agreements_needed` is `2`. | A, B and C are in force from this block. |
| 5 | key A | A successor: keys A, B, D. | A proposed change: no agreement yet. |
| 6 | key A | An agreement to it that names A, and nothing else. | 1 of the 2 that are needed. |
| 7 | key C | A contribution. | The contribution is acknowledged. The keys are as before. |
| 8 | key B | An agreement to it that names B, and nothing else. | **2: the successor stands** from this patch. |
| 9 | key D | A contribution. | A, B and D are in force from this block. A seal by C says nothing about the project any more. |

**Nothing in this table is final in the way that a statement is.** Each row is what a copy shows with the seals that it holds. Section 10 says what a seal that comes later, and a seal that a copy lacks, change.

## 9. Compatibility and migration

1. **`regn-statement-v1` is a new format** (RFC 002, section 9, rule 2). The first format is not added to, and its rules are judged as they are built. The envelope is unchanged.
2. **A record of the first format moves by one statement:** a successor in `regn-statement-v1`. It replaces a statement of the first format, so it counts as that format says, by the seal of one key in force, at once and for good (K-2). From then on its own number holds. **A record does not move back** (K-5).
3. **The first part of such a record stays as open as the first format is.** A proposal of that time that waits on an old block still counts by one old key (RR-12), and everything after it falls, the part in this format too.
4. **What a regn says that knows the first format only.** By RFC 002, section 9, rule 4: from the block after the first successor in the new format that the project sealed, the keys of the record are *not known*, and the person is told to take a newer regn. It gives no wrong answer.
5. **The two promises of RFC 002 are kept.** K-2 asks for a seal on the successor's own block by a key in force. The keys change through the successor and through nothing else: an agreement is a term on which a successor counts.
6. **A format with this rule needs a third promise,** and the owner decides it with the rule:

   > In every format, a successor counts only by taking the place of the `project` statement that stands at the successor's own patch, and **never on less than** the terms that the format of that statement sets. For a statement of `regn-statement-v0` those terms are a seal on the successor's block by a key in force. For a statement of `regn-statement-v1` they are that seal, and agreements of the kind and format of this RFC, of as many of its keys as it asks for. A successor is judged for good by the rules that its own format had when it was released, which never ask for less than those terms, and it is never written in an older format than the statement that it replaces. A later format may ask for more of a successor that is written in it. It never takes a statement in another format for one of these agreements.

   *Why it is needed.* Under the two promises alone, one key could make every regn stop judging the keys of a record, by sealing a `project` statement in a format that nobody knows. With the third, a regn of this format still counts the agreements:

   | A successor in a format that this regn does not know replaces | regn says |
   |---|---|
   | the statement that stands, of this format, and the terms are not met | **A proposed change.** It does not count, and the keys are known. |
   | the same, and the terms are met | **Not judged**, and the keys are *not known* from the next block: the later format may ask for more, and regn cannot read the keys that the successor names. |
   | the statement that stands, of the first format | As RFC 002, section 9, rule 4, says. |
   | a statement that does not stand at that patch | **It does not count.** Whether the record has a fault by it is *not judged*, and `regn check` ends with 1 as for everything that is not judged: a regn that knows the format can tell. |

   **What it costs, and each cost is for good:**
   - **Every later regn must go on writing agreements of this format,** for as long as a statement of this format stands in any record: the move to a later format needs them too.
   - **No later format can help a record that is stuck:** one whose holders lost too many keys, or one that asks for every key and had one stolen. Any way back would ask for less.
   - **A better ground does not reach back.** If Prikk one day fixes seals in a history, a later format can build on it for its own statements. A successor in this format of a statement in this format is judged by this RFC for good, and that is the successor that a thief writes.
   - **No later format has chains:** a successor of a statement that does not stand yet at the successor's own patch never counts, in any format.
7. **A format is still a trial until decision point 1** (RFC 002, section 9, rule 5). After it, the costs above bind.

## 10. Security and privacy

| Threat | What this RFC does |
|---|---|
| T-25: a key of a record stolen or lost | A statement that needs more than one agreement is not replaced by one key. Where the others still hold as many keys as it needs, they can name a stolen key no longer. A lost key is survived as long as enough keys are left. The limits are below. |
| T-22: the keys of a copy taken for the project's | Unchanged: K-4. An agreement counts by the seal of a key in force that the statement which stands names. A key that a copy adopts and the record does not name gives no agreement. |
| T-23: a statement moved into another record | An agreement names its record, and names its successor by an id that fixes the successor's text. |
| T-16: hostile input | Three keys and one kind more, each with a refusal for every wrong form. No text that a person types. |

**What the rules give.** On the line that a copy reads, a `project` statement of this format is replaced only where, for as many different keys as it needs, each of them named by that statement, a block of that line holds nothing but an agreement in that key's name and carries that key's seal. Whoever holds fewer of its keys cannot make such a block for a key that they do not hold: no statement in another format, no act on a file, no merge and no block of many files stands in for one. What is left to them is what items 1 and 2 say: a block that the holder of the missing key sealed, or will seal.

And no statement does more than that: none ends an agreement or closes a proposed change, and no act on a file changes the keys. A seal that nobody can check changes nothing in a copy that adopts the record's keys. **A block that one key adds can do more:** items 5 and 8.

**What they do not give.** Each of these is said in the reference and by the command, where it applies.

1. **A seal has no time, so a change can count backwards, also in a project's own repository.** A block that holds an agreement can carry the seal of another key than the one that the agreement names: whoever holds one key in force can write such a file in anybody's name and seal it, and a holder can seal a colleague's agreement in good faith. That agreement waits, for as long as the history is read. If its key ever seals that old block, it counts at its old place. Where the number is then full, the successor stands from there on, backwards: every later change of keys falls, and so does every acknowledgement since by a key that the successor does not name.
   - **The true measure.** A proposed change keeps every agreement that counted, for ever, also when the holders give it up. What it then lacks is the number, less those. **So one key can be enough.** Two of three keys are needed. B agrees to a change, and it counts. A's agreement to it lies in a block that C sealed, and waits. The holders give that change up, and B and C take A out by another. A then seals the old block: the first change stands from there, and A is back. A held one key, and B cannot take the agreement back.
   - **The first format does not have this in a project's own repository:** there RR-12 needs a block that no key in force sealed, and such a repository holds none.
   - *What regn does:* the heading "What a later seal can still change" (section 6.4).
   - *What holders do:* never seal a block that holds an agreement in another key's name. Know before agreeing that an agreement stays: a change that has agreements is never given up safely while a key exists that could fill its number. Destroy a key that the record gave up: a key that does not exist cannot seal. After a theft, replace also the keys that a waiting agreement names.
   - *What would end it:* an act of a key that a history fixes. Section 13 weighs the two ways to one.
2. **A holder who seals a block that is nothing but an agreement in their own name has agreed,** whoever wrote the file: a Prikk proposal of one file, which the holder accepts and seals unread. The proposed change itself then lies in the history already, where `regn check` shows it. It takes as many such seals as the number, less the keys that whoever wrote the files holds: with two of three and one stolen key, one.
3. **A copy can lack a seal, and then shows the keys of before.** Whoever passes a copy on can leave the seal of one agreement out. The reader then sees the whole history with the old keys in force, a key among them that the project took out. The first format has the same weakness at one block for each change; here there are as many seals to leave out as agreements. Every answer of regn is about one copy (RFC 003, section 7.6).
4. **A record can get stuck.** Where the holders lost too many keys, or where every key must agree and one is stolen, the statement can never be replaced. By the third promise no later format changes that.
5. **One key in force still speaks for the project** in every act but this one. It can seal a contribution and remove one. It can give the record a fault. It can add blocks that the others do not want, a rollback of Prikk among them, after which regn judges nothing of that line (RFC 003, section 3.7). The others then go on from the block before, and that is a second continuation.
6. **Two continuations are two views,** as in ADR 0016. Where the number is more than half of the keys, two continuations that each replaced the statement share a key whose seal is on an agreement in each. Whether its holder agreed twice is items 1 and 2.
7. **An agreement ties two keys together in public:** its speaker's AUTHOR key and the one MAINTAINER key that it names, which in the honest case are one person's. The `project` statement names a list and singles nobody out. `regn write agreement` says so.
8. **One key in force can take an agreement off a line by a merge** (measured: M-42 to M-44). C seals the last agreement of a change, alone, in a block on the newest block W. A thief with a key that this change takes out still stands at W, builds a block of their own on W, and merges C's branch. On the thief's line the agreement lies under the merge block and does not count: the old statement stands there, and the thief's key is in force, in a history that holds every block of the others. That line is the one that the merge was made into, so regn reads it. If C agrees again on it, the thief can build a block first and merge again (derived from M-40 to M-42).
   - *What it is:* a second continuation (item 6), which holds every block of the others. The others' own line, without that merge, stands as it was in every copy that did not adopt that merge, and on it the change counts.
   - *What it reaches:* whoever takes the history from the thief's copy, new or from the block before both sides. A reader who followed the others' line to its newest block does not get the thief's line by an import: it lands as a received branch (M-44), and regn refuses to read a received branch (RFC 003, section 6.3).
   - *What holders do:* go on with their own line, and take no branch from the holder of a key that the change takes out; where they must look at one, they adopt it in a copy of the folder only (RFC 003, section 11). A holder's copy that did adopt such a merge lists a line that regn does not read (M-43), and regn says so. *What readers do:* take a record from the project's own repository.
   - The first format stands on the same ground, and fares worse on it: there the thief's own successor counts on such a line by one seal.
   - No rule mends it: which line is the project's is not written in a history (ADR 0016).

**The change to the threat model,** if the rule is accepted: T-25 gains a control, C-25c. RR-11 then holds for every statement of the first format, and for a statement of this one that needs one agreement. RR-12 is written anew with item 1, and no longer says that it needs a block which no key in force sealed. **The ground of item 8 is the first format's too, whatever is decided here:** the threat model has it as RR-13.

## 11. Operation

Nothing for an operator of a host. For the holders of a record's keys, in the guide and in the reference:

- **Choose the number** with section 6.2 in view. Two of three survives the loss of one key, or the theft of one, and not both.
- **Write your own agreement, alone, and seal it yourself.** Accept from nobody a Prikk proposal that holds a file of the kind `agreement`, and seal no block that holds one in another key's name.
- **Keep the history of the record in one line.** Take its newest state before you agree, so that no merge is needed. After a merge, the holder whose agreement was taken in agrees again on the merge block, and checks in a new copy (section 7.5). A record kept apart from code (RFC 002, section 7.1) makes this easy.
- **Let every copy that judges the record adopt every key that the record has named, and no other.** A key that a copy retires leaves its old seals without a name (M-7).
- **After every change of keys, read "What a later seal can still change".** Destroy a key that the record gave up.

## 12. Tests and checks

**Prepared sequences for the rules,** in the way of RFC 002, section 12: each is a history as values, with every answer written out, and each names the planted fault that it must catch.

| A sequence | Must give | Planted fault that it catches |
|---|---|---|
| Two of three: a successor; two agreements in two later blocks, each alone and sealed by its key; then a block sealed by a key that only the successor names, and one sealed by a key that only the old statement names. | It counts from the patch of the second agreement, and not from the first. The first of the two later seals is the project's, the second is not. | The number is taken as full one agreement early. The keys do not change at the next block. |
| The same key agrees twice. | One. | Agreements are counted, and not keys. |
| The successor's block carries the seals of two keys in force, and there is no agreement. | None. | A seal on the successor's block is taken for an agreement. |
| A number of `1`, and no agreement. | A proposed change. | The rule of the first format is used for a statement of this one. |
| A successor, an agreement of key A and an agreement of key B as three patches of one block that carries both seals. | No agreement counts, with those seals or with any. | The rule "alone in its block" is dropped. |
| An agreement alone in a block of the kind `Merge` that its key sealed. An agreement in a patch that also creates another file. | Neither ever counts. | The kind of the block, or the operations of the patch, are not asked. |
| An agreement that names a key which the statement that stands does not name. | It does not count. | The key is not held against the statement. |
| An agreement alone in a block that another key in force sealed. Then the same history with the seal of its key on that block, where a later successor of the old statement had counted since, in a block sealed by a key that both successors name. | It waits. Then it counts at its old place, the earlier successor stands from there, and the later one has the fault `replaces-what-does-not-stand`. | The agreement counts by the project's seal. (The second half holds item 1 of section 10 in a test, so that nobody takes it for a defect.) |
| The seal of the agreeing key in a copy that adopts the key, on a block with a seal that cannot be checked. | Absent: the agreement waits, and the keys stay known. | A seal that cannot be checked makes the keys not known. |
| The same in a copy that does not adopt the key, where the agreement would make the number full; then a later agreement of the same key that would count. | Not judged from the first; the keys are not known from the next block to the end; the later agreement is not judged. | Not judged is taken for absent. The walk comes back. |
| The number is full, and the project's seal on the successor's block is absent; then not judged. | It waits; then not judged. | The seal on the successor's block is not asked for. |
| Two proposed changes of one statement; one becomes full. Then an agreement to the other. | The other does not count from that patch, with no fault; the later agreement does not count. | A fault is given. The second change counts as well. |
| A proposed change, 1 of 2; another successor of the same statement becomes full; then a third successor of the old statement, in a block that the project sealed. | The fault `replaces-what-does-not-stand` for the third, and none for the first. | The fault is given to a proposed change whose place was taken, or kept from a late successor. |
| A successor of a proposed change; the proposed change then counts. | The second does not count, then or later. | A chain is followed. |
| A statement of the first format, replaced by a successor of this one with one seal. Then a successor of that one. Then a successor in the first format. | The first counts at its own patch, with no agreement. The second needs its number. The third does not count. | Agreements are asked of a statement of the first format. A record moves back. |
| A root of this format that needs 2 agreements, in a block that one of its keys sealed. | It counts (K-1). | Agreements are asked of a root. |
| An agreement that names another record, and a successor of this one. | It is a statement of the other record, and counts for nothing here. | The record of an agreement is not asked. |
| An agreement that names a root, a contribution, an id that the record does not hold. | The fault `names-no-statement-of-this-record`. | R-5 does not reach `agrees_to`. |
| A successor in a format that is not known: replacing a statement of this format, with too few agreements, and with enough; replacing a statement that does not stand; replacing a statement of the first format. | A proposed change, with the keys known. Not judged, with the keys not known from the next block. It does not count, and the fault is not judged. As RFC 002, rule 4. | The first is not judged at once. The second counts. The third gets no word on the fault. |
| A statement of the kind `agreement` in a format that is not known. | It counts for nothing. | The third promise is broken. |
| The file of a proposed change is deleted, edited, moved, in a block that the project sealed; then the number becomes full. The file of an agreement likewise: before it counted, after it counted, and while it waits for its key's seal, which then comes. | The change counts in each case. The record has the fault that K-6 or RFC 003 gives. | An act on a file changes the keys. |

**Prepared repositories, in the tests of reading Prikk** (RFC 003): a history with a merge whose other side holds an agreement, read in the copy of the holder who merged, with the agreement under the merge block; and the reading of a block's kind, of the number of its patches and of their operations. That the side of a merge is not read cannot be shown on a history as values.

**Prepared files** for the form: each refusal of section 7.6 has a file that must get it. **The envelope:** the test of RFC 002, section 12, with files of this format against a reader of the first format only. **The commands:** `regn write agreement` refuses in each case of section 6.3 and leaves no file, and starts no command of Prikk that is not a reading command of RFC 003 (requirement SEC-1, with a planted call).

**To be measured before the rule is accepted:** whether a copy that adopts a key ever reports a seal of that key as anything but `sound` (section 7.4 rests on it); and M-38 to M-59 again on the lowest Prikk of the release (RFC 003, V-9). The prepared repositories of RFC 003, section 12, hold a merge in each kind of copy.

## 13. Alternatives considered

| Alternative | Why not, or what it would take |
|---|---|
| **An act of a key that a history fixes: Prikk's.** A maintainer key's signed word as an object of the history, or a history that fixes which seals a block had when the next block was built. | It would end items 1 and 2 of section 10, and most of section 7.4. Prikk does not have it. Its data model defines an attestation and makes none yet. **Whether it will is the question that section 14 puts first.** |
| **The same act, made by regn:** a signature of the maintainer key inside the agreement's text, which regn checks. | It would end the same items without a change to Prikk's history. regn would check signatures itself, with cryptography of its own beside Prikk's, and holders would need a tool that signs a text with a key which Prikk keeps for seals: regn may not read that key (requirement SEC-1). So this way, too, needs something from Prikk, and a more dangerous thing: a seal key that signs other texts. |
| **One key, also in the next format.** | No rule, no new kind, no promise, and no weakness in a project's own repository. Whoever steals one key holds the record. It is what stays if the rule is not accepted. |
| **Several seals on the block of the change.** | RFC 002, section 13. The rule of this RFC is close to it, and differs in three things: each key must seal a block of its own; that block holds nothing but the agreement; and the agreement names the key. What RFC 002 held against that alternative still holds here for an agreement that waits. |
| **The seal on the successor's block is the first agreement.** The sketch in RFC 002, section 14. | A block can carry the seals of several keys; either each agrees, or regn must choose one. And accepting a proposal that holds a successor would be an agreement. |
| **An agreement that may stand in a block with other patches,** as the first version of this RFC had it. | A merge, or one seal on a proposal with many files, would then agree for the holder. |
| **An agreement counts only where no other key in force sealed its block.** It would make a waiting agreement worthless. | Any one holder could then undo a change that counted, by sealing the block of an agreement. And a copy can lack a seal. |
| **An agreement can be taken back, or a proposed change can be closed by a statement.** | Each is one more act whose effect hangs on a seal: the agreement at its old place would come first. It would look like safety and give none. |
| **The newest full change wins, and not the first.** | Whoever holds enough keys that the record gave up could then replace the keys of today with new files at the end of the history. The rule of this RFC at least needs, on the line that a copy reads, files that lie before the change which they overturn. |
| **An agreement is judged by the block that first held it,** wherever a line lists it. | It would keep an agreement that its holder sealed alone when another key merges it (section 10, item 8). regn would have to find that block beside the line: `show` reads a block (M-45), and no command says which block first held a patch, or what kind it is. And its place in the order would still be the merge block, which the merging key chooses. It would mend one line of a second continuation, and not that there are two. |
| **A number that must be more than half; a number left out means one; agreement for every act; a waiting time in blocks.** | It forbids "either of two"; a rule that the file does not show; a meeting for every contribution; ADR 0016. |
| **Following the side of a merge.** | Section 7.5. |
| **Other names:** `approval`, `confirmation` for the kind; `maintainer` and `keys_for_a_change` for the keys, as the first version had them. | The first two read as a judgement of a contribution. `maintainer` reads as a person, and differs from `maintainers` by one letter. `keys_for_a_change` reads as a list of keys. |

## 14. Risks and open questions

**The decision that this RFC puts to the owner** has three answers. (a) cannot be given yet, and neither (a) nor (c) is asked for today. **What the owner is asked today is one thing:** whether to convey the question of (b) to the Prikk project.

| | What it means | The architect |
|---|---|---|
| **(a) Accept the rule for the next format.** | It can be given only when every row "before acceptance" below is done, and RFC 003 is accepted with its rule for a merge. It commits to: the gain of section 10, from the release of that format; the limits of section 10, items 1 to 8, in every statement of that format, for good from decision point 1 (until then a format is a trial); the third promise and its four costs; and, before that release, work so that regn shows a holder what a seal or a merge would bring into the record. | Not recommended today. |
| **(b) Decide later, and ask the Prikk project meanwhile.** | The owner conveys one question, which is drafted: can a key one day make an act that a history fixes? A yes is a design that Prikk has accepted for a release; an intention is not one. **If yes:** the next format goes out with one key, as under (c), and agreement is designed anew on that ground, in an RFC of its own, for a format after the next. **If no,** or with no answer when the build of the next format starts: (a) or (c), in the knowledge that the ground stays. Until then nothing is lost: no format with a rule for agreement exists, and no release waits for one. | **Recommended.** |
| **(c) Keep one key in the next format.** | The first format's rule and its risk (RR-11), for longer. A project's own repository stays safe from a later seal. It closes nothing: no third promise is given, a later format can still bring agreement, and a record would move to it by one seal. | The choice if Prikk says no, and the limits of section 10 weigh more than the theft of one key. |

The next format has one key if Prikk says yes, and under (c).

Other open points:

| | Who decides | By |
|---|---|---|
| **The third promise** (section 9, item 6), with its four costs. It is needed only with (a). | The owner ([OQ-18](../../docs/src/project/open-questions.md)) | With (a) |
| **Whether regn must first show a holder what a seal or a merge would bring into the record.** With this rule one seal can hand a record over, and regn refuses to read a received branch. The architect leans to yes: before a release with this rule. | The architect, with the owner's word on the order | With (a) |
| Whether an agreement that waits, and whose seal would make a number full, makes `regn check` end with 1. The architect leans to yes: such a record is one seal from changing hands. Nothing could ever clear it. | The architect | Before acceptance |
| The fields of the report for programs (section 6.5), and the rows that the tables of RFC 003, section 7.6, gain (K-6, K-9). | The architect | Before acceptance |
| The measurements of section 12. | The architect | Before acceptance |
| The names `agreement`, `agrees_to`, `agreeing_key` and `agreements_needed`. Beside a contribution, *agreement* can be taken for a contributor agreement; the glossary gets a row that says what it is not. | The architect | Before acceptance |
| Whether a project may choose any number, from 1 on (section 7.1). | The architect; the owner may overrule | With (a) |
| Which format a regn that knows two writes a root and the other kinds in. | The architect | The RFC on actors and keys |
| Whether a personal record uses this rule. | The architect | The RFC on actors and keys |

## 15. Acceptance criteria

If the owner accepts the rule:

1. Every prepared sequence of section 12 gives its answers, and each was seen to fail on its planted fault. The prepared repositories are read as that section says.
2. Every prepared file of this format is accepted or gets exactly its refusal id, and the set of the first format still passes unchanged.
3. `regn write project` asks for the number and prints the sentences of section 6.2. `regn write agreement` behaves as section 6.3 says.
4. `regn check` shows a proposed change with its agreements, and lists what a later seal can still change.
5. A record of the first format was moved by one successor, in a test and in regn's own record, and both versions of regn said of it what section 9 says.
6. The reference page of the record format and the glossary say what an agreement is and is not, and what the rules do not give, in the words of section 10. The threat model is changed as section 10 says.
7. `Cargo.lock` still holds only the workspace's own crates.

## 16. Boundaries of the implementation

**The builder decides:** the internal types; the wording of sentences that this RFC does not fix, within the glossary and with the architect's review of each; the layout of the prepared files.

**Not the builder's to decide:** any rule of section 7; the three promises; a refusal id; the names of the kind, of its keys and of the options; the fields of the report; what section 10 says the rules do not give.

## 17. Release

None is proposed. If the owner accepts the rule, it belongs to the format that follows the first, which the roadmap places in 0.4.0, and the changelog of that release says in plain words what section 10 says.

## 18. History of this RFC

| Date | Change |
|---|---|
| 2026-12-30 | A first version, not published. It followed the owner's decision of the same day on OQ-16 and a measurement of the same day (RFC 003, section 3.8). It let an agreement stand in a block with other patches, and recommended the rule for 0.4.0. |
| 2026-12-30 | **The second version, after a reading by a reviewer who did not write the first** (outcome: design revision required, with two blocking findings). *Rules:* an agreement counts only alone in its block, so that neither a merge nor a proposal of many files is an agreement; a successor is judged at its own patch, as in the first format, so there are no chains; a record does not move back to an older format; the seal of an agreeing key is *not judged* only in a copy that does not adopt that key, so that a seal which nobody can check does not make the keys unknown; the walk goes forward only; the file of a proposed change is held like that of a statement that counts. *Claims:* the true measure of what a later seal can do, with the case of one key; that this can happen in a project's own repository; what a seal that is left out shows; the three costs of the third promise. *Words:* `agreeing_key` and `agreements_needed`; the sentences that said "never" where a later seal can. *The recommendation:* no longer to accept the rule for 0.4.0, and to decide when Prikk has answered. The fields of the report are left to be written before acceptance. |
| 2026-12-30 | **The third version, after a second reading by the same reviewer** (outcome: revision required, with one blocking finding) **and a second measurement** (RFC 003, section 3.8, M-42 to M-47). *The finding:* one key in force can take an agreement of the others off a line by a merge. The measurement confirmed it and found more: the line that a listing gives belongs to a copy, so that two copies with the same newest block can list one agreement under two blocks. *This version:* says so (sections 1, 7.5 and 10, item 8); names the reading of a merge as not designed, in this RFC and in RFC 003; no longer calls the rule the best one; says *not judged* for the seal of an agreeing key in every copy that does not adopt that key; was read a third time (approved on conditions, which are written); lets the third promise name the successor's own patch, with a fourth cost; and says for each of the three answers of section 14 what it commits the owner to, and that (a) cannot be given yet. |
| 2026-12-30 | **After RFC 003 gained its rule for a branch with a merge** (its section 7.5; a third measurement, M-48 to M-59): section 7.5 no longer calls the reading of a merge open. regn reads the line that a merge was made into, so where an agreement lies is one thing for every copy that regn can read (derived). Section 10, item 8, says what one key's merge is, a second continuation that holds every block of the others, and what holders do. No rule of section 7 changes. |
