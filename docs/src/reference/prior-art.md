# Prior art

| | |
|---|---|
| **Document** | The systems and standards that regn learned from: what each does, what regn takes, and what regn leaves. |
| **Status** | Written by the architect on 2026-12-28. Statements about the state of a standard are as found on that day. |
| **Not** | A survey. Only what shaped a decision is here. |

regn's rule is to interoperate before reinventing. This page says where it could, where it chose not to, and why.

## Ways of crediting contributors

| What | What it does | regn takes | regn leaves |
|---|---|---|---|
| **Activity grids on code hosting sites** | Count a person's activity by day, on one site. | That people want to see what they did, in one place. | The count, the tie to one site, and the limit to code. See [ADR 0004](../adr/0004-no-score-and-no-ranking.md). |
| **Lists of contributors kept in a repository**, with a symbol for each kind of work | A project names the people who helped, with kinds of work such as code, documentation, design, translation, review. Usually a file in the repository, changed through the project's ordinary review. | The record in the project's own repository, changed by the project's own process; kinds of work beyond code. | Names written into history without the person's act; no way to check who said so; no way to carry it elsewhere. |
| **Contributor role taxonomies in research publishing** | A fixed list of roles says who did what for a paper. | That a short, shared list of kinds of work makes credit comparable across projects. | A closed list. regn's is open, with a documented core. |
| **Community health metrics** | Measure projects: activity, responsiveness, diversity. | Nothing for the first phases. | Measuring people. |

## Signed statements and credentials

| What | What it does | regn takes | regn leaves |
|---|---|---|---|
| **W3C Verifiable Credentials 2.0**, and **Open Badges 3.0** built on them | An issuer signs a claim about a subject; a holder presents it; anyone verifies. | The roles: who says, about whom, checked by whom. A possible form for export at decision point 3. | A second set of keys and a signing stack of regn's own. See [ADR 0006](../adr/0006-records-live-in-prikk-history.md). |
| **Signed attestations for software supply chains** (in-toto statements, DSSE envelopes) | A signer attests a fact about an artifact, in a small signed envelope. | The discipline of naming a subject and a predicate, and of saying exactly what was attested. | The envelope: Prikk already signs. The word "attestation": Prikk uses it for something else. |
| **Transparency logs** | An append-only log that many can watch, so that a different history shown to different readers is noticed. | The idea for later: hosts that compare what they saw. | A log of regn's own now. |

## Identity

| What | What it does | regn takes | regn leaves |
|---|---|---|---|
| **Identity proofs between accounts and keys** | A person proves that a key and an account elsewhere are theirs by placing a statement in each that names the other. | The two-sided binding: each side names the other. | Public linking of all of a person's accounts as the aim. |
| **Key event logs** | An identity is the first event of a log; later events add and remove keys, each signed by a key that was valid before. | The leaning for the identifier of an actor: the first statement of a personal record, with later statements for keys. | Their infrastructure of witnesses and registries. |
| **Decentralized identifiers** | A common syntax for identifiers of many kinds. | A possible mapping for export. | A dependency on any one method. |
| **OpenID Connect** | Sign-in through a provider. | Sign-in, and nothing more. See [ADR 0012](../adr/0012-sign-in-is-not-signing.md). | Identity. An account is not an actor. |

## Networks

| What | What it does | regn takes | regn leaves |
|---|---|---|---|
| **ActivityPub**, and **ForgeFed** on top of it | Servers send activities to each other; ForgeFed adds the vocabulary of forges. ActivityPub 1.1 reached a first public working draft in December 2026; ForgeFed is unfinished. | The lesson that moderation between servers, identity tied to a server, and deletion as a mere request are hard, and should not be inherited without a need. | Federation as the foundation. See [ADR 0013](../adr/0013-many-hosts-by-copying-records.md). |
| **The AT Protocol**, and a code collaboration service built on it | A person's data lives in a signed repository that they can move; separate services index many repositories and build views. Standardization at the IETF began in 2026. | The pattern, which is regn's own: records at their owners, hosts as indexes that can be replaced. Also its choice to let records be deleted, which regn cannot copy and therefore answers with [ADR 0005](../adr/0005-only-the-person-attaches-a-name.md). | Its repositories, identities and tooling. regn's evidence is Prikk's. |
| **A peer-to-peer code collaboration network** that keeps issues, patches and identities as objects inside Git repositories | Collaboration data is stored and replicated with the code, signed by the participants' keys. | Confirmation that a version control system can carry collaboration data, and that identity can be a signed document in a repository. | Its network layer. Prikk is to have `remote`, which is designed for its 0.74.0 and not yet released. |
| **Early distributed social networks** | Many small servers instead of one company. | The warning that a network without people is empty, however sound. The first phase must be useful to one project alone. | |

## What regn does not find elsewhere

Three things were not found together in any of these, and they are why regn is a project of its own:

1. **The speaker and the basis of every statement, shown with it**, with what the basis does not mean.
2. **A name attached only by its bearer**, in a system whose records are signed and public.
3. **Acknowledgement by the project's own keys**, through the two acts that the version control system already has.
