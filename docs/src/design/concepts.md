# Concepts

| | |
|---|---|
| **Document** | The model of regn, in plain words: what a statement is, who says it, what was checked, and who a person is to regn. |
| **Status** | **Proposed** by the architect on 2026-12-28, and revised the same day: a review showed that the first draft took the speaker of a statement from Prikk's report of who signed, and that this report cannot carry it. Section 3 says what was **measured** on the published Prikk 0.71.0 and what was **read** in Prikk's reference. What is still to be validated is listed in section 14. |
| **Basis** | The [charter](../project/charter.md). The Prikk reference pages on its data model, its trust model and its JSON output. Planeter's read API. |
| **Not** | A file format (that is RFC 002) or a user interface. The examples here show meaning, not final wording. |

The terms are defined in the [glossary](../reference/glossary.md). This page uses them exactly.

## 1. In brief

1. Everything regn stores and shows is a **statement**: one thing that one **speaker** says about a **subject**.
2. A signed statement lives in a **record**: statements in a Prikk repository that its owner holds. A project keeps a *project record*. A person may keep a *personal record*.
3. **regn concludes nothing that the signed text does not itself say.** A statement names the key of its speaker, and every statement but the first of a record names the record that it belongs to. That first statement, the **root**, names the keys that speak for the record.
4. **Prikk's signatures are checked against those names.** A speaker counts when Prikk reports a signature by exactly the key that the statement names. A seal counts as the project's when the record names the key that sealed.
5. A project **acknowledges** a contribution by sealing a statement about it into its record. Prikk's two key roles carry the two acts: an AUTHOR key signs what is said, and a MAINTAINER key seals it into the record.
6. For each statement regn shows its **bases**: the checks that were made. Each basis says what it means and what it does not mean. regn never makes a statement stronger than its bases.
7. A person is an **actor**, not a key and not an account. Only the person can attach their name to a key or to a statement about them.
8. A **host** follows records and shows them. It signs nothing. What it adds is its own word about what it saw, and what each person chose to show.

## 2. Statements

A statement has three parts.

| Part | What it is | Where it comes from |
|---|---|---|
| **Speaker** | Who says it. | For a signed statement: the public key that the statement names as its speaker, **and** Prikk's report of a signature by exactly that key on the patch that created the statement. For an observation: the host or forge that made it. |
| **Subject** | Whom or what it is about. | A field of the statement: the speaker, a key, an actor, a project, or another statement. |
| **Content** | What is said. | The fields of the statement, by its kind. |

**A name in the text is not enough, and a signature is not enough.** It takes both.

| If regn took the speaker from | Then |
|---|---|
| the name in the text alone | anyone could write a statement in somebody else's name. |
| the signature alone | anyone who passes a copy on could become the speaker of somebody else's statement. |
| the name in the text, and a signature by exactly that key | the holder of the named key signed this text. |

The second row needs a reason, because it is not obvious. **Prikk keeps a signature beside the patch.** The signature is not part of what identifies the patch, and the seal does not cover it. Prikk's reference says so, and says what follows: whoever passes a copy on can put another signature in the place of the first, or add one, and the copy still verifies. So Prikk's report "this key signed the patch" cannot say whose statement it is. The text can: the text is what the patch id fixes, and what the seal covers. regn takes the speaker from the text and asks Prikk one question only: *is there a sound signature by exactly this key?*

The first version of the model has these **kinds of statement**. RFC 002 defines the fields of *project*, *contribution* and *withdrawal*; the RFC on actors and keys defines the rest.

| Kind of statement | Says | Typical speaker |
|---|---|---|
| **project** | "This is the record of a project with this name, and these maintainer keys speak for it." The first one is the **root** of a project record. | A maintainer. |
| **contribution** | The subject did work for a project: which kind of work, about what, in what period, with what pointers to evidence. | A maintainer, or the contributor. |
| **actor** | "This is the record of an actor of this sort, and these keys speak for it": a person, a group or an automated agent. It is the root of a personal record. | The actor. |
| **binding** | "This key is mine." | The actor, and the key. |
| **acceptance** | "The statement that I name may be shown with me." | The subject of that statement. |
| **withdrawal** | "The earlier statement that I name no longer stands." | The speaker of the earlier statement, or its subject. |

A **replacement** is not a kind of statement of its own. It is a statement of the same kind as an earlier one, which names the one that it replaces: "This takes the place of the earlier statement that I name."

Later kinds of statement, each with its own RFC: **dispute** ("I, the subject, say this is wrong"), **endorsement** ("I support this statement"), **need** and **offer**.

**A statement in a project's record can end in three ways.**

| End | Whose act | How |
|---|---|---|
| **withdrawn** | Its speaker's, or its subject's. | A withdrawal that names it, signed by the speaker's key, or by the key that it names as its subject. In the first format a withdrawal ends a contribution and nothing else: a *project* statement is ended only by a replacement. |
| **replaced** | Its speaker's. For a *project* statement, the project's. | A statement of the same kind that names it. For a contribution it is signed by the same key. For a *project* statement it is sealed by a key that the record names, whoever its speaker is. |
| **removed** | The project's. | A patch deletes the statement's file, in a block that a key of the record sealed. The project ends its acknowledgement; it does not put words into anyone's mouth. |

Three rules hold for every signed statement:

- **A statement is written once.** It is one file that one patch creates. What it says is what that patch wrote. A later patch that edits or moves the file does not change the statement: where a key of the record sealed that patch's block, regn reports a fault of the record. A later patch that deletes the file of a contribution is a *removal* when a key of the record sealed its block, and one that so deletes the file of a *project* statement is a fault. **What no key of the record sealed is a proposal that waits:** it changes nothing, and it is no fault.
- **A statement is cited by the patch that created it, and by its file's name.** Together they are the **statement id**. Prikk's patch ids are the same in every repository that holds the patch, so a citation holds wherever the record is copied.
- **A statement belongs to one record.** It names the record's root, unless it is that root. It counts in that record, and in no other, wherever its patch is copied.

## 3. Records, roots and the two acts of Prikk

A **record** is the set of statements in one Prikk repository that name one root. The **root** is the record's first statement. It names the keys that speak for the record, and its statement id is the **record id**.

**Why the record names its own keys.** Prikk gives a repository no identity, and each copy of a repository decides for itself which maintainer keys it adopts. A contributor's own working copy adopts the contributor's own maintainer key beside the project's, and seals with it. So "a key that this copy adopts" is not "a key of the project", and regn does not treat it as one. The root says which keys are the project's. The record id fixes the root's text: no other text can stand behind the same id. So whoever holds the right record id holds the right keys.

Prikk has two key roles, and they answer two different questions. In Prikk's own words: *who wrote this content*, and *who decided it should become history*. regn uses them as they are, and checks each against a name in the signed text.

| Act | Prikk | Meaning in a record |
|---|---|---|
| **Saying** | An AUTHOR key signs the patch that creates the statement file. | If it is the key that the statement names, that key is the speaker. |
| **Sealing** | A MAINTAINER key signs the block which holds the patch. | If the record names that key, the project took the statement into its record. |

In a **project record**, sealing by a key that the record names is the project's act. So a contribution statement that such a key sealed is an **acknowledgement**, whoever wrote it:

- A contributor writes a statement about their own work and proposes it. A maintainer seals it. The contributor's key is the speaker, and the project has acknowledged it. One object carries both signatures, each in its own role.
- A maintainer writes a statement about someone else's work, signs it and seals it. The maintainer's key is the speaker, and the project has acknowledged it.

**The keys of a record change by the record's own word.** A later *project* statement that replaces the current one names the keys from then on. It counts only if a key that the record named until then sealed it.

In a **personal record**, the owner seals their own statements. The seal adds nothing to what the statement says; it keeps the record in order.

**What was measured.** On 2026-12-28, on the published Prikk 0.71.0, with throwaway keys. Every read that a result below rests on was started as regn would start it: with an empty home, so that no key could be found.

| Question | Result |
|---|---|
| For the patch that created a statement file, does Prikk's `show` report a signature with its full public key, so that regn can compare it with the key that the statement names? | Yes. |
| After a contributor proposed a statement and a maintainer sealed it, is the contributor's signature still on the patch, and is the block sealed by the project's key? | Yes, by the route Prikk documents as "an author proposes, the receiving maintainer seals". |
| In the contributor's own copy, before the project sealed anything: which key sealed the block? | **The contributor's own maintainer key, which that copy adopts.** Later the block carries both seals, and one of Prikk's fields names only the contributor's. |
| Can a copy that holds no signing key at all, such as a host would keep, read the same signatures, seals and paths? | Yes. `verify` passed, and the copy refused to seal. |
| Is a later edit, move or deletion of a statement file visible? | Yes: as an `edit-text`, a `rename-path` or a `delete-node` operation on that path, with the patch that made it. |
| Does the same statement text, committed by another person, give the same patch? | No. It gives another patch id. |

**What was read, and not measured.** Prikk's reference states that signatures are outside an object's id, that a patch signed again by another key "verifies perfectly", and that its report names one signer where a patch has several. A patch with a replaced or a second signature could not be made with Prikk's own commands. **On 2026-12-29 a test tool made both, on Prikk 0.72.0, and they were measured:** Prikk's report names the new signer, the rule above gives *not judged* in every case, and no statement got a speaker that its text does not name. RFC 003, section 3.5, has the results.

RFC 003 holds the commands and the full results, and lists what was not measured. The RFCs are in the repository's `rfcs/` folder, and `rfcs/README.md` is their index.

## 4. Bases: what was checked

A **basis** is one check, made by a named party. regn has a fixed, small set of them. Each has a sentence for what it means and a sentence for what it does not mean. **The RFC that builds a basis fixes its two sentences, and from then on every page and every report uses them unchanged.**

| Basis | It means | It does not mean | Its sentences |
|---|---|---|---|
| **signed** | The text names the public key K as its speaker. Prikk reported a `sound` signature by exactly K on the patch that created the statement. | That K belongs to any person. That the statement is true. When it was signed. | "The statement names this key, and Prikk reports its signature on the patch that created the statement. This does not say who holds the key." |
| **sealed** | The record names M as a key of the project at this point of its history. Prikk reported a `sound` seal by exactly M on the block that holds the patch. | That the holder of M checked what the statement says. Who holds M. | "The record names this key as the project's, and Prikk reports its seal. This does not say that its holder checked what the statement says." |
| **record as told** | Somebody said that R is the record to read: the reader who typed it, the operator of a host, the person who registered it. Where nobody did, regn says that it is the record found in this copy. | That regn checked whose record R is. | "regn cannot tell whether this is the record of the project you mean. Compare its id with the one that the project publishes." It follows the id and the words for who gave it, such as "It is the only record on this branch." |
| **bound** | Actor A's record names key K, and K signed that naming. | Legal identity. That A is one human being. | First wording: "Actor A and key K named each other." |
| **accepted** | The subject let the statement be shown with them, by a key bound to them or by their account at this host. | That the subject agrees with every word. | First wording: "The subject accepted this." |
| **observed** | Host H's or forge F's own word about what it saw. | That the thing happened then. That anyone signed it. | First wording: "Host H first saw this on a date." "Forge F reports this." |
| **said** | Text that an actor chose to show: a name, a description. | That anyone checked it. | First wording: "A says this about themself." |

The sentences of *signed*, *sealed* and *record as told* are those of RFC 003, which builds these bases. The others are first wordings; the RFC that builds each fixes them.

Four rules govern bases:

- **No upgrade.** A label that regn derives may be only as strong as every basis under it. A basis is *present*, *absent* or *not judged*. Where a check did not run, failed, or returned something that regn does not know, the basis is *not judged*, and regn says so. It is *absent* only where regn could decide that it is not there. Neither counts as a pass.
- **Not judged is an answer.** Where Prikk's reports do not let regn decide, regn says *not judged* and why. Example: Prikk names one signer of a patch that has several, and it is not the key that the statement names.
- **Keys are shown whole.** Wherever a reader may compare a key, regn shows all 64 digits of its public key. A shortened key can be imitated. A key id may be shown beside it as a label. Two keys are the same only if their public keys are equal.
- **Whose word.** A basis that rests on someone's choice or word, such as *record as told* and *observed*, always names that someone.

## 5. Standing

For a contribution statement regn derives one short label, its **standing**, from the bases. Every contribution statement that regn shows has exactly one. Standing says how the statement came to be shown. It does not say how good or how large the work was.

| Standing | The bases | Reads as |
|---|---|---|
| **acknowledged by the project** | *signed*, and *sealed* by a key that the record names | "The project acknowledges this. Said by key K, sealed by the project's key M." |
| **said, not sealed by the project** | *signed*, and no key that the record names sealed it | "Key K says this. The project has not sealed it." A contributor's own copy shows a new statement so, however that copy sealed it. |
| **self-stated** | *signed* by a key *bound* to the subject, in the subject's own record | "The contributor says this about their own work." It comes with personal records. |
| **not judged** | *signed* or *sealed* could not be decided | "regn could not decide", with the reason. |

Two further labels are for what regn shows that is not a statement in a record:

| Label | From | Reads as |
|---|---|---|
| **derived from history** | Prikk's report of a signature on a patch of a followed repository | "A signature by key K is on these patches." Section 10 says how little that is. |
| **observed by a forge** | *observed* | "The forge reports that this account reviewed that proposal." |

Beside its standing, a statement carries what has happened to it since, and every surface that shows the statement shows that in the same way:

- **replaced**: regn shows the newest form and says that there was an earlier one;
- **withdrawn** or **removed**: pages stop showing it, and a check of the record lists it as ended;
- **not shown with the subject**: the subject has not accepted it (section 7);
- **disputed** (later): shown wherever the statement is shown;
- **fault**: the record breaks a rule, for example a statement file was edited; regn names the fault and does not show the statement as standing.

## 6. Actors, keys and accounts

They are three different things, and regn keeps them apart everywhere.

| Thing | What it is | How many |
|---|---|---|
| **Actor** | Who a statement is by or about: a person, a group or an automated agent. | A person may have several: their **personas**. |
| **Key** | What signs. Prikk keeps one AUTHOR key and one MAINTAINER key in a person's key directory on a machine. | An actor may have several, and they change over time. |
| **Account** | A sign-in at one host. | A person may have one at each host. |

```text
  a person ── chooses ──▶ an actor (a persona) ◀── binding ──▶ a key
                                 ▲
                                 └── linked by the person's own act ── an account at a host
```

**A binding has two sides.** The actor's record names the key, and the key signs that naming. One side alone shows nothing: with the actor's side alone, anyone could call another person's key their own and collect that person's work; with the key's side alone, anyone could push their key onto another actor.

**Nothing is linked by guessing.** regn never joins two keys, two actors or two accounts because a name, an address or a pattern looks alike. No e-mail address is ever used to find, link or merge anyone.

**Personas stay apart.** A person who uses one persona for work and another for a community has two actors. regn does not link them, does not ask, and offers no feature that would reveal the link.

**People without keys are people too.** A translator or an organizer may never use Prikk. A project can still acknowledge them, and they can still decide how they appear: through an account at a host. Their identity is then held by that host and travels only as far as the host lets it. Binding a key later makes it portable. regn shows the difference as a property of a statement's bases, never as a grade of the person.

**An automated agent is an actor of its own sort.** Its record says that it is an agent and names the actor who answers for it. regn shows an agent as an agent wherever it appears. regn cannot detect an agent that does not declare itself, and says so.

**A group** is an actor whose record is kept by its members. Its design is later work.

How an actor is identified so that the identity survives a change of keys and a change of host is **not decided**. A personal record with a root of its own, as a project record has, is the architect's leaning. The [architecture](architecture.md) gives the options; RFC work will settle it.

## 7. Consent

**Only the person concerned can attach their name.** This is the rule that the rest follows from.

- A project may acknowledge anyone. In the record the subject is an identifier with no name: a key, or nobody named at all.
- **A statement that names nobody can be claimed by nobody.** A person without a key is linked to it at a host, from both sides: the project points, and the person accepts. That link is host state.
- A page shows a statement **with** its subject only after the subject's **acceptance**. Before that, it shows that an acknowledgement for that kind of work exists, and that the person has not chosen to be shown.
- The subject may withdraw an acceptance at any time. The page then goes back to the earlier form.
- A name, a description and links are *said* by the actor. They live in host state, where they can be changed and deleted, unless the actor chooses to sign them into their own record.

**What is in signed history stays there.** A withdrawal makes every host that reads it stop showing a statement. It cannot recall a copy of the history that somebody already holds. And **a withdrawal in a project's record reaches the readers of that record only when a maintainer seals it**: the person depends on the project for that. regn therefore keeps personal data out of signed history, tells a person what will be permanent before they publish anything, and gives a host its own duty to stop showing on request. [Privacy and consent](privacy.md) gives the rules.

## 8. Time

Prikk records order, not time. Its documentation says that a record says what happened and in what order, never when. regn does not pretend otherwise.

| What a reader sees | Whose word it is |
|---|---|
| "The period of the work: March 2027" | The speaker's. It is a field of the statement. |
| "This comes before that in the record" | Prikk's. The order of blocks is checked. |
| "This host first saw the statement on a date" | The host's. It is an observation. |

regn never writes "signed on" or "proved at".

## 9. Names are labels

Prikk's rule for key ids holds in regn for everything that has a name:

- A **key id** is a label. The key is its public key.
- An actor's **display name** is a label that the actor chose. The actor is their record or their account.
- A project's **name** is a label. The project is its record, and the record is its record id. Two records may carry the same project name; a page always shows which record it speaks of.

## 10. What regn derives from history

Code leaves patches, and Prikk has already signed them. From a repository that it reads, regn can derive facts of one shape:

> A signature by key K is on patch P, and a key that the record names sealed P into this branch.

These facts carry the standing *derived from history*. **They are weak, and regn says so.** A signature shows that the holder of K signed the patch. It does not show that they wrote it: anyone who holds a patch can sign it, and a copy can carry a signature that another copy lacks. Prikk reports one signer where there are several. So such a fact is shown as what it is, with a key and never a name, until the person who holds the key binds it to an actor and chooses to show it. **The strong form of credit for code is the same as for everything else: the project's acknowledgement.**

Review and discussion on a forge leave no patch. regn can read them from the forge's API and show them as the forge's observations: "the forge reports that this account approved that revision". Joining a forge account to an actor needs the person's own act, and a way for the forge to show it; that is later work with Planeter.

## 11. What a host adds

A host holds three sorts of data, and they are never mixed.

| Sort | Examples | Can it be rebuilt? |
|---|---|---|
| **Copies of records** | The repositories it follows. | Yes: fetch them again. |
| **Host state** | Accounts, profile text, what each person accepted or hid, moderation, which records are followed and on whose word. | No. It is exported and backed up. |
| **Observations** | When the host first saw a statement; what a forge reported. | Only by observing again, and the times will differ. |

Everything else is a **projection**: pages, a search index, the graph of who worked with whom. A projection can be deleted and built again from the three.

## 12. Finding each other

The purpose of regn is that people and projects find each other. The model gives discovery three materials, and one prohibition.

- **Kinds of work and topics:** who has done translation, or review of cryptography; which projects have had such work.
- **Shared history:** people who contributed to the same project; projects that share contributors. regn derives these relations; nobody states them.
- **Needs and offers:** a project says what help it looks for, and an actor says what they would give.
- **No ranking.** No list orders people by an amount, and no page compares one person's amount with another's. Lists of people are ordered by name, by time, or by relevance to the reader's question.

## 13. An example

Aiko maintains a project. Bjørn reviewed a design. Chen translated the pages and does not use Prikk.

1. **Aiko starts the record.** The `regn` tool writes the root: a *project* statement that names the project, Aiko's AUTHOR key as its speaker, and Aiko's MAINTAINER key. Aiko commits and seals it with Prikk. The id of that statement is the record id, and the project publishes it.
2. **Bjørn states his review.** In his copy of the project's repository, the tool writes a contribution statement: the kind of work is *review*, and it is about the storage design. It names the record and Bjørn's AUTHOR key. Bjørn commits it with Prikk, which signs it with that key, and proposes it to the project. In Bjørn's own copy the statement reads *said, not sealed by the project*.
3. **Aiko seals it.** Her MAINTAINER key seals the block. The statement is now *acknowledged by the project*: the key it names signed it, and a key that the record names sealed it.
4. **Aiko acknowledges Chen.** The tool writes a contribution statement whose kind of work is *translation* and whose subject is *unnamed*: the record does not say who. Aiko signs and seals it. It is *acknowledged by the project*, and its speaker is Aiko's key.
5. **A reader looks at the project's page.** They see Bjørn's review with his chosen name, because Bjørn bound his key to his actor and accepted the statement. They see that a translation was acknowledged, and that the record does not name the translator.
6. **Chen signs in at a host.** The signed record cannot say that the statement is about Chen, and nobody can claim it by asking. The link is made at the host, from both sides: the project points the statement at Chen's account, and Chen accepts. The page then shows the name that Chen chose, and says that the link is the host's word: it is host state, and it does not travel with the record. *How a host knows that the pointing comes from the project is not designed yet. It belongs to the RFC on actors and keys.*
7. **Anyone can check.** With the repository, Prikk and the record id, a reader can run the same checks without trusting the host. A copy that carries the same signatures and adopts the keys that the record names gives the same bases. A copy that does not gives *not judged*, and never more.

What a report might say about Bjørn's statement (an illustration, not final wording; the keys and ids are those of the measurement):

```text
contribution: review, "The storage design."
  standing    acknowledged by the project
  speaker     key a411b88bbd62168e82cc066dd459d47b531c7d6482be2fed45e3f6d7c8f24321
              The statement names this key, and Prikk reports its signature on the patch
              that created the statement.
              This does not say who holds the key.
  sealed by   key b3956dae8776aad8e85a71277100f7f41b4eed897f6c3660c15c240948387574
              The record names this key as the project's, and Prikk reports its seal.
              This does not say that its holder checked what the statement says.
  record      ddf4de42ed8b7580fcd35717aae6f128bcf399357a3784d3a889c8045dcd66c4/project-0000000000000001
              It is the only record on this branch.
              regn cannot tell whether this is the record of the project you mean.
              Compare its id with the one that the project publishes.
  subject     the speaker
  time        the statement says "2027-02"; Prikk records order, not time
```

## 14. What is still to be validated

| Item | Why it matters | Where it is settled |
|---|---|---|
| A patch whose signature was replaced, and one with a second signature: what Prikk reports, and that regn's rule refuses both. Prikk's own commands do not make such a patch. | It is the attack that the model is built against. | **Measured on 2026-12-29:** the rule refuses both (RFC 003, section 3.5). |
| Whether Prikk can report every signer of a patch, and the public key of a sealing key that a copy has retired. Today it reports neither. | Without them regn says *not judged* in those cases. | A request to Prikk, which the owner conveyed on 2026-12-29. Both are to come in Prikk 0.73.0, and are not yet built. |
| What a record does when one of its keys is lost or stolen. | A stolen key can name new keys. | RFC 002, and the RFC on actors and keys |
| The reports of `prikk remote`, which is designed and not yet released. | Hosts follow records with it. | RFC 003, with Prikk 0.74.0 |
| Cost at the size of a real record and a real code history. | Limits and quotas. | RFC 003 |
| The identifier of an actor. | Portability across keys and hosts. | RFC on actors and keys |
| The words of each basis, tested with readers. | Nobody may misread them. | Decision point 1 |
