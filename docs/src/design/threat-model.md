# Threat model

| | |
|---|---|
| **Document** | What regn protects, from whom, by what, and what remains at risk. |
| **Version** | 0.1, the first. It covers the model and the architecture. It gains detail with every RFC that adds a data flow, an integration or a sign-in. |
| **Status** | **Proposed** by the architect on 2026-12-28, and revised the same day after a review: T-2 was rewritten, and T-22 to T-25 were added. From the first release that reads input which the project did not write, no release is made while this page is out of date. |
| **Basis** | [Concepts](concepts.md), [Architecture](architecture.md), [Privacy and consent](privacy.md). Prikk's own trust and threat model, which stays the authority for everything Prikk checks. |
| **Identifiers** | `A-` asset, `TB-` trust boundary, `T-` threat, `C-` control, `INV-` invariant, `ASSUME-` assumption, `RR-` residual risk. |

**How to read it.** A *control* written in the present tense is a rule of the design from today. A control marked with a phase is built in that phase, and the RFC of that phase must show a test that can fail for it.

**What RFC 002 builds, in 0.2.0** (its section 10). 0.2.0 writes statement files and checks their form. It reads no history, so nothing that needs a signature or a seal is checked before 0.3.0.

| Threat | Built in 0.2.0 | Defined, and checked from 0.3.0 or later |
|---|---|---|
| T-2 | A statement names its speaker's key, and `regn write` says which, before anything is committed. | That the name counts only with that key's signature (C-2a, C-2b). |
| T-6 | Nothing. | That a statement is what its creating patch wrote (C-6a to C-6c). |
| T-11, T-14 | No field for a person's name; free text is short; `regn write` shows the whole statement and says what will be permanent; it never commits or seals (C-11a, C-14). | That a page shows a person only after they accepted (C-11b). |
| T-12 | Text fields are short, one line, and without the characters of the [format's list](../reference/record-format.md#characters-that-no-string-may-hold). A character that shows nothing is accepted, and `regn write` says that it is there. | Acceptance and moderation (C-12a, C-12c). |
| T-16 | Bounds on size, depth and length; a strict reader that refuses instead of repairing; no numbers; an entry that is not a plain file is never opened; every file of the set of wrong files is refused without a panic (C-16b). What the check prints is ASCII (C-16c). A statement is written only as a new plain file inside the record's folder (C-16e). | The limits on calls to Prikk (C-16a), and an entry in history that is not a plain file. |
| T-17 | `regn write` and `regn check --files-only` start no process, and a test holds it. The person gives their public key; regn does not ask Prikk for it (C-17a). | The list of Prikk commands that regn may start (C-17a). |
| T-22 | The root names the keys that speak for the project. The rules K-1 to K-6 are written as functions and tested. | Which seal is the project's (C-22a to C-22c). |
| T-23 | Every statement but a root names its record. | That it counts in no other (C-23a, C-23b). |
| T-25 | Nothing beyond the format. | That keys change only by a successor that a key in force sealed (C-25a). |

## 1. Assets

| ID | Asset | Why it matters |
|---|---|---|
| A-TRUTH | That regn shows no more than was checked. | It is the reason to use regn at all. |
| A-CONSENT | Each person's choices about how they appear. | Principle 3 of the charter. |
| A-PEOPLE | People's safety and dignity. | A contribution network can be used to expose, harass or rank people. |
| A-RECORD | The signed records. Their integrity is Prikk's. Reading them faithfully is regn's. | They are the origin of everything shown. |
| A-STATE | Host state: accounts, choices, moderation, the records that are followed and on whose word. | It cannot be rebuilt from records. |
| A-KEYS | People's private keys. regn never holds one. The asset is that it stays so. | A program that could sign for people would be the best target. |
| A-HOST | A host's machine, its place in a network, and its ability to serve. | An operator must be able to run a host without endangering what is near it. |
| A-BUILD | The build and release chain, and the site that publishes the documentation. | Everything above depends on the program being what the source says, and on readers being told the truth about it. |

## 2. Trust boundaries

| ID | Between | What crosses |
|---|---|---|
| TB-1 | Anyone on the internet and a host | Requests for pages and for the read API. |
| TB-2 | A signed-in person and a host | Their choices and their profile text. |
| TB-3 | regn and the content of a repository, a bundle or an archive | Statement files, paths, messages, histories. **All of it is untrusted input**, on a host and on a person's own machine. |
| TB-4 | regn and the `prikk` process | Arguments one way, reports the other. regn trusts a report for exactly what Prikk says it means. |
| TB-5 | A host and a source that it fetches from | Outbound ssh and HTTPS connections, to destinations that users may name. |
| TB-6 | A host and a forge's API | The forge's word about its accounts, proposals and reviews. |
| TB-7 | A host and the sign-in provider | Who signed in. |
| TB-8 | The operator and the host | Configuration, moderation, backups. |
| TB-9 | A host and another host | Nothing yet. It is designed at decision point 3. |

## 3. Assumptions

| ID | Assumption |
|---|---|
| ASSUME-1 | The operator of a host and its machine are trusted with host state. They are not trusted with anyone's signature: they hold no key. |
| ASSUME-2 | Prikk's checks are correct for what Prikk says they mean, and for no more. regn adds no second verification of signatures. It adds the comparison of what Prikk reports with what the signed text names. |
| ASSUME-3 | A person's own machine is theirs. The tool defends the person against the content of repositories, not against themself. |
| ASSUME-4 | The sign-in provider authenticates correctly and tells the truth about issuer and subject. |

## 4. Threats and controls

### Against truth

**T-1 (Spoofing, by regn itself): overclaim.** regn shows a statement as stronger than its bases: a self-statement as an acknowledgement, a `sound` signature as "a verified person", an unknown outcome as a pass.

- C-1a. Standing is computed from Prikk's reports by fixed rules, in one place (`regn-model`). No page computes its own.
- C-1b. Every fact is shown with its speaker and its bases, and every basis with its fixed sentences. An automated check finds any page or report that shows a fact without them.
- C-1c. An unknown, missing or failed check is never a pass (INV-6). Each rule has a test with a planted wrong input.
- C-1d. The words are fixed by the [glossary](../reference/glossary.md); *verified* never stands alone.

**T-2 (Spoofing): a false speaker.** There are two ways. *By the text:* a statement names somebody else's key as its speaker. *By the signature:* whoever passes a copy on replaces the signature on a patch, or adds one. Prikk keeps a signature beside the patch, outside what identifies it and outside what the seal covers, and names one signer in its report; so the copy still verifies, and the report may name the newcomer.

- C-2a. The speaker of a signed statement is the key that its text names, and it counts only when Prikk reports a `sound` signature by exactly that key on the patch that created the statement (INV-2). The name alone shows nothing. A signature alone shows nothing.
- C-2b. A replaced or added signature cannot change the text, and the text names the speaker. regn then finds no signature by the named key, or cannot tell, and says *not judged*. No signature can make another key the speaker.
- C-2c. A test tool makes patches with a replaced and with an added signature, and the rule is tested against them (RFC 003). Prikk's own commands do not make such a patch. Measured on 2026-12-29: the rule held in every case (RFC 003, section 3.5).
- Residual: RR-9.

**T-3 (Spoofing): confusion of key ids.** Anyone can sign under any key id. Old installations share the ids `author` and `maintainer`.

- C-3. regn compares, stores and shows full public keys. A key id is shown only as a label beside its key.

**T-4 (Spoofing): a false binding.** Someone names another person's key as theirs to collect that person's work, or names their own key under another actor.

- C-4. A binding needs both sides: the actor's record names the key, and the key signs the naming. One side shows nothing.

**T-5 (Spoofing): a project is imitated.** Someone keeps a record under a well-known project's name.

- C-5. A project is identified by its record id, never by its name. Every page that shows a project name shows the record id whole, the keys that the record names, and on whose word this record was chosen. A host's operator can stop following a record.

**T-6 (Tampering): a statement is changed after the fact.** A later patch edits, renames or deletes a statement file, or somebody changes the file in a working folder, to change what was said or to hide it.

- C-6a. A statement is what its creating patch wrote. A later edit or move of the file is reported as a fault of the record, with the patch that made it.
- C-6b. A deletion in a block that a key of the record sealed is the project's *removal*. regn shows it as the project's act. It is not a withdrawal, and it says nothing in the speaker's name. A deletion in a block that no key of the record sealed waits as a proposal: it is no fault, and it removes nothing.
- C-6c. regn reads statements from history as Prikk reports it, never from the files of a working folder (SEC-14).

**T-7 (Repudiation and tampering): history is withheld or shown differently to different readers.** A source hides a newer statement, such as a withdrawal, or serves one history to one host and another to a second.

- C-7a. A host notes what it saw and never rewrites a note, so a history that later shrinks or forks is noticed at that host.
- C-7b. Prikk's design of `prikk remote`, planned for 0.74.0, does not adopt a delivery that leaves out work which the copy already holds, so a copy does not go backwards. That rule is Prikk's, and it is not yet released. It does not help against a source that simply does not send what is new.
- C-7c. A listing that Prikk cut short stops the check. It is never read as a shorter record (SEC-14).
- Residual: RR-2, RR-10.

**T-8 (Tampering): the meaning of a Prikk report changes.** A new Prikk release changes a field or adds a value, and regn reads it wrongly.

- C-8a. regn accepts only the report versions that it was tested with.
- C-8b. For every Prikk release the measurements are repeated before the tested range is widened ([Upstream](../project/upstream.md)).
- C-8c. An unknown value is carried and shown as unknown.

**T-9 (Spoofing): time is claimed.** A statement gives a false period, or a reader takes a date for proof.

- C-9. A date inside a statement is shown as the speaker's word. A host's "first seen" is shown as the host's word. regn never writes "signed on".

**T-10 (Spoofing): an automated agent passes as a person.**

- C-10. An agent's record says that it is an agent and names the actor who answers for it, and regn shows this wherever the agent appears.
- Residual: RR-6.

### Against people

**T-11 (Information disclosure): a person is shown without having agreed.** A project names them; a key is tied to a name; two personas are linked.

- C-11a. The record format has no field for a name: a person is named by an identifier with no name in it. Free text is short, and when the tool makes a file that holds any, it says that a name in it would be permanent: before anything is committed.
- C-11b. A page shows a statement with its subject only after the subject accepted.
- C-11c. Nothing is linked by guessing. No e-mail address is used to find, link or merge anyone.
- C-11d. regn offers no feature that relates two actors of one person.

**T-12 (Abuse): harassment or defamation by statement.** Someone seals statements about a victim, or writes harmful text into a field.

- C-12a. Nothing appears with a person who did not accept it (C-11b).
- C-12b. A contribution statement has structured fields and at most one short text about the work.
- C-12c. *(Phase 2)* An operator can stop showing a statement, a text or a whole record, and people can report.

**T-13 (Abuse): gaming.** Invented projects, actors and statements are made to look like merit.

- C-13a. There is nothing to win: no score, no rank, no list ordered by amount.
- C-13b. Discovery orders by name, time or relevance to the question, never by amount.
- C-13c. *(Phase 2)* An operator can stop following a record.

**T-14 (Information disclosure): regret.** A person publishes something and later wishes they had not.

- C-14. The tool shows the whole statement and says what will be permanent, and it never commits or seals. A host does the same before anything enters signed history.
- Residual: RR-1.

**T-15 (Information disclosure): leaks through errors, logs and local details.** An error tells that a hidden thing exists; a log holds a token; a page shows a path of the host's disk that came from a Prikk report.

- C-15a. Hidden looks like absent.
- C-15b. A log holds no secret, no token and no network address.
- C-15c. Paths and other local details from Prikk's reports and refusals never reach a report of regn, a page or the API. regn copies no free text of Prikk into its own output.

### Against hosts and machines

**T-16 (Denial of service, elevation): hostile input.** A repository, a bundle or a statement file is built to exhaust memory or time, to escape a path, or to send control sequences to a terminal.

- C-16a. Every call to Prikk has a limit on its time and on the size of what regn reads from it, and Prikk's own bounds on what it accepts are set. Memory is limited by the sandbox of a host (C-16d); the tool on a person's machine sets no limit on memory.
- C-16b. Statement files are parsed strictly: a size limit, a depth limit, no duplicate keys, a fixed set of fields.
- C-16c. The tool prints text from a repository with control characters made visible.
- C-16d. *(Phase 2)* On a host, Prikk runs in a sandbox that sees only what it needs, with a limit on memory.
- C-16e. The tool writes a statement only as a new plain file inside the record's folder. It refuses where the folder or the file is a link or anything else. In history, an entry at a statement's path that is not a plain file is a fault.

**T-17 (Elevation): a key is exposed through regn.** regn runs a signing command in a repository that somebody else prepared, or reads a seed.

- C-17a. regn never starts a Prikk command that reads a seed (INV-1). A check lists the Prikk commands that regn may start, and fails on any other.
- C-17b. *(Phase 2)* A host's machine holds no seed at all.

**T-18 (Elevation, server-side request forgery): outbound connections are abused.** A user names a source inside the host's own network, or shapes a name to change what ssh or the HTTP client does.

- C-18a. *(Phase 2)* A host connects only to destinations that its operator allowed, and refuses private and loopback addresses unless the operator says otherwise.
- C-18b. Users give no options to ssh. As designed, Prikk's `remote` validates host names itself and starts ssh without a shell.
- C-18c. *(Phase 2)* A host that serves the public can restrict sources to named forges and to files.
- C-18d. *(Phase 2)* What a host uses to reach a source, such as an ssh identity or a token of a forge, is the operator's configuration. It lets the host read; it signs nothing in any record. regn keeps it out of its database and never prints it.

**T-19 (Spoofing, elevation): the web surface of a host.** Cross-site scripting, cross-site request forgery, session theft, a route without authorization.

- C-19. *(Phase 2)* Pages need no script; a strict content security policy; every text from a record is escaped; sessions are kept as hashes; state-changing requests carry a token; every route asks one authorization function that denies by default; signing in is never shown as signing a statement. The RFC of the host designs and tests each.

**T-20 (Tampering, disclosure): a host is compromised, or its operator is not honest.**

- C-20a. The host holds no key, so it cannot make a statement count under anyone's key (C-2a). It can hide a statement, and it can make one unjudgeable (RR-9).
- C-20b. Anyone who holds the record and its record id can judge it without the host, and no copy can make regn say more than the signed text and the signatures support. A copy that lacks a signature or carries one more, or that does not adopt a key of the record, gives *not judged* or less (RR-9).
- C-20c. Host state holds little: no e-mail addresses, no secrets of people.
- Residual: RR-4.

**T-21 (Tampering): the supply chain.** A dependency or a build step is malicious.

- C-21. Few dependencies, each measured and justified; a lock file used everywhere; advisories checked with no standing exception; CI actions pinned by their commit, from a list; no workflow that names a secret or the token of its run; each workflow starts on the events, uses the actions and holds the permissions that a list gives it, and the one job that publishes the site can write nowhere else; no release without the owner's authorization. **Built**, by RFC 001: the program has no dependency; every command of a gate that resolves dependencies uses the lock file as it is committed; the gate `deps` checks advisories, licences and sources, and that the policy file holds no exception, and does not run beside a second file from which its tools would read one; no crate has a build script, and a manifest holds what a list names; and the gate `repo` fails on an action that is not pinned, not on the list or at another commit than the list holds, on a secret, on an event or a permission that the list does not give, on an expression that reads what somebody outside the project writes, and on a workflow that is not written in the one plain form that it reads. The gate holds what a workflow can reach, and not what its scripts do: a review reads those. What a check cannot hold stays the owner's: no release without the owner's authorization.

### Against the keys of a record

**T-22 (Spoofing): the keys of a copy are taken for the keys of the project.** Prikk lets each copy choose the maintainer keys that it adopts. A contributor's working copy adopts the contributor's own key, and seals new work with it. A host can be told to adopt a wrong key. If regn read "sealed by a key that this copy adopts" as "sealed by the project", a contributor's own statement would read as acknowledged in their own copy. *This was measured on 2026-12-28.*

- C-22a. A seal counts as the project's only when the record names the sealing key at that point of its history (INV-8). What a copy adopts decides only whether Prikk checked the seal.
- C-22b. regn reads every seal on a block. It does not use the one name that Prikk gives, in its field `trusted_by`, for a block.
- C-22c. regn reports a key that the copy adopts and the record does not name, and says that its seals say nothing about the project.

**T-23 (Spoofing, tampering): a statement is moved into another record.** One maintainer keeps two projects with one key and copies a sealed statement from one to the other; a fork keeps the statements of the original under a new name; a record imitates another's root.

- C-23a. Every statement names its record, and counts in no other (INV-9).
- C-23b. The record id is the statement id of the root. It fixes the root's text: no other text can stand behind the same id, and another root has another id.

**T-24 (Spoofing): credit is claimed by signing somebody else's patch.** Anyone who holds a patch can add a signature of their own to it. A fact "this key signed that patch" would then show their key on work that they did not do.

- C-24a. A fact derived from history says "a signature by key K is on patch P", and says that this does not show who wrote the patch.
- C-24b. Such a fact is shown with a person only after that person bound the key and chose to show it. It is never counted for a person and never ranked (C-13a).
- C-24c. The strong form of credit is the project's acknowledgement, which needs the project's seal on a statement that names its speaker.

**T-25 (Elevation): a key of a record is stolen or lost.** Whoever holds a key that the record names can seal statements, remove statements, and name new keys.

- C-25a. The keys of a record change only by a *project* statement that a key in force sealed. Every change stands in the record, and regn shows it.
- C-25b. *(Phase 2)* A host notes when it first saw a change of a record's keys, and shows a recent change with the record.
- Residual: RR-11, RR-12, RR-13.

## 5. Invariants

An invariant holds in every version, and a check that can fail guards it from the release that makes it relevant.

| ID | Invariant |
|---|---|
| INV-1 | regn holds no private key, signs nothing, and starts no Prikk command that reads a seed. |
| INV-2 | The speaker of a signed statement is the key that its text names, confirmed by Prikk's report of a signature by exactly that key. Neither alone makes a speaker. |
| INV-3 | regn shows no name with a key or with a statement unless the person concerned attached it. |
| INV-4 | Every fact shown carries its speaker and its bases. |
| INV-5 | A projection holds nothing that cannot be built again from records, host state and observations. |
| INV-6 | An unknown, missing or failed check never raises a standing. |
| INV-7 | To someone who may not see a thing, it looks as if it did not exist. |
| INV-8 | A seal counts as a project's only by a key that the record names at that point of its history. |
| INV-9 | A statement counts only in the record that it names. |

## 6. Residual risks

| ID | Risk | Why it remains |
|---|---|---|
| RR-1 | Signed history that others copied cannot be recalled. | It is what makes a record checkable and portable. regn keeps personal data out of it and says so first. |
| RR-2 | A source can show different histories to different hosts, or continue one record in two ways, and one host alone cannot tell. | Prikk names this "split view" and cannot detect it alone. Comparing between hosts is work for decision point 3. |
| RR-3 | A lost or stolen key can sign statements until its holder ends the binding, and a reader cannot tell an honest late statement from a thief's. | Prikk has no time. Ending a key is seen when a reader's copy reaches it. |
| RR-4 | A dishonest operator can hide statements, show false observations, and read host state. | An operator is trusted with host state. The signed record does not depend on the operator. |
| RR-5 | The identity of a person without a key depends on their host. | Portability needs a key. Binding one removes the dependence. |
| RR-6 | An automated agent that does not declare itself is shown as any other actor. | regn cannot tell. |
| RR-7 | Prikk gives no promise of stability before its 1.0. | regn fixes a tested range and repeats its measurements. |
| RR-8 | An identifier with no name can be traced by someone who knew the link when it was public. | Removing a name later does not remove others' memory. |
| RR-9 | Whoever passes a copy on can add a signature to a patch, and regn then cannot tell whether the named key signed. The statement reads *not judged*. A measurement of 2026-12-29 found more about this than the design had assumed; what it found is held back at the request of the Prikk team until a Prikk release corrects what they show. | Prikk keeps signatures outside what identifies a patch, and names one signer in its report. This forges nothing: no statement gets a speaker that its text does not name. But regn cannot end it alone. A report of every signer would. The owner conveyed that request to Prikk on 2026-12-29 (UD-3), and it is to come in Prikk 0.73.0; it is not yet built. |
| RR-10 | A withdrawal in a project's record reaches the readers of that record only when a maintainer seals it. A project can be slow, or decline. | Only sealed history travels from the project's source. A host stops showing a statement at the request of its speaker or subject, without waiting. |
| RR-11 | Whoever steals a key of a record can name new keys, and a reader cannot tell this from an honest change. | Prikk has no time, and the first format lets any one key in force change the keys. The way out is a new record, and telling readers. **The owner accepted this for the first format on 2026-12-30** ([OQ-16](../project/open-questions.md)); what comes after is design question DQ-13. |
| RR-12 | A change of keys that lies in a record's history and does not count, for want of a seal, counts after all when a key that was in force at its block seals that block later. The record then changes backwards, and every later change of keys falls. A key that the record has since given up can do it, also in a thief's hands. | Prikk keeps seals outside what identifies a block and unites them, so nothing fixes when a seal was made (measured: RFC 003, M-31 and M-32). Such a statement gets into a project's history only inside a block that no key in force sealed: a repository that adopts the keys of its record and no others never holds one, and `regn check` names each one. No rule of regn takes one away again; the way out is a new record. With one key it needs one old key; with agreement of several keys it would need several, and files that somebody planted. RFC 004, which designs agreement and is proposed, finds that this says too little: whoever holds one key in force can plant such files, in a project's own repository too, and where agreements to a change have counted before, one further key can be enough (its section 10). Only Prikk can end it, by fixing in the history which seals a block had. It is a cost of keeping records in Prikk history, and **the owner accepted it with that choice on 2026-12-30** ([OQ-1](../project/open-questions.md)), until Prikk ends it. |
| RR-13 | Whoever holds a key that is in force, or was in force at an older block, can build a line of their own from that block and take every later block of the project's line into it by a merge. On that line their own statements come first, and the project's lie under the merge block. It is a second continuation that looks complete. | Prikk refuses such a merge where the two sides conflict (one kind of conflict was tried). A merge is made into the line of whoever merges, and regn reads that line (RFC 003, section 7.5; measured, M-42 to M-59). **Who gets it:** a copy that adopts that key in Prikk, and that is new or stands at or before the block where the line leaves the project's. A copy that stands beyond that block does not get it by an import: it lands as a received branch, which regn does not read. **What it can do to the project itself:** a holder who adopts that merge into their own copy lists a line that regn does not read, and passes it on. If the keeper of the published repository does so, the only line that regn reads to that block is the other one. So the keeper merges and does not adopt (RFC 003, section 11). Nothing in a history says which line is the project's ([ADR 0016](../adr/0016-a-record-names-its-own-keys.md)): a record is taken from the project's own repository. **Proposed with RFC 003; the owner has not weighed it.** |

## 7. Where the threats are answered

| Threat | Requirements |
|---|---|
| T-1 | EV-1, EV-2, EV-3, EV-4 |
| T-2 | SEC-2, EV-11 |
| T-3 | EV-5 |
| T-4 | SEC-3 |
| T-5 | EV-10, SEC-12 |
| T-6 | CAP-4, SEC-14 |
| T-7 | CAP-8, SEC-14 |
| T-8 | INT-1, EV-4 |
| T-9 | EV-6 |
| T-10 | EV-9 |
| T-11 | PRV-1, PRV-2, PRV-3, PRV-4 |
| T-12 | PRV-2, CAP-15 |
| T-13 | EV-7, CAP-15 |
| T-14 | PRV-5 |
| T-15 | PRV-6, PRV-9, SEC-11 |
| T-16 | SEC-4, SEC-5, OPS-6 |
| T-17 | SEC-1, SEC-5 |
| T-18 | SEC-7 |
| T-19 | SEC-6, SEC-10 |
| T-20 | SEC-1, PRV-6 |
| T-21 | SEC-9 |
| T-22 | SEC-13 |
| T-23 | SEC-12 |
| T-24 | CAP-5, EV-12 |
| T-25 | SEC-13 |

## 8. Keeping it current

- An RFC that adds a data flow, an integration or a way to sign in changes this page in the same change.
- Every release has a short security review by the architect: each surface, what it defends against, the controls and the evidence, and what was not looked at. It is a review, not an external audit, and says so. It is a page of this book, one for each release: [0.1.0](../project/security-reviews/0.1.0.md).
- A vulnerability is reported as [SECURITY.md](https://github.com/prikk-vcs/regn/blob/main/SECURITY.md) says.
