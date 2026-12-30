# Architecture

| | |
|---|---|
| **Document** | The system architecture of regn: its parts, its boundaries, the alternatives that were weighed, and the status of each choice. |
| **Status** | **Proposed** by the architect on 2026-12-28. Each choice carries its own status: *established* (the owner or a shared rule decided it), *proposed* (it awaits the owner), or *open*. Section 3 also *needs validation*; it says by what. Section 3 was revised on the same day, before the first publication: a review showed that its first draft read more into Prikk's signatures than they say. |
| **Basis** | The [charter](../project/charter.md) and [Concepts](concepts.md). Prikk 0.71.0 as released, and its RFC 175 (accepted) and RFC 176 (proposed, not frozen). Planeter 0.15.0. The preliminary studies of December 2026. Two measurements on Prikk 0.71.0 on 2026-12-28. |
| **Not** | A program design. Crate interfaces, file formats and routes are designed in RFCs. |

## 1. In brief

**Signed statements live in Prikk repositories that their owners hold. Each statement names its speaker's key and its record, and a record names its own keys; Prikk's signatures are checked against those names. The `regn` tool writes and checks statements. A host follows many records and shows people and projects. regn itself signs nothing and holds no key.**

```text
     a person's machine                         a host (optional)
 +---------------------------+        +----------------------------------------+
 | regn, the tool            |        | regn, serving                          |
 |   writes statement files  |        |   follows records  -> copies, no key   |
 |   checks a record         |        |   host state: accounts, choices        |
 |   makes pages             |        |   observations: what it saw, and when  |
 |        | drives           |        |   projections: pages, search, graph    |
 |        v                  |        |        | drives, in a sandbox          |
 | prikk                     |        |        v                               |
 |   signs, seals, verifies, |        | prikk                                  |
 |   exchanges               |        |   reads and verifies only              |
 |        |                  |        +-------------------^--------------------+
 |        v                  |                            |
 | repositories with records +----------------------------+
 +---------------------------+   prikk remote over ssh, a forge over HTTPS, or a file
```

There are four classes of data, and the architecture keeps them apart:

| Class | Holds | Lives in | Who can change it | Rebuilt from |
|---|---|---|---|---|
| **Records** | Signed statements. | Prikk repositories, at their owners'. | Only those who hold the keys. | They are the origin. |
| **Host state** | Accounts, profile text, each person's choices, moderation, the records that are followed, and on whose word. | The host's database. | The person concerned, and the operator. | Nothing. It is backed up and can be exported. |
| **Observations** | What the host saw and when; what a forge reported. | The host's database. | Nobody rewrites one. New ones are added, and those about a deleted account are deleted with it. | Observing again; the times will differ. |
| **Projections** | Pages, search index, graph. | The host; or files that the tool wrote. | Nobody: they are computed. | Records, host state and observations. |

## 2. What the architecture must satisfy

These forces come from the charter. The alternatives below are weighed against them.

| ID | Force |
|---|---|
| F1 | Anyone can check a statement without trusting a host. |
| F2 | A project's acknowledgement rests on the project's own authority. |
| F3 | History cannot be changed silently. |
| F4 | A person's record moves with the person. |
| F5 | A person can end what they began, and personal data can be removed wherever regn controls it. |
| F6 | People who do not use command-line tools take part. |
| F7 | regn is useful with no host at all. |
| F8 | regn carries as little security-critical code of its own as it can. |
| F9 | Other systems can read what regn holds. |
| F10 | A small team can keep it running for years. |

## 3. The central decision: where signed statements live

**Status: decided by the owner on 2026-12-30, for the first records. Its validation goes on in phase 1** (section 3.5). Decision record: [ADR 0006](../adr/0006-records-live-in-prikk-history.md).

### 3.1 The options

- **A. A host's database is the record.** Statements are rows. The host is trusted. A person leaves with an export file. This is what the preliminary studies recommended as a first step: a central service first.
- **B. Signed documents of regn's own.** A statement is a small document in a signing envelope, as Verifiable Credentials or DSSE define one, signed by keys that regn manages. Hosts store and exchange the documents. The preliminary studies leaned this way for the long term.
- **C. Prikk history.** A statement is a file in a Prikk repository. Prikk signs it, seals it, verifies it and carries it.

Two further options were set aside early. *A federation protocol as the base* (ActivityPub objects as the record) makes the least settled part the foundation: ForgeFed is unfinished, ActivityPub 1.1 reached its first public working draft only in December 2026, and the proposals for portable, signed objects in that world are drafts with a few small implementations. *A global ledger* contradicts non-goal NG-11.

### 3.2 The comparison

No weighted score is given. Weights would be arbitrary, and a sum would hide which forces decide. The table says what each option gives and what it costs.

| Force | A: host database | B: regn's own signed documents | C: Prikk history |
|---|---|---|---|
| F1 check without a host | No. The host must be trusted. | Yes. | Yes, with Prikk and the record id. |
| F2 the project's authority | Accounts and roles at a host. | Needs a new registry of project keys, with rotation and revocation. | Prikk's maintainer keys seal. Which keys are the project's is said by the record itself, under rules of regn's own: Prikk's trust is local to each copy. |
| F3 no silent change | Only if the host adds a log. | Needs a log of regn's own. | Exists: signed, linked history. |
| F4 the record moves | By export and import, as far as hosts honour them. | Yes. | Yes. The record is a repository that the person holds. |
| F5 ending and erasing | Strongest: a host can delete. | A copy that left cannot be recalled. | A copy that left cannot be recalled, and history cannot drop one entry. |
| F6 people without tools | Strongest. | A key is needed to sign. | Prikk is needed to sign. Others take part through host state. |
| F7 no host | No. | Yes. | Yes. |
| F8 little critical code | Web security only, but everything rests on the host. | Weakest: signing, key storage, canonical form, rotation, a log and an exchange protocol would all be regn's. | Strongest: signing, key storage, canonical form, the log and exchange are Prikk's. regn keeps the rules that compare Prikk's reports with the signed text, and the rules for the keys of a record. |
| F9 readable by others | Through an API. | Strongest, with a standard envelope. | Through exports. |
| F10 lasting | One service that must not fail. | Much cryptographic code to keep safe. | Depends on Prikk, which is young and changes often. |

### 3.3 The argument for C

Three points decide.

1. **The keys that matter are Prikk's, and Prikk signs only its own objects.** The statements regn most needs are of the form "the key that signed these patches says …" and "the keys of this project say …". Prikk has no command that signs arbitrary bytes, and it should have none. To let those keys speak outside Prikk's objects, regn would have to read Prikk's private seed files, or give every person and project a second set of keys and bind it to the first. Either way adds a place where keys are confused, copied or stolen. In C the keys never leave Prikk.
2. **Prikk's two roles carry the two acts, once each is checked against the signed text.** A contributor signs a statement; a maintainer of the project seals it. Prikk documents this route. Its signatures alone do not say whose statement a file is, or which keys are a project's: an author's signature is kept beside the patch, and each copy of a repository chooses the keys that it adopts (section 3.4). So a statement names its speaker's key and its record, and the record's root names the project's keys. With those names inside the signed text, a reader gets both acts back from Prikk's reports. A measurement on 2026-12-28 confirmed what the reports contain.
3. **A host that holds no key cannot make anyone's word.** For a statement to count under a key, that key's signature is needed, and the host does not hold it. A host can hide a statement, can lie about what it saw, and can make a statement unjudgeable by adding a signature. Anyone can fetch the record and check. The host's projections can be thrown away and rebuilt. This is the ecosystem's own rule ("the forge holds no key") applied to regn.

C also gives option B's benefit for F4 and F7, and it adds no cryptography to regn (F8). That last point weighs most for a project that must stay safe with a small team.

### 3.4 What C costs, and how the cost is met

| Cost | How it is met |
|---|---|
| **Prikk's signatures say less than their names suggest** (F1, F2). An author's signature is not part of what identifies a patch, and the seal does not cover it: whoever passes a copy on can replace it or add one. A seal is no part of what identifies a block either, so the holder of a key can seal an old block later (threat model, RR-12). The keys that a copy adopts are its own choice: a contributor's working copy adopts the contributor's own key. A repository has no identity. Prikk states all three, and they are sound for a version control system. | The names stand in the signed text: the speaker's key and the record in each statement, the project's keys in the record's root. regn compares Prikk's reports with those names and never takes a name from a signature. Where the reports do not let it decide, it says *not judged*. Two requests to Prikk would reduce those cases ([Upstream](../project/upstream.md)). [ADR 0003](../adr/0003-a-speaker-and-bases-for-every-statement.md), [ADR 0016](../adr/0016-a-record-names-its-own-keys.md). |
| **The keys of a record are governed by rules of regn's own** (F8, F10). Prikk's record of which keys were adopted and retired stays in one copy and does not travel, so it cannot serve a reader elsewhere. | A small set of rules in one place of the code, tested with planted wrong inputs: the root names the keys, and a later *project* statement changes them if a key in force sealed it. A stolen key can name new keys; the way out is a new record. Thresholds are design question DQ-13. |
| **A reader must be given the record id** (F1). regn cannot tell a project's record from an imitation that carries the same name. | A project publishes its record id. regn shows it whole, and says on whose word it reads this record. |
| **Signed history is permanent** (F5). A sealed entry cannot be removed from a record, and a copy cannot be recalled. | Personal data stays out of signed history: a record names people by identifiers with no name in them. Names and profile text are host state. A statement is shown with its subject only after the subject accepts. The tool says what will be permanent before anything is published. The limit is stated openly. See [Privacy and consent](privacy.md). |
| **A person depends on the project for a withdrawal in the project's record** (F5). It reaches the readers of that record when a maintainer seals it. | A host stops showing a statement at the request of its speaker or its subject, without waiting for the project. The tool says so where a withdrawal is written. Whether a withdrawal may also stand in the person's own record is settled in the RFC on actors and keys. |
| **Signing needs Prikk** (F6). | People without Prikk are acknowledged by maintainers, and act through an account at a host: accepting, hiding, describing themselves. Their acts are host state, and regn shows them as such. |
| **Prikk is young** (F10). It promises no stable format or JSON output before its 1.0, and releases often. | regn names a lowest Prikk version and a tested range, checks every report's schema version, treats anything unknown as not passed, and repeats its measurements for each Prikk release. Everything that knows Prikk is in one crate. See [Upstream](../project/upstream.md). |
| **Other systems cannot read a Prikk repository** (F9). | Documented exports. Bridges to other networks are settled at decision point 3. |
| **A project whose source is not kept in Prikk** needs a small Prikk repository for its record. On 2026-12-28 this is true of the ecosystem's own projects as well: Prikk, Planeter and regn publish their source as Git repositories. | Accepted. A record is a folder of a Prikk repository, and that repository may hold nothing else. It costs a project one `prikk setup` and a place to keep the repository. Work recorded in other systems can later be shown as observations. |

The first draft of this section listed only the last five costs, and counted "a registry of project keys" as a cost of option B alone. The first three rows correct that. They do not change the choice: under B, regn would carry the same rules and the cryptography as well.

### 3.5 What would change this decision

The model in [Concepts](concepts.md) does not depend on C. If C fails, the fallback is B with a standard envelope. C fails if any of these is found:

- In ordinary use, Prikk's reports do not let regn decide whether the key that a statement names signed it, and Prikk declines to show what is missing.
- Prikk's reports or formats change so often, or so deeply, that a record cannot be kept readable.
- Decision point 2 shows that people without Prikk cannot take part in a way that they find fair.

RFC 003 carries the measurements. The results so far are in [Concepts](concepts.md), section 3.

## 4. The parts

### 4.1 Records

A project record and a personal record are ordinary Prikk repositories that follow regn's record format (RFC 002). Their owners hold them, back them up, host them where they like, and move them with Prikk's own commands.

### 4.2 The tool

`regn` is a command for a person's own machine. In the first phase it does three things, and they are the whole of the first phase:

- **Write.** It writes a statement file into a working copy. The person gives the record id and their own public key, and then commits and seals with Prikk. **regn never starts a Prikk command that reads a private key**, so it cannot sign for anyone, even by mistake.
- **Check.** It reads a repository's history through Prikk and reports the keys that the record names, every statement with its speaker and its bases, every contribution with its standing, and every fault of the record. One report is for people, one for programs.
- **Show.** It makes static pages from a checked record. A project can publish them anywhere.

### 4.3 A host

A host is the same program, serving. It adds what a tool on one machine cannot give: many records in one place, people without Prikk, each person's choices, and discovery. It is built in the second phase, after decision point 1.

| Part of a host | Does |
|---|---|
| **Following** | Keeps a copy of each followed repository with no signing key in it, updates it from its source, and has Prikk check it again. |
| **Observations** | Notes what was seen and when, and never rewrites a note. |
| **Accounts** | Lets people sign in through an OpenID Connect provider. An account is linked to an actor only by the person's act. |
| **Choices** | Holds what each person accepted, hid and wrote about themselves. |
| **Pages and a read API** | Show records, people and projects, each fact with its speaker and its bases. |
| **Operation** | Moderation, export, deletion, backup, and rebuilding the projections. |

## 5. Crates and layers

**Status: proposed.** RFC 001 created the workspace, with the crate `regn`. Each further crate arrives with the RFC that needs it.

| Crate | Holds | May depend on |
|---|---|---|
| `regn-json` | A small reader and writer for JSON, strict about what it accepts. It serves statement files and Prikk's reports. | nothing |
| `regn-model` | The vocabulary and the rules: statements, the keys of a record, bases, standing. No input or output. | nothing of regn |
| `regn-record` | The record format: reading, checking and writing statement files. | `regn-json`, `regn-model` |
| `regn-prikk` | Everything that knows Prikk: starting the command, reading its reports. **The only crate that starts `prikk`.** | `regn-json`, `regn-model` |
| `regn-i18n` | The words of every page, as data. No dependencies. | nothing |
| `regn-render` | Pages from a checked record. | `regn-model`, `regn-i18n` |
| `regn` (the command) | The tool, and later the serving mode. | all of the above |
| *later:* `regn-store`, `regn-store-sqlite` | Host state and observations, behind an interface of whole operations. | `regn-model` |
| *later:* `regn-follow` | Sources, copies and their checks. | `regn-model`, `regn-prikk`, `regn-store` |
| *later:* `regn-auth`, `regn-web` | Sign-in and authorization; pages and the read API. | the crates below them |
| *later:* `regn-planeter` | Reading a Planeter forge. | `regn-model` |

The rule of the layers: **a lower crate never depends on a higher one, only `regn-prikk` knows Prikk, and only one crate knows the database.** A check that reads the manifests holds the rule, and it is proven able to fail: the gate `layers`, which is built. One more rule is held by a lint: **shipped code starts a process in one place only**, the function of `regn-prikk` that starts `prikk` (RFC 001).

## 6. How regn uses Prikk

**Status: established** for the lowest version; **proposed** for the rest.

- **The CLI is the interface** *(proposed; it follows Prikk's own ruling)*. Prikk says that its command's output, as text and as `--format json`, is the interface to build on, and that its library crates are not a supported surface. regn links no Prikk crate.
- **Prikk 0.74.0 or higher** *(established: the owner, 2026-12-29; it was 0.73.0 until Prikk moved `prikk remote`)*. That release is to bring `prikk remote`: pulling and pushing by name over the user's own ssh. Until it is published, measurements run on the newest published release, and nothing that needs `remote` is built.
- **Reads only.** regn starts only Prikk commands that read or verify, and, on a host, commands that bring history into a copy that holds no key. It never starts a command that reads a seed.
- **Checked against the text.** regn asks Prikk whether a key that the signed text names signed or sealed. It never takes a name from a signature.
- **History, not the working folder.** What regn reports about a record comes from history as Prikk reports it. Where a listing is cut short, a block comes without its operations, or a path is not resolved, the check stops: regn says that it could not run, and judges nothing. That is not a fault of the record, and never a pass.
- **Reports are checked.** regn reads the `schema_version` of every report, accepts the versions it was tested with, and stops with a clear message on any other.
- **Unknown is not passed.** Prikk's sets of values are open by its contract: a new outcome may appear. regn carries an unknown value as text, shows it as unknown, and never counts it as a pass.
- **Public keys, not key ids.** regn compares, stores and shows full public keys. A key id that one copy uses for two keys is judged as unknown.
- **Machine paths stay inside.** Prikk's reports and refusals name paths of the local machine. regn never copies Prikk's free text into its own reports, and never shows or stores such a path where others can read it.
- **Bounded.** Every call has a limit on its time and on the size of what regn reads from it, and Prikk's own bounds on what it accepts are set. On a host the sandbox also limits memory.

## 7. Sources: how a repository reaches a reader

A reader, whether a person's tool or a host, ends with the same two things: **a local copy that Prikk has verified, and a record id that somebody gave.** A host's copy holds no signing key. There are four ways to get a copy, and on 2026-12-28 they do not give the same.

| Source | How | What the copy gives |
|---|---|---|
| **A local path** | The repository is already on the machine. | Everything that regn reads. *Measured.* |
| **A file** | A bundle or an archive that someone handed over; Prikk imports it. | With a bundle that carries the sender's signed records, taken into a copy that adopts the sealing keys: everything, also in a copy with no key (Prikk 0.70.0 or higher). *Measured.* Without those records the branch is *received*: see the last row. |
| **A Prikk remote, over ssh** | `prikk remote pull <name>`. Only what is missing travels, a long history arrives in parts, and a dropped connection keeps what has arrived. | As designed in Prikk's RFC 176, for 0.74.0. *Not released; to be measured.* |
| **A forge, over HTTPS** | Planeter serves bundles and archives through its transport routes. Planeter does not plan ssh. | Planeter 0.15.0 sends a bundle without the sender's signed records, so the copy holds a *received* branch. Prikk verifies such a branch, lists its blocks and shows its patches, and refuses to list its operations by path. regn's way of reading does not work on it as it stands: design question DQ-14, and a request to Planeter (UD-9). It concerns phase 3. |

**The role of `prikk remote`.** A host follows many repositories and looks at each again and again. With bundles, the whole history travels every time. `prikk remote` sends the difference and resumes after a break, without any network code in regn. The owner set Prikk 0.74.0 as the lowest version and named `remote` with it. The architect reads the reason as this: following is built on `remote`. RFC 176 is designed and not frozen, so everything regn builds on `remote` is confirmed against the release when it is published.

What `remote` needs, as designed, shapes how regn can use it:

- **It is ssh between two sides that arranged it.** Who may connect is ssh's question, and everybody who can connect can read the whole repository. A server offers a repository as the forced command of a key. The design has no HTTP and no discovery of repositories. The architect reads this as: a record that anyone at all may read is not offered through `remote`.
- **It works in both directions.** A host can *pull* a record from where its owner keeps it. Or a person can *push* their record to a host: the design lets a server with no key take the work of several people. Which of the two regn's hosts use, or both, is design question DQ-11.
- **A record that everyone may read** is therefore reached through a forge over HTTPS or as a published file. Phase 2 has the file. The forge waits for phase 3 (DQ-14, UD-9).
- **In the first phase regn starts no `remote` command.** The tool reads repositories that are already on the machine. A person brings a record there with Prikk, by `remote` or from a file.

**Which record, and on whose word.** Nothing is trusted on arrival. A reader is given a record id: by the person at their own machine, by whoever registered the record at a host, or by a project's published page. regn records who, and shows it as the basis *record as told*. From the record id everything else follows: the root names the keys, and the signed text names every speaker.

**What a copy adopts is a mechanism.** Prikk checks a seal only for a key that the copy adopts, so a copy can judge a record only if it adopts the keys that the record names. regn reports both differences, and what each means: a key that the record names and the copy does not adopt ("Prikk has not checked its seals here"), and a key that the copy adopts and the record does not name ("its seals say nothing about this project"). The tool changes nothing in a repository. How a host's copy comes to adopt the keys of a record is part of the RFC on following.

**Outbound connections are a risk of their own.** A host that connects where its users tell it can be turned against its own network. The operator decides which destinations are allowed. This is threat T-18 in the [threat model](threat-model.md).

## 8. Identity

**Status: open.** [ADR 0014](../adr/0014-an-actor-is-not-an-account-and-not-a-key.md) proposes the separation of actor, key and account. The identifier of an actor is not decided.

| Option | The actor is | Survives a change of key | Survives a change of host | Cost |
|---|---|---|---|---|
| a key | one public key | no | yes | None to build. The first lost key ends the identity. |
| a name at a host | an account at one host | yes | only with that host's help | The host becomes an authority. A closed host ends the identity. |
| **the first statement of a personal record** | the patch that began the record; later statements add and end keys, two-sided | yes | yes | Rules for adding and ending keys must be designed. Losing every key ends the identity. |
| an external identifier method | whatever that method says | depends | depends | A dependency on that method's infrastructure. |

**The architect's leaning:** the third for actors with keys, and an identity held by a host for actors without, with a move from the second to the first by binding a key. A name at a host is then a label that the host gives, as a key id is a label. An external method can be mapped onto this later. This goes to an RFC of its own.

## 9. The host, in outline

Each line is **proposed**, and each has a decision record that names the alternatives. None is built before decision point 1.

| Choice | Proposed | Decision record |
|---|---|---|
| Shape | One program in clearly separated modules. No microservices, no message broker, no cluster manager. | [ADR 0010](../adr/0010-one-program-sqlite-first.md) |
| Storage | SQLite by default, behind an interface made of whole operations. Another database only when a real host needs one. | [ADR 0010](../adr/0010-one-program-sqlite-first.md) |
| Pages | Rendered on the server. They work without scripts. A strict content security policy. | [ADR 0011](../adr/0011-pages-rendered-on-the-server.md) |
| Sign-in | An OpenID Connect client. Accounts are keyed by issuer and subject, never by e-mail. | [ADR 0012](../adr/0012-sign-in-is-not-signing.md) |
| Authorization | One function that every route asks, and that denies by default. | RFC of the host |
| Prikk on a host | Started in a sandbox, with no seed on the machine. | [ADR 0007](../adr/0007-regn-holds-no-key-and-signs-nothing.md) |
| Read API | Described by a published OpenAPI document; one shape for every error. | RFC of the host |

## 10. Ways to run it

| Way | What runs | Status |
|---|---|---|
| **No host** | `regn` and `prikk` on a person's machine. Pages are static files. | First phase. |
| **One's own host** | One program, one database file, `prikk` in a sandbox, behind a reverse proxy that ends TLS. Linux. | Second phase. It is the first-class way. |
| **A host run for others** | The same program and the same records. It adds duties, not features: answering for personal data, handling abuse, being available. | A decision of the owner at decision point 2. No feature exists only there. |

**Not targets:** platforms that cannot start a subprocess or keep files, such as serverless edge runtimes. regn's checks are Prikk's, and Prikk is a command. A cache in front of a host is unaffected. Clusters and several regions are not targets either.

## 11. Many hosts

The charter says *potentially federated*. The architecture reads this as three separate things, and builds them in this order.

1. **Records are already not tied to a host.** Any host can follow any record that it can reach, and two hosts that hold the same history of one record, with the same signatures, and that adopt the keys that the record names, derive the same statements and the same signed bases from it, because the record names its own keys. A host that holds less says *not judged*, and never more. This needs no protocol between hosts. It follows from section 3.
2. **Hosts may exchange what only they hold:** the public part of a profile, their observations, their decisions to hide something. This needs a design: whose word each item is, and how a host can vouch for its own word without holding a key that could sign for people.
3. **Other networks may be bridged:** announcing through ActivityPub or ForgeFed, exporting credentials, exposing data in the way of the AT Protocol.

Step 1 costs nothing more than keeping host-assigned identifiers out of signed records. Steps 2 and 3 are settled at **decision point 3**, when a second operator with a real need exists and the standards have been read again. Decision record: [ADR 0013](../adr/0013-many-hosts-by-copying-records.md).

## 12. Technology

| Choice | Status | Note |
|---|---|---|
| Rust, 2024 edition | established | A shared rule of the owner's projects. |
| Apache-2.0 | established | A shared rule of the owner's projects. |
| Prikk 0.74.0 or higher | established | The owner, 2026-12-29. Section 6. |
| Prikk through its CLI only | proposed | Prikk rules that its CLI is the interface to build on. Section 6. |
| Documentation as an mdBook | established | A shared rule of the owner's projects. |
| No cryptography in regn | proposed | It follows from section 3. |
| A strict form of JSON for statement files, read by code of regn's own | accepted with RFC 002, 2026-12-30 | regn must read JSON in any case, since Prikk's reports are JSON. TOML and a general JSON library are the alternatives; RFC 002 weighs them. |
| Lints as errors; no `unsafe`; the common ways in which shipped code ends the program unasked are taken away by lints; a defect of regn ends with one fixed message and exit code 1 | **built**, RFC 001 | Prikk's workspace lints are the starting point. RFC 001 adds to them, and its gate `proof` shows every one of them to fail on a planted fault. The lints do not take away every way: RFC 001, section 7.3, says what else holds the rule that shipped code never panics on input. |
| Dependencies: each one measured, justified and locked; no standing exception to an advisory | **built**, RFC 001 | As Planeter's dependency policy does. The policy and its two ledgers are on the page [Dependencies](../project/dependencies.md). |
| Templates compiled into the program, for pages | proposed | The same templates serve the tool and the host. |
| An HTTP server library, an async runtime, SQLite bindings, an OpenID Connect client | proposed for the second phase | Chosen by measurement in the RFC of the host. Planeter's choices are the starting point, to share review knowledge. |
| A reactive web framework compiled to WebAssembly | not proposed | See [ADR 0011](../adr/0011-pages-rendered-on-the-server.md). |
| Linux for hosts; Linux, macOS and Windows for the tool | proposed | The tool follows Prikk's platforms. |

## 13. What changed from the preliminary studies

The studies were written before the project had a name, against Prikk 0.68.0 and Planeter 0.13.0. The owner's assignment says of them: "Refine them where necessary rather than treating every preliminary idea as an established decision." This table says what was kept and what changed.

| The studies said | This architecture says | Why |
|---|---|---|
| Start with a central web service; design it in modules. | Start with the record and the tool; the host is second. | The record is what lasts. A central service first would make the host the origin of the data, and portability cannot be added afterwards. |
| Sign statements in a general envelope (COSE, JWS or DSSE). | Prikk signs. regn has no envelope. | Section 3.3. |
| An event ledger in a database, with projections that can be rebuilt. | Prikk history is the ledger. Projections that can be rebuilt are kept. | Section 3. |
| A detached "contribution snapshot" that refers to a block. | Statements cite patches. | Prikk states that the patch id is stable across repositories and is what to cite, and that a block id is local detail. |
| Bind identities with OpenPGP among other ways. | Not in the first model. | Prikk decided against OpenPGP inside Prikk (its RFC 175), and the OpenPGP world is divided between two incompatible lines. A binding is made with the key that is being bound. |
| Evidence levels, from native signature to peer endorsement. | Bases, each with what it means and does not mean; no level is "higher". | A ladder suggests a score. Bases name checks. |
| "Recognition" for crediting people. | *Acknowledgement.* | Prikk uses "recognition" for something else. |
| Axum with Leptos, rendered on the server and hydrated. | Pages rendered on the server, no script required. | [ADR 0011](../adr/0011-pages-rendered-on-the-server.md). |
| Cloudflare Workers and D1 as a later target, after tests of equal behaviour. | Not a target. | Section 10. |
| The ActivityPub actor model as the shape of identity. | Undecided until decision point 3. | Section 11. |
| A relay and a moderation console for federation. | Moderation on one host first. | Federation is not built yet. |
| Prikk has no rotation of AUTHOR keys. | Still true on 2026-12-28. Retiring an AUTHOR key is in design for Prikk 0.72.0, and it is local to one repository. | Read from Prikk's roadmap and RFC 175. |
| Planeter 0.13.0; Prikk 0.68.0. | Planeter 0.15.0; Prikk 0.72.0 released, 0.74.0 as the lowest version. | Both moved. Prikk 0.61.0 to 0.69.0 are affected by a published advisory about forged signatures under a retired key. |

## 14. Open design questions

These belong to the architect and are settled in RFCs. Questions that belong to the owner are in [Open questions](../project/open-questions.md). **DQ-1, DQ-2, DQ-3 and DQ-5 are settled:** the owner accepted RFC 002 on 2026-12-30. So is the first rule of DQ-13.

| ID | Question | Leaning | Settled in |
|---|---|---|---|
| DQ-1 | The format of a statement file. | A strict subset of JSON. | RFC 002 |
| DQ-2 | Where a project record sits: a folder of the project's repository, a branch of it, or a repository of its own. | One rule for all: the folder `.regn/` at the root of one branch of a Prikk repository. The repository may hold the project's source as well, or nothing else. | RFC 002 |
| DQ-3 | The exact form of a statement's identifier, and of a record's. | The creating patch's id and the file's name. The record id is the statement id of the root. | RFC 002 |
| DQ-4 | The identifier of an actor. | Section 8. | RFC on actors and keys |
| DQ-5 | The core list of kinds of work, and how it maps to existing lists. | A short core, open for more. | RFC 002 |
| DQ-6 | How a record names a person who has neither a key nor, yet, a host; and how a statement that names nobody comes to be linked with a person at a host, so that nobody can claim it by asking. | Undecided. The first format says *unnamed*. The leaning for the link: from both sides, the project points and the person accepts, as host state. | RFC on actors and keys |
| DQ-7 | How a host's copy comes to adopt the keys that a record names, also after the record changed them. | The record says which keys; the host adopts exactly those, by an act that its log shows. | RFC on following |
| DQ-8 | Outbound HTTPS from a host: a confined subprocess, or a client inside the program. | A confined subprocess, as Planeter's server does. | RFC on following |
| DQ-9 | The lowest Rust version, and the pinned toolchain. | 1.85, as Prikk's: whoever can build Prikk can build regn. One pinned compiler for developers, CI and releases. | RFC 001 |
| DQ-10 | A patch on which Prikk reports a signer other than the key that the statement names. | *Not judged*, until Prikk shows every signer. | RFC 003 |
| DQ-11 | The direction of following over `prikk remote`: a host pulls records from their owners, people push their records to a host, or both. | Undecided until `remote` is released and measured. Pulling needs no way in to a host; but to pull over ssh, a host must hold a secret of its own that every place which it follows trusts, and a host that is pushed to holds none. Pushing makes a person's own machine the origin, and moving to another host one command. | RFC on following |
| DQ-12 | Where a host's credentials for its sources are kept: an ssh identity, a token of a forge. | In the operator's own configuration, never in regn's database. | RFC on following |
| DQ-13 | What a record does when one of its keys is lost or stolen: more than one key to change the keys, a waiting time, a way to end a record. | The first rule is decided: the first format lets any one key in force change the keys, and says so (the owner, 2026-12-30). The rest is undecided. Examined on 2026-12-30: several seals on one block are not a sound rule, because a seal can come later; agreement as statements in the history looked sound, and it is a change of the format (RFC 002, sections 13 and 14). RFC 004 then designed it and found its limit: a statement is a key's own only by a seal, so a late seal can still change a record backwards. | RFC 002 for the first rule; RFC 004, proposed, for agreement by several keys: the owner decides on its rule before the build of 0.4.0; the RFC on actors and keys for the rest |
| DQ-14 | Reading a branch that a copy received and did not adopt, as a copy fed from a forge holds it. | One way of reading for every sort of copy, if its cost allows; else a second way for received branches. Until then regn refuses such a branch in plain words. | RFC on following |
