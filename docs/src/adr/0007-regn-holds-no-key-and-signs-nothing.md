# ADR 0007: regn holds no key and signs nothing

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, principle 6 and non-goal NG-9; requirements SEC-1, SEC-5; threats T-17, T-20; invariant INV-1. |

## Context

Prikk's principle is that a secret never travels. Its guide warns never to run a command that reads a seed in a repository that somebody else wrote. Planeter is built so that the forge holds no history-signing key, and it states that a check in its CI holds the signing path out of the default build.

regn reads repositories that other people wrote, on people's machines and on hosts. A program that could sign for people, or a server that kept their keys, would be the best target in the system.

## Decision

1. **regn holds no private key of anyone**, on a person's machine or on a host.
2. **regn signs nothing.** It has no signing code.
3. **regn starts no Prikk command that reads a seed.** The tool writes a statement as a file; the person commits and seals with Prikk as a separate act of their own. **regn does not ask Prikk for a person's public key either:** the Prikk command that prints one derives it from the seed. The person gives the tool their public key.
4. **A host's machine holds no seed at all**, and Prikk runs there in a sandbox.
5. **A check that can fail holds this:** the list of Prikk commands that regn may start is fixed in one place, and a test fails on any other.

## Alternatives

- **The tool commits and seals for the person, on request.** One step less for the person. But the tool then starts a seed-reading command in whatever repository it is pointed at, and "regn cannot sign for you, even by mistake" stops being true and testable.
- **A host keeps people's keys**, so that people without Prikk can sign. The host becomes a keeper of everyone's identity. Non-goal NG-9.
- **A key of the host's own**, to sign what it observed. It would not sign for people, but it is a key on a server. It is not needed while there is one host, and it is an [open question](../project/open-questions.md) (OQ-8) for the time of many hosts.
- **Signing in the browser.** An [open question](../project/open-questions.md) (OQ-7). Not now.

## Consequences

- Writing a statement takes two commands: one of regn, one of Prikk. The tool prints the Prikk command that comes next.
- People without Prikk cannot make a signed statement. Their acts at a host are shown as acts at that host.
- A compromised host can hide and can lie about what it saw. It cannot make a statement count that names a key it does not hold: it would need that key's signature.
- The person types or pastes their own public key once for each statement that the tool writes. A wrong key is not found before the seal: `regn check` judges a statement only once a sealed block holds it. So the tool shows the key whole for the person to compare, and a statement with a wrong key reads *not judged*, never as somebody else's word. The person then writes it again, and the project removes the first.

## What would change it

A decision of the owner on OQ-7 or OQ-8. Either would be a new record, and neither would let regn sign for a person.
