# Glossary

One word for one thing. Where regn's documents, messages and pages name one of these things, they use the word given here and no other.

**Status.** Proposed by the architect on 2026-12-28, with the foundation. The words bind every document from the day the owner authorizes the charter, and they are already kept in this book.

A word that another project of the ecosystem already uses keeps that project's meaning. The second table lists those words and says what regn does about each.

## The words regn uses

| Term | Meaning in regn | Do not confuse with |
|---|---|---|
| **contribution** | Something a person, a group or an automated agent did for a project. Every kind of work counts: code, review, design, documentation, translation, testing, support, care for a community, and more. | A patch. A patch is one form of contribution, not its definition. |
| **statement** | One thing that one speaker says, kept in a record. It is the unit of everything regn stores and shows. | A fact. A statement is what someone says, and regn shows who. |
| **statement file** | The file that holds one statement, under `.regn/statements/`. | The statement, which is what the file says, once a patch has made it. |
| **format** | The set of rules that a statement file is written in, named in its key `format`, such as `regn-statement-v0`. A format is never added to. | The version of regn. |
| **strict form** | The rules for the text of a statement file that go beyond JSON: one spelling, no numbers, bounds. | A layout. White space carries no meaning. |
| **envelope** | The six keys that every format has with the same meanings: `format`, `kind`, `record`, `speaker`, `replaces` and `of`. | The whole statement. |
| **refusal** | What regn says of an entry that it does not accept: one refusal id, such as `bad-work`, and a sentence. | A fault, which is a breach of a record's rules that history shows. |
| **speaker** | Who says a statement. For a signed statement it is the key that the statement names as its speaker, and it counts only when Prikk reports a signature by exactly that key on the patch that created the statement. For an observation it is the host or the forge that made it. | The subject. Whoever signed: a signature that the statement does not name makes no speaker. |
| **subject** | Whom or what a statement is about. | The speaker. A maintainer (the speaker) may say that a translator (the subject) contributed. |
| **basis** | One check that was made before a statement is shown, and who made it. Each basis has a fixed sentence that says what it means and what it does not mean. | Proof of truth. A basis names a check. It is not a verdict. |
| **standing** | The one short label that regn derives for a contribution statement from its bases: *acknowledged by the project*, *said, not sealed by the project*, *self-stated*, or *not judged*. What regn shows that is not a statement carries *derived from history* or *observed by a forge*. | A score. Standing says how a statement came to be shown, not how good the work was. What has happened to a statement since, such as that it was *replaced* or *withdrawn*. |
| **record** | The statements in one Prikk repository that name one root. A *project record* holds what a project says about contributions to it. A *personal record* holds what an actor says about themself: their keys, what they accept, their own account of their work. | A database. A record is signed history that its owner holds. A repository: one repository may hold source code beside a record. |
| **root** | The first statement of a record. It names the keys that speak for the record: for a project, its maintainer keys. A later statement of the same kind, sealed by a key that the record named until then, changes them. | The first block of a repository. |
| **record id** | The statement id of a record's root. A project or an actor is identified by it, never by a display name. The id fixes the root's text: no other text can stand behind it. So whoever holds the right record id holds the right keys. | A name, or the address of a repository. A mark of the text: the same text, written again, is another root with another id. |
| **statement id** | The id of the patch that created a statement, and the name of its file. It is the same in every copy of the record. | A block id, which is a local detail of one copy. |
| **acknowledgement** | A project's statement that someone contributed: a contribution statement, signed by the speaker that it names, which a maintainer key that the record names sealed. | Prikk's *recognition* (see below). A seal by any key that a copy happens to adopt. |
| **self-statement** | A contribution statement that the contributor signed about their own work and that no project sealed. | An acknowledgement. |
| **acceptance** | The subject's own act that lets a statement about them be shown together with them. | Agreement that the statement is complete or correct. |
| **withdrawal** | A later statement, by the same speaker or by the subject, that ends an earlier one. It counts without the project's seal, and whoever reads it stops showing what was withdrawn. Through the project's own source it reaches readers when a maintainer seals it. | Erasure. Copies of signed history that other people hold remain. |
| **removal** | The project's own way to end a statement in its record: a patch deletes the statement's file, in a block that a key of the record sealed. It ends the project's acknowledgement. | A withdrawal, which is the speaker's or the subject's act. An edit in a block that a key of the record sealed, which is a fault. A deletion in a block that no key of the record sealed, which waits as a proposal and ends nothing. |
| **actor** | Who a statement is by or about: a person, a group, or an automated agent. | An account or a key (both below). |
| **persona** | One identity that a person chooses to present. A person may have several, and regn never links them. | A false identity. A persona is a legitimate choice. |
| **key** | An Ed25519 key pair as Prikk makes it, in the AUTHOR or the MAINTAINER role. regn names a key by its full public key. | A key id. A key id is a label that anyone can sign under. |
| **binding** | A link between an actor and a key that both sides made: the actor names the key, and the key signs the naming. | Ownership proved to the world. A binding says that the two named each other. |
| **account** | A sign-in at one host. | An actor. One person may have accounts at several hosts, and several actors at one host. |
| **host** | A running regn service. It follows records, has Prikk check them, and shows them. | An authority. A host is an index, and it can be replaced. |
| **follow** | A host keeps a copy of a repository, with no signing key of its own, brings the copy up to date, and checks it again. | Following a person, as social networks say. regn has no such feature. |
| **source** | Where a followed repository is fetched from: a Prikk remote over ssh, a forge over HTTPS, a local path, or a file. | The record. One record may be reachable from several sources, and a source can withhold. |
| **observation** | Something that a host or a forge saw, with the time at which it saw it. It is that host's or that forge's own word. | A signature, or a proof of time. |
| **host state** | What one host alone holds: accounts, profile text, choices about visibility, moderation. It can be changed, exported and deleted. | A record. |
| **projection** | Anything computed from records, host state and observations: pages, a search index, a graph. It can be deleted and built again. | A record. |
| **kind of statement**, or **kind** alone | What a statement is for: *project*, *contribution*, *withdrawal*, and those that later RFCs add. In a statement file it is the key `kind`. The set is closed for each version of the format. | The kind of work. |
| **kind of work** | The sort of work that a contribution was: *review*, *translation*, *support*, and so on, taken from an open list with a documented core. In a statement file it is the key `work`. Always written in full. | The kind of statement. A rank. |
| **need**, **offer** | A project's statement of help that it looks for; an actor's statement of help that they would give. | A job advertisement or a marketplace. |
| **decision point** | A point in the plan where the owner decides whether and how the project widens. | A gate. |
| **gate** | A check that a change must pass before it is accepted: formatting, lints, tests, audits. | A decision point. |

**Where the word *kind* stands alone, it means the kind of statement:** the key `kind` of a statement file. The *kind of work* is always written in full, and is never shortened to *kind*.

## Words that belong to others

| Word | Whose | Its meaning there | What regn does |
|---|---|---|---|
| **recognition**, **recognized by**, **claim** | Prikk | A `RecognitionClaim` is a maintainer key's signed assertion that given patches were sealed into a given block. It says nothing about a person's contribution. | regn says *acknowledgement* and *statement* for its own things. It shows Prikk's `recognized_by` only under Prikk's own name. |
| **attestation** | Prikk, and supply-chain standards | In Prikk, an object kind that no command creates. Elsewhere, signed evidence about a build. | regn does not use the word for its own things. What a host says is an *observation*. |
| **sound**, **unverifiable**, **invalid**, **unreadable** | Prikk | Outcomes of a signature check. `sound` means that the signature verifies against the key recorded for that key id. It is continuity, never identity. | regn passes them on unchanged. It never turns `sound` into "a verified person". |
| **adopted**, **trusted** | Prikk | A maintainer key that the holder of one copy of a repository chose to trust, in that copy. | regn uses *adopted* in this sense only. A key that a copy adopts is not thereby a key of the project: the record's root says which keys are. |
| **sealed** | Prikk | A maintainer key signed a block, and so decided that its patches become history. | regn uses the word in Prikk's sense, and names the key. |
| **approved** | Planeter | A reviewer's decision on a proposal. It is not Prikk's verification. | regn shows it as the forge's observation. |
| **verified** | everyone | It has too many meanings. | regn never writes it alone. It says what was checked, by what, against what. |
| **reputation**, **score**, **rank** | nobody here | | regn has none. The [charter](../project/charter.md) lists them as non-goals. |

## Names

**regn** is written in lower case, as its companions *prikk*, *planeter*, *stikk* and *brygge* often are. The documents write *Prikk* and *Planeter* with a capital where the project is meant, and `prikk` in code style where the command is meant.

*Regn* is Norwegian for *rain*. A *prikk* is a dot; *prikker* is its plural.
