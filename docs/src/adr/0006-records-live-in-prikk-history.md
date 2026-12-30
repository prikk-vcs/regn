# ADR 0006: Signed records live in Prikk history

| | |
|---|---|
| **Status** | Established for the first records. Its validation goes on in phase 1: *What is not yet validated* names what is missing, and *What would change it* names what would end it. |
| **Date** | 2026-12-28. Decisions 2 to 4 were rewritten the same day, before the first publication, after a review. |
| **Decided by** | The owner, on 2026-12-30, in answer to [OQ-1](../project/open-questions.md), and with the acceptance of RFC 002. The owner accepted with it residual risk RR-12 of the [threat model](../design/threat-model.md), until Prikk ends it. What `prikk remote` does for regn stays open ([architecture](../design/architecture.md), DQ-11). |
| **Concerns** | The charter, principle 4; the [architecture](../design/architecture.md), section 3; requirements SEC-1, SEC-2, SEC-12, SEC-13, INT-1, INT-4, CAP-4, CAP-5. |

## Context

regn needs statements that anyone can check without trusting a host, that a project can acknowledge on its own authority, that cannot be changed silently, and that move with their owner. It must get them with as little security-critical code of its own as possible, because a small team has to keep it safe for years.

The preliminary studies proposed a central service first, and for the long term signed documents in a general envelope, kept in an event ledger in a database.

On 2026-12-28 the owner set the Prikk to develop against: the release that is to bring `prikk remote`, pulling and pushing a repository by name. That was 0.73.0, and it is 0.74.0 since 2026-12-29, when Prikk moved `prikk remote`.

Prikk's signatures have a precise and narrow meaning, which its reference states. An AUTHOR signature is kept beside the patch and is continuity under a key id. A MAINTAINER seal is checked against the keys that one copy adopts, and "the adopted set is an admission filter for what this repository keeps, never a trust anchor for anyone else". A repository has no identity. regn builds on what these things are, not on what their names suggest.

## Decision

1. **A signed statement is a file in a Prikk repository,** in the folder of the record.
2. **Saying is an AUTHOR signature, checked against the text.** The statement names its speaker's key, and the speaker counts when Prikk reports that key's signature on the patch that created the file ([ADR 0003](0003-a-speaker-and-bases-for-every-statement.md)).
3. **Acknowledgement is a seal, checked against the record.** A contribution statement is acknowledged by a project when a MAINTAINER key that the record names sealed it ([ADR 0016](0016-a-record-names-its-own-keys.md)).
4. **A statement is written once,** is cited by the patch that created it and by its file's name, and belongs to the one record that it names.
5. **regn adds no signature, no envelope and no ledger of its own.** Prikk signs, seals, verifies and carries. What regn adds is names in the signed text, and rules that compare Prikk's reports with them.
6. **A host is an index.** It keeps copies with no signing key in them, and everything it computes can be built again.
7. **What is not signed lives in host state:** names, choices, and the acts of people who have no key.

## What was measured

On 2026-12-28, on the published Prikk 0.71.0, with throwaway keys. Every read that a result below rests on was started with an empty home:

| Question | Result |
|---|---|
| Does `show` report, for the patch that created a statement file, a signature with its full public key, and the file's text? | Yes. |
| A contributor proposes a statement by the route that Prikk documents; a maintainer seals it. Is the contributor's signature still on the patch, and is the block sealed by the project's key? | Yes. |
| In the contributor's own copy, which key sealed the block before the project did? | The contributor's own maintainer key, which that copy adopts. |
| Does a copy with no signing key pass `verify` and read the same signatures, seals and paths? | Yes. It refused to seal. |
| Is a later edit, move or deletion of a statement file visible, with the patch that made it? | Yes. |
| After a copy retired a maintainer key: do its seals still verify, and is its public key still reported? | They verify. The public key is no longer reported by any command. |

## What was read, and not measured

Prikk's reference: signatures are outside an object's id; a patch signed again by another key "verifies perfectly"; two signers of the same content become one stored object; `show` names one signer. Prikk's own commands gave another patch id for the same text committed by another person, so a patch with a replaced or a second signature could not be made that way. On 2026-12-29 a test tool made both, and they were measured (RFC 003, section 3.5).

## What is not yet validated

| Item | How it is settled |
|---|---|
| A patch with a replaced signature, and one with a second signature. | A test tool makes them; regn's rule must refuse both. RFC 003. **Measured on 2026-12-29: it does** (RFC 003, section 3.5). |
| Whether a given key signed a given patch, where Prikk names another signer. The public key of a sealing key that a copy retired. | A request to Prikk. Until then: *not judged*. |
| `prikk remote`: its reports and its refusals. It is designed and not released. | Measure on 0.74.0. |
| Cost for records and code histories of real size. | Measure; set limits. |
| Platforms other than Linux. | Measure in CI. |

RFC 003 carries all of these.

## Alternatives

The comparison against ten forces is in the [architecture](../design/architecture.md), section 3. In short:

- **A host's database as the record.** A reader must trust the host; a person leaves only as far as an export is honoured; regn is useless without a host. It is the strongest option for erasing and for people without tools.
- **Signed documents of regn's own.** Checkable and portable, readable by other systems if a standard envelope is used, and the signature covers the name of the signer by construction. But the keys that matter are Prikk's, and Prikk signs only its own objects: regn would have to read Prikk's private seeds or introduce a second set of keys. It would also have to build and guard signing, key storage, a canonical form, rotation, a log and an exchange protocol.
- **A federation protocol as the base.** It makes the least settled part the foundation.

## Consequences

- **Permanence.** What is sealed and fetched by others cannot be recalled. [ADR 0005](0005-only-the-person-attaches-a-name.md) answers it.
- **Signing needs Prikk.** People without it act through a host, and their acts are host state.
- **Dependence on a young Prikk.** regn names a lowest version and a tested range, and repeats its measurements for each Prikk release.
- **A project that does not use Prikk** needs a small Prikk repository for its record.
- **No cryptography in regn.** Its security-critical code is how it starts Prikk, how it reads Prikk's reports, and the rules that compare them with the signed text.
- **regn keeps rules of its own for the keys of a record,** because Prikk's trust is local to each copy. They are few, and [ADR 0016](0016-a-record-names-its-own-keys.md) states them. The first draft of this record counted them as a cost of the alternatives only. That was wrong.
- **What a host can and cannot do.** It cannot make a statement count that names a key it does not hold: it would need that key's signature. It can withhold. It can hide a speaker by adding a signature, and the statement is then *not judged*.
- **A person depends on the project** for a withdrawal in the project's record to reach readers: a maintainer must seal it.

## What would change it

Any of the three findings in the [architecture](../design/architecture.md), section 3.5. Before the owner decided, the first was put to the test: Prikk's reports did not let regn judge every statement, the owner conveyed the request, and Prikk answered that the missing report is to come. In every measured case regn's rules gave no wrong answer: where they could not decide, they said so. The second finding is the one to watch: Prikk changes fast and promises no stable format before its 1.0. The model in [Concepts](../design/concepts.md) does not depend on this decision; the fallback is signed documents in a standard envelope.
