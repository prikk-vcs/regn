# ADR 0013: Many hosts by copying records; protocols at a decision point

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, principle 8 and non-goal NG-10; requirements CAP-21, CAP-22, STD-4; deferred items DEF-1, DEF-2, DEF-4. |

## Context

The owner's purpose says *potentially federated*. The preliminary studies leaned on ActivityPub and ForgeFed for the long term and advised a decision point before building federation.

On 2026-12-28 the ground looked like this. ForgeFed is unfinished. ActivityPub 1.1 reached its first public working draft that month. The proposals for portable and signed objects in that world are drafts with a few small implementations. The AT Protocol entered standardization at the IETF in 2026. Planeter defers federation and portable identity until after its 1.0, "until a standard interoperates".

With records in Prikk repositories ([ADR 0006](0006-records-live-in-prikk-history.md)), part of what federation is for is already there without any protocol: a record does not belong to a host.

## Decision

"Many hosts" is three things, taken in this order.

1. **Records are not tied to a host, from the start.** Any host can follow any record that it can reach. Two hosts that hold the same history of the same record id, with the same signatures, and that adopt the keys that the record names, derive the same statements and the same signed bases, because the record names its own keys ([ADR 0016](0016-a-record-names-its-own-keys.md)). A host that holds less says *not judged*, and never more. What they were told and what they observed stays each host's own. To keep this true, **no identifier that a host assigns goes into a signed record.** A person who has no key is not named in a record at all: the link between a statement and that person is host state, and it is that host's word ([ADR 0006](0006-records-live-in-prikk-history.md), point 7).
2. **Exchange between hosts** of what only they hold, such as the public part of a profile, observations, and decisions to hide something, **is not built before decision point 3.**
3. **Bridges to other networks are not built before decision point 3.**

At decision point 3 the architect brings a real need of a second operator, the standards read again, and for each thing a host would send, whose word it is and how the receiver checks it.

## Alternatives

- **Federation first, on ActivityPub.** The least settled part would become the foundation, and regn would inherit the open problems of that world: moderation between servers, identity bound to a server, and deletion that is only a request.
- **The model of the AT Protocol, adopted whole.** Its pattern is the closest to regn's: data in repositories that people hold, and services that index them. But its repositories, identities and tooling are its own, and regn's evidence is Prikk's.
- **Never more than one host.** It would give up the charter's word.

## Consequences

- A person can already move their signed record: it is a repository. What does not move by itself is host state. Export and import between hosts is part of phase 4.
- A person without a key is tied to a host until they bind a key: what links them to a statement does not travel with the record.
- regn has no presence in other networks for now.

## What would change it

A second operator with a real need, earlier than expected; or a standard for exchange between forges and their companions that settles and that Planeter adopts.
