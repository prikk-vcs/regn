# ADR 0012: Sign-in is not signing

| | |
|---|---|
| **Status** | Proposed. It concerns phase 2 and is confirmed by the RFC of the host. |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, principle 6; requirements INT-5, SEC-10, PRV-3, PRV-6, CAP-9. |

## Context

A host needs to know who is acting when a person accepts a statement or writes their profile. That is sign-in. A statement needs a signature that anyone can check. That is signing. They are easy to blur: "Alice is signed in" and "Alice signed this" sound alike and mean different things.

The preliminary studies said the same: a sign-in through OpenID Connect is not a signature. Planeter links an account to a sign-in provider by issuer and subject only, and never by e-mail.

## Decision

1. **A host is an OpenID Connect client.** It keeps no password store of its own by default.
2. **An account is keyed by the issuer and the subject** that the provider gives. **No e-mail address is stored**, and none is used to find, link or merge anyone.
3. **An account is not an actor and not a key** ([ADR 0014](0014-an-actor-is-not-an-account-and-not-a-key.md)). A person links their account to an actor by an act of their own.
4. **An act by a signed-in person is never shown as a signature.** Its basis names the account and the host: "accepted, by their account at this host".
5. **A host with no provider** can have accounts that its operator makes. The design of that belongs to the RFC of the host.

## Alternatives

- **Passwords kept by the host.** Every host would guard a password store, and resetting a password needs a second channel, usually e-mail, which brings addresses into host state.
- **Passkeys kept by the host.** Better than passwords, and still an authentication system of regn's own to build and guard. A provider can offer them.
- **Signing in by proving a Prikk key.** Elegant for people with keys, and useless for people without, who are the reason accounts exist. It may be added beside the provider later.
- **A link sent by e-mail.** It needs addresses and a mail system.

## Consequences

- An operator needs a provider, or uses accounts made by hand.
- A person's identity at the provider and their actor in regn stay two things. Leaving a provider does not lose the record.
- Whether the provider's name for a person is shown, and how, is the person's choice.

## What would change it

Evidence in phase 2 that operators of small hosts cannot be expected to run or find a provider.
