# ADR 0003: A speaker and bases for every statement

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-28. Decision 2 was rewritten the same day, before the first publication, after a review. |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, principle 2; requirements EV-1 to EV-6, EV-8, EV-10 to EV-12, SEC-2; threats T-1 to T-3, T-9, T-24. |

## Context

A system that shows what people did is trusted for what it shows. The quickest way to lose that trust, and to harm people, is to show more than was checked: a signature as a person, a person's own word as a project's, a date as a proof.

Prikk and Planeter are strict about this in their own fields. Prikk says that `sound` is continuity and never identity, and that verifying is not trusting. Planeter says that a forge's approval is not Prikk's verification. regn stands on both and must not blur what they kept apart.

Prikk is also precise about what an author's signature is. Its reference says that signatures are kept outside what identifies an object, that a patch signed again by another key "verifies perfectly", and that where a patch has several signers a report names one. **So Prikk's report of who signed a patch cannot, alone, say whose statement a file is.**

The preliminary studies proposed a table of evidence levels, from a native signature down to a peer's endorsement.

## Decision

1. **Everything regn stores and shows is a statement** with a speaker, a subject and content.
2. **regn concludes nothing that the signed text does not itself say.** A signed statement names the public key of its speaker in its own text. The speaker counts only when Prikk reports a `sound` signature by exactly that key on the patch that created the statement. **A name in the text alone makes no speaker, and a signature alone makes none.** For an observation the speaker is the host or the forge that made it.
3. **Every statement is shown with its bases.** A basis is one named check by a named party. The set is fixed and small, and is defined in [Concepts](../design/concepts.md), section 4.
4. **Every basis has two fixed sentences:** what it means, and what it does not mean. Every page and every report uses them unchanged.
5. **No upgrade.** A label that regn derives is never stronger than every basis under it. An unknown, missing or failed check is shown as such and never counts as passed. Where Prikk's reports do not let regn decide, regn says *not judged*, and why.
6. **The word "verified" never stands alone.** regn says what was checked, by what, against what.
7. **A key is shown whole** wherever a reader may compare it: all 64 digits of its public key. A shortened key can be imitated.

## Alternatives

- **The speaker is whoever Prikk reports as the signer.** This was the first draft of this record. Whoever passes a copy on could then replace the signature on a sealed statement, or add one that Prikk's report names first, and become the speaker of somebody else's acknowledged statement. Nothing in the patch, its id or its seal would change.
- **The speaker is the name in the text, without a signature.** Anyone could write in anyone's name.
- **Evidence levels, as a ladder.** A ladder ranks, and a rank invites a score ("level 3 contributor"). It also hides the difference between one check and another: a signature and an endorsement are not more and less of the same thing.
- **A badge: verified or not.** One bit cannot say what was checked, and readers fill the gap with the strongest meaning.
- **A trust score computed from the evidence.** Non-goal NG-1.
- **Leaving interpretation to each page.** Then two pages will say different things about the same statement.

## Consequences

- **The file of a statement holds a public key.** Prikk's history held that key already, beside the signature. Nothing personal is added.
- **A replaced or added signature can hide a speaker, and can never make one.** Where Prikk's report names a signer other than the named key, regn cannot tell whether the named key signed, and says *not judged*. That is a way to suppress a statement in one copy. It is not a way to forge one.
- **regn needs one answer from Prikk that today's report gives only in part:** whether a given key signed a given patch. The request to Prikk is in [Upstream](../project/upstream.md).
- A page carries more words than a badge would, and a key takes a line. The words are short and always the same, and a reader learns them once.
- The rules that derive a label live in one place in the code and are tested with planted wrong inputs.
- The wording of each basis must be tested with readers before decision point 1.

## What would change it

Evidence from readers that the fixed sentences are misread. Then the sentences change; the rule that there are such sentences does not.

A Prikk in which the signature of an author is part of what the seal covers would make decision 2 simpler. It would not make it wrong.
