# Upstream: Prikk, Planeter and others

| | |
|---|---|
| **Document** | What regn relies on from projects that it does not control, how each fact is known, and how regn follows their changes. |
| **Status** | **Proposed** by the architect on 2026-12-28. The lowest Prikk version is **established** (the owner, 2026-12-28). |
| **Basis** | Prikk at `0.71.0`, released 2026-12-28, with its roadmap and RFCs as of that day. Planeter 0.15.0, released 2026-12-28. Web searches on 2026-12-28 for the standards in section 6. |
| **Not** | A copy of their documentation. Where this page and theirs differ, theirs holds, and this page is corrected. |

## 1. The relationship

regn depends on Prikk and may read Planeter. Neither knows regn.

- **regn asks; it does not assume.** What regn would like from a neighbour is written by the architect as a request, with the evidence, and conveyed by the owner. Every answer is recorded here before any code follows it.
- **regn never works around an interface.** No internal file, no library crate, no database of a neighbour is read.
- **A fact is marked by how it is known:** *measured* (run by the architect, with date and version), *read* (in the neighbour's published documents or source), or *told* (by the neighbour, not yet seen).

## 2. Prikk

### 2.1 The version

| | |
|---|---|
| **Lowest version** | **0.74.0** *(the owner, 2026-12-29; it was 0.73.0 from 2026-12-28, until Prikk moved `prikk remote`)*. It is to bring `prikk remote`. One exception: regn 0.2.0 starts no Prikk, and the owner allowed its guide to be run on 0.73.0 or later (2026-12-31; [ADR 0008](../adr/0008-prikk-through-its-command.md)). |
| **Published today** | 0.72.0, on 2026-12-29. 0.73.0 comes next. `prikk remote` is designed in Prikk's RFC 176, proposed and not frozen, and is planned for 0.74.0. |
| **Not below** | 0.70.0 in any case. Two published advisories affect earlier versions: one covers 0.61.0 to 0.69.0 (a maintainer signature forged under a retired key's id), the other 0.23.0 to 0.43.0. |
| **Tested range** | None yet. The first is written when regn first drives Prikk, and then widened release by release. |

### 2.2 What regn relies on

*Measured* means: run by the architect on 2026-12-28, on Prikk 0.71.0 on Linux, with throwaway keys. RFC 003 holds the commands.

**Stated by Prikk**

| Fact | Known |
|---|---|
| The `prikk` command's output, as text and as `--format json`, is the interface to build on. The library crates are not a supported surface. | read: Prikk's README, its page of non-goals, its RFC 145 |
| A JSON report names its `schema_version`. Within one version, changes only add. A set of values is open unless the contract page lists it as closed. Exit codes are 0, 1 and 2. | read: the JSON reference |
| Before its 1.0, Prikk promises no stability for its formats, its JSON schemas or its library. | read: the compatibility reference |
| No block, patch or ref record carries a time. A record says what happened and in what order, never when. | read: the data model |
| A key id is a name, not an identity. Anyone can sign under any id. | read: the trust and threat model |
| `sound` means that a signature verifies against the key recorded for that key id. For a patch that arrived in a delivery, that key came with it. It is continuity, never a decision to trust. | read: the JSON reference |
| **Signatures are kept outside what identifies an object.** A patch signed again by another key, delivered with that key, "verifies perfectly". Two signers of the same content become one stored object, and no signer outranks another. | read: the data model, the trust and threat model. **Not measured:** see below. |
| **A report names one AUTHOR signer of a patch:** the one that failed, else the first without a recorded key, else the first by key id. | read: the JSON reference |
| **A repository has no identity.** "There is no repository identifier, no peer identity, and no origin field anywhere in a persisted object." | read: Prikk's page of non-goals |
| **Trust is local to a copy.** A maintainer key is adopted by an explicit act, in one repository; nothing is adopted from what arrives; the adopted set is "never a trust anchor for anyone else"; the record of adopting and retiring "never travels". | read: the trust and threat model |
| A copy's whole trust record can be written to a file and taken into a fresh repository. "Importing it is trusting it whole." | read: the command reference |
| An AUTHOR key cannot be retired or rotated today. Retiring one is in design for 0.72.0, and it is local to one repository. | read: the trust model, RFC 175, the roadmap |
| A statement that a new key continues an old one is designed (RFC 175, part K2b), needs both keys' signatures, and is deferred until somebody asks. | read: RFC 175 |
| A `RecognitionClaim` says that given patches were sealed into a given block, under the signer's key, and nothing more. | read: the data model |
| A patch id is the same in every repository that holds the patch, and is what to cite. A block id is local detail. | read: RFC 115 and its design |
| Prikk writes on Linux, macOS and Windows. | read: the platform reference |

**Measured**

| Fact | Known |
|---|---|
| Every read that regn starts works with a home that holds no file, where no key can be found: `--version`, `verify`, `trust maintainer list`, `log`, `tree`, `show` (RFC 003, section 7.2). So do `cat`, `status` and `sync pending`, which regn does not start in its first releases. | measured |
| `show <patch id>` reports one AUTHOR signature with its outcome, its key id and its full public key; the operations of the patch; and the text of a file that the patch created. It works for a sealed, a queued and a pending patch. | measured |
| When an author proposes and the receiving maintainer seals, the author's signature stays on the patch, and the block is sealed by the maintainer's key. | read (the guide), and measured |
| **In the author's own copy the same statement sits in a block that the author's own maintainer key sealed,** and that copy adopts that key. After the author takes the project's branch back, the block carries both seals, and `trusted_by` names one of them. | measured |
| `verify` reports each sealing key by its key id and an outcome, without the public key. The copy's list of adopted keys gives the public key of each id. | measured |
| **After a copy retired a maintainer key, `verify` still reports its seals as `sound`, and no command reports its public key.** | measured |
| A repository with no signing key can follow a branch from a bundle that carries the sender's signed records, verify it, and read signatures, seals and paths. It refuses to seal. | read (since 0.70.0), and measured |
| A branch that was received and not adopted can be verified and listed, and its patches shown. **`log --paths` refuses it.** | measured |
| An edit, a move and a deletion of a file are visible in `log --paths` as an operation on that path, with its patch. A commit takes every change of the working folder into one patch. | measured |
| `log` lists 20 blocks unless told otherwise, and says when it cut the listing short. | measured |
| A merge that Prikk proves safe is a block with two parents whose listing carries the operations of the merged patches. | measured |
| A symbolic link in the working folder makes `commit` refuse. | measured |
| A refusal is a JSON report with exit code 1, and its message can hold a path of the local machine. | measured |
| The same file text and message, committed by another person, gives another patch id. | measured |

**Measured on 2026-12-29, on Prikk 0.72.0, with a test tool of regn's own** (RFC 003, section 3.5). Prikk's own commands make no patch with a replaced signature or with two signers. For a replaced signature `show` names the new signer as `sound`. For two signers it names one. Two further observations were conveyed to the Prikk team, who confirmed them; their details are held back at the request of the Prikk team until a Prikk release corrects what they show.

**Designed, not released: `prikk remote` (Prikk's RFC 176, proposed and not frozen)**

| Fact | Known |
|---|---|
| `prikk remote pull` and `push` work by name over the user's own ssh; only what is missing travels; a long first pull arrives in parts; Prikk links no network library. | read: RFC 176 |
| Who may connect is ssh's question, and "everybody who can connect can read the whole repository". A server offers one repository as the forced command of a key. `remote` has no HTTP, no discovery of repositories and no background program. | read: RFC 176 |
| A server with no key can take the work of several people: whoever pushes signs one state that says "after what this server holds, comes my tip" (its "rule T"). | read: RFC 176 |
| Whether a repository on a server is created by hand is an open question there, with that leaning. Whether a signed change of trust travels with a pull is open too, and the leaning is to leave it out. | read: RFC 176, section 13 |

### 2.3 For each Prikk release

1. Read its changelog, above all the sections on upgrading and on changed output.
2. Install it beside the one in use.
3. Run regn's tests and its prepared records against it.
4. Repeat the measurements of section 2.2 that are marked *measured*.
5. Decide: widen the tested range, or name what must change in regn first.
6. Record the result here, with the date.

A Prikk release that changes a repository format is treated as a rule for operators, not only as a change of code.

### 2.4 Requests to Prikk

**The two requests to Prikk were conveyed by the owner on 2026-12-29**, in one letter that introduces regn and holds the measurement of that day. **Prikk's architect answered on the same day:** both are to come in Prikk 0.73.0, a release before `prikk remote`, and are not yet built. No design of regn waits for them. The requests to Planeter have not been made. The architect writes each request with its evidence, and the owner conveys it, or does not ([OQ-17](open-questions.md)).

| Request | Why | State |
|---|---|---|
| **For a patch, every AUTHOR signature:** key id, public key and outcome of each. Or an answer to the question "did this key sign this patch?". | The speaker of a statement is the key that its text names (UD-3). Today a second signature that sorts before it hides it, and regn must say *not judged*. | **Conveyed by the owner on 2026-12-29**, with the measurement on Prikk 0.72.0. **Answered:** to come in 0.73.0 as a list of every AUTHOR signature in `show`, `status` and `sync pending`; not yet built. The name of the field comes from Prikk with the release. |
| **The public key beside each sealing key id** that `verify` and `log` report, also for a key that the copy has retired. | A seal counts when the record names the sealing key, and a key is its public key (UD-8). Today regn takes the public key from the copy's list of adopted keys, which no longer holds a retired key. | **Conveyed by the owner on 2026-12-29**, in the same letter. Measured on 2026-12-28. **Answered:** to come in 0.73.0 in one place and not beside every seal: the list of maintainer keys names every key id that the repository has bound, with its public key. That serves regn. Not yet built. |
| **A published test file:** a bundle that holds a patch whose signature was replaced, and one with a second signature. | regn must show that it names no wrong speaker in the case that its model is built against (RFC 003, V-1). Prikk's commands cannot make such a patch; Prikk's own tests can. | **Dropped on 2026-12-29:** the architect made the test tool, and it is small. |
| Whether "these keys are one person" belongs to Prikk (RFC 175, K2b) or to regn. | Two mechanisms for one thing would confuse. The architect's leaning is regn. | A question for the owner, [OQ-6](open-questions.md). |

regn needs none of these to be safe: without the first two it says *not judged* more often, and without the third it tests the case with a tool of its own that is never part of the program. It needs no change to any Prikk format.

## 3. Planeter

Planeter is optional for regn. regn's first phase does not touch it.

| Fact | Known |
|---|---|
| The forge holds no history-signing key. | read: Planeter's README |
| Transport is HTTPS. ssh is not planned. | read: Planeter's README |
| A read API under `/api/v1`, described by an OpenAPI document that a test holds to the routes. Before Planeter's 1.0 it is treated as unstable, additive where possible. | read: its source and roadmap |
| Routes exist to fetch a repository as a bundle or an archive. | read: its source |
| The API lists no repositories and no accounts, and has no feed of events. A reader must be told each repository. Signed webhooks are planned. | read: its source and schedule |
| Who proposed and who reviewed is given as an account's handle, which is never changed and never reused. | read: its documents |
| Nothing in Planeter says that a Prikk key belongs to an account. | read: its documents |
| A repository that the caller may not read and one that does not exist get the same answer. | read: its documents |
| The forge exports a branch as a bundle without the sender's signed records. A copy fed from it holds a received branch, which Prikk's `log --paths` does not read. | read: its source; the refusal measured on Prikk 0.71.0 |
| Portable identity and federation are deferred until after Planeter's 1.0; portable identity "until a standard interoperates". | read: its roadmap |

These are read, not measured. They are measured when the forge connection is designed, in phase 3.

**Requests to Planeter** being prepared for that time: a way to learn of changes without asking for everything again (UD-5), a way for a person to show that a forge account is theirs (UD-6), and a documented way to feed a copy that holds no key (UD-9).

## 4. A sign-in provider

A host is an OpenID Connect client. The ecosystem's preferred provider is *sui-id*, which is itself before its 1.0. Planeter's documents record its limits as measured there. regn measures for itself when sign-in is designed, in phase 2.

## 5. How a change upstream reaches regn

| What changes | What regn does |
|---|---|
| A Prikk release | Section 2.3. |
| The design of `prikk remote` before its release | The architect reads each change of RFC 176 and notes here what it means for following. |
| A Planeter release | Read its changelog. Nothing more until phase 3. |
| An advisory against a version regn allows | The lowest version is raised, and the release notes say so. |

## 6. Standards that regn watches

regn builds on none of these today. They are read again at decision point 3. The state is as found on 2026-12-28.

| Standard | State | Why it is watched |
|---|---|---|
| ActivityPub 1.1 | First public working draft from the W3C on 2026-12-10. | Announcing between servers. |
| ForgeFed | Unfinished. One reference implementation; work on federation in one large forge goes slowly. | Forges that talk to each other. |
| Proposals for portable and signed objects in ActivityPub (FEP-ef61, FEP-8b32) | Drafts, with a few small implementations. | Data that moves between servers. |
| The AT Protocol | An IETF working group was chartered in March 2026. | Personal data repositories with indexing services, the pattern closest to regn's. |
| W3C Verifiable Credentials 2.0; Open Badges 3.0 | Published standards. | A form in which an acknowledgement could be exported. |
| The EU Cyber Resilience Act | Reporting duties for manufacturers began in September 2026. Most of the Act, and the duties of open-source stewards, apply from December 2027. | What the project and operators may owe. To be read by someone qualified. |
