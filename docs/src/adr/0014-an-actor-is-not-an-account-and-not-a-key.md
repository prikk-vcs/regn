# ADR 0014: An actor is not an account and not a key

| | |
|---|---|
| **Status** | Proposed. The identifier of an actor is open. |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, principle 3; [Concepts](../design/concepts.md), section 6; requirements CAP-7, CAP-9, CAP-12, SEC-3, PRV-3, PRV-4, EV-9; threats T-4, T-10, T-11. |

## Context

Three things are called "identity" in the systems around regn, and they are different.

- **A key.** Prikk says that a key id is a name and not an identity, and that one person on two machines is two authors whom nothing joins.
- **An account.** Planeter has accounts on one forge. Nothing there says that a Prikk key belongs to an account.
- **A person**, who may want one name at work and another in a community, and who may be a person, a group, or an automated agent acting for someone.

A system that treats any two of these as one will, sooner or later, show one person's work as another's, or show two personas as one person.

## Decision

1. **An actor is who a statement is by or about.** It is a person in one persona, a group, or an automated agent.
2. **An actor is not a key.** An actor may have several keys, and they change. A key is tied to an actor by a **binding that both sides make**: the actor's record names the key, and the key signs the naming. One side alone counts for nothing.
3. **An actor is not an account.** An account is a sign-in at one host. A person links an account to an actor by an act of their own.
4. **A person may have several actors.** regn does not link them and offers nothing that reveals the link.
5. **Nothing is linked by guessing**, and never by an e-mail address.
6. **An automated agent is an actor of its own sort.** Its record says so and names the actor who answers for it.
7. **A person without a key is an actor whose identity a host holds.** A record does not name such a person: what links them to a statement is host state. The identity becomes portable when the person binds a key.

## What is open

**The identifier of an actor**, so that the identity survives a change of keys and a change of host. The options are in the [architecture](../design/architecture.md), section 8. The architect leans to the first statement of the actor's personal record, cited by its patch, with rules for adding and ending keys. An RFC on actors and keys settles it, together with:

- how a personal record names its own keys, as a project record does ([ADR 0016](0016-a-record-names-its-own-keys.md)), and whether one key may change them alone;
- how a statement that names nobody comes to be linked with a person at a host, so that nobody can claim it by asking;
- how keys are added and ended, and what a reader concludes from a statement signed after a key was ended;
- how a maintainer key, which signs seals and not patches, makes its side of a binding;
- how a record names a person who has neither a key nor, yet, a host;
- groups;
- where "these keys are one person" lives, in regn or in Prikk ([OQ-6](../project/open-questions.md)).

## Alternatives

- **The key is the identity.** Nothing to build. The first lost machine ends a person's identity, and a second machine is a second person.
- **The account is the identity**, as a name at a host. Familiar. The host becomes an authority over who a person is, and a closed host ends the identity.
- **One actor for each person, enforced.** It would need proof of personhood, and it would forbid personas. Non-goal NG-2.

## Consequences

- There are three words where many systems have one. The glossary fixes them, and pages show the difference only where it matters.
- A binding takes two steps. That is the price of nobody being able to claim another's key.
- Losing every key of an actor ends that identity, unless the design of the open point adds a way back.

## What would change it

Nothing in the separation. The open point is settled by its RFC.
