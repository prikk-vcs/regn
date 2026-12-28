# ADR 0005: Only the person attaches a name, and personal data stays out of signed history

| | |
|---|---|
| **Status** | Proposed |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, principles 3 and 5; requirements PRV-1 to PRV-5, PRV-7; threats T-11, T-12, T-14; residual risks RR-1, RR-8. |

## Context

Two facts meet here.

**Signed history is permanent.** A record is a Prikk repository. Nobody can take one entry out of its history, and whoever copied it keeps the copy. This is what makes a record checkable and portable, and regn cannot have the one without the other. Prikk's own project noted, when it designed the import of other systems' histories, that names and e-mail addresses, once sealed, are permanent.

**A contribution network names people.** A project wants to acknowledge someone. That someone may not wish to be named, may use different names in different places, or may wish to leave later.

Most systems that credit contributors solve this by not solving it: a name and an address go into the history, for good, usually without a question.

## Decision

1. **The record format has no field for a name, a handle or an address of a person.** A subject is an identifier with no name in it. Free text is kept short, and when the tool makes a file that holds any, it says that a name in it would be permanent: before anything is committed.
2. **Only the person concerned can attach a name** to a key or to a statement about them.
3. **A statement is shown with its subject only after the subject's acceptance.** Before that, a page shows that an acknowledgement for that kind of work exists and that the person has not chosen to be shown, with no identifier of the person.
4. **Names and descriptions are host state by default:** they can be changed and deleted. A person may choose to sign them into their own record, and is told first that this is permanent.
5. **Nothing is linked by guessing.** No e-mail address, name or pattern is used to find, link or merge anyone.
6. **Before anything becomes permanent, the person sees all of it and is told what will be permanent.** The tool never commits and never seals.
7. **The limit is stated where the act is offered:** a withdrawal makes regn's hosts stop showing something; it cannot recall what others already copied.

## Alternatives

- **Names in the record, as version control systems do.** Simple, and readable without a host. It makes every acknowledgement a permanent publication of a name, decided by someone other than the person named.
- **Consent given by the project on the person's behalf.** It is the project's word, not the person's.
- **Shown unless the person objects.** The person learns of it after the harm.
- **Keep only commitments in history, and the statements elsewhere.** Then a statement could truly be deleted while its trace remains. It adds a second store that must be kept, moved and trusted, and it weakens checking without a host. It is not chosen now; it stays possible for a later kind of statement that must carry sensitive text.

## Consequences

- A project's page may show "a translator who has not chosen to be shown". That is honest, and it is the person's right.
- People without keys need a host to accept anything; in the first phase their acknowledgements wait.
- An identifier with no name still links a person's statements to each other. Whoever wants no link between two parts of their work uses two personas.
- The record format must keep free text short and rare (RFC 002).

## What would change it

Evidence at decision point 1 or 2 that people find the rules of consent too heavy to use. The rule that a name is attached only by its bearer does not change; the steps around it may.
