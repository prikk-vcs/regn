# Privacy and consent

| | |
|---|---|
| **Document** | How regn treats people's data: what goes where, what is permanent, what a person controls, and what regn cannot promise. |
| **Status** | **Proposed** by the architect on 2026-12-28. The rules bind every later design; the requirements `PRV-` restate them one by one. |
| **Basis** | The [charter](../project/charter.md), principles 3, 4 and 5. [Concepts](concepts.md), sections 6, 7 and 11. |
| **Not** | Legal advice. Section 9 says what an operator must look at before running a host for others. |

## 1. In brief

1. **Only the person concerned can attach their name** to a key or to a statement about them.
2. **Personal data stays out of signed history.** Signed history is permanent, so the record format has no field for a name: it names people by identifiers that hold none. Names and descriptions live where they can be changed and deleted. Free text is the one way in, and section 3 says how narrow it is kept.
3. **regn says what is permanent before a person publishes**, and never afterwards pretends that it was not.

## 2. Why signed history is treated as permanent

A record is a Prikk repository. Its history is signed and linked, and nobody can take one entry out without making a new repository. Whoever copied the repository keeps the copy.

That is what makes a record checkable and portable. It is also why regn cannot offer "delete" for anything that was sealed and fetched by others. regn does not hide this behind a button that only looks like deletion. It keeps the door narrow instead: little goes in, and the person sees what does.

## 3. What goes where

| Data | Where it lives | Who can change or remove it |
|---|---|---|
| The content of a statement: the kind of work, what the work was about, its period, pointers to evidence | Signed history | Nobody. A later statement can replace or withdraw it, and a project can remove it from its record. The history keeps it. |
| The identifier of a subject or an actor | Signed history. **It holds no name, no handle and no address.** | Nobody. |
| A public key and its key id | Prikk's history. They are there before regn reads anything. | Nobody. |
| The public key of a statement's speaker, and the keys that a record names | Signed history, in the statement's own text. Prikk's history holds the same keys beside its signatures, so nothing new about a person is published. | Nobody. |
| The message that a person gives to Prikk when they commit | Prikk's history. regn does not write it and does not show it. **It is permanent like the statement.** | Nobody. |
| A binding of an actor and a key | Signed history, in the actor's personal record | Nobody. The actor can end it by a later statement. |
| An acceptance | The person chooses: a signed statement in their personal record, which every host honours and which is permanent; or an act at one host, which that host alone knows and which can be deleted. | The person. |
| A display name, a description, links | Host state | The person, at any time. |
| An account: the issuer and subject from the sign-in provider | Host state | Deleted with the account. |
| An e-mail address | **Not stored.** No feature of the first versions needs one. | |
| What a host saw, and when | Observations at that host | Nobody rewrites them. Those that concern a deleted account are deleted with it. |
| What a forge reported about an account there | Observations at the host | Shown only while the forge itself shows it. |
| Logs | The host | The operator. A log never holds a secret, a token or a network address. |

**Free text is the weak point.** The format has no field for a name, and it cannot stop a person from writing one: into the short text about the work, into a link, into the name of a statement file that they made by hand, or into the message that they give Prikk. A name written there is permanent, and a note about another person could harm. The record format therefore gives a contribution statement structured fields and at most one short text about the work; the tool makes the file names itself, from random digits; and when it makes a file that holds free text, it says that a name in it would stay: before anything is committed. A host can stop showing any text.

## 4. Consent

| Situation | What a page shows |
|---|---|
| A project acknowledged someone, and that person has not accepted. | That an acknowledgement for that kind of work exists, and that the person has not chosen to be shown. No identifier of the person. |
| The person accepted. | The statement with the name that the person chose. |
| The person withdrew the acceptance. | As before acceptance. |
| A key's signature is on patches, and nobody bound the key. | The key, as Prikk's own tools show it. No name. |
| A person bound their key and chose to show it. | The name that the person chose, with the key. |

Three things regn never does:

- **It never links by guessing.** Not by a name, an e-mail address, a writing style, a time of day or a network address.
- **It never shows a person where they did not accept to be shown**, whoever states something about them.
- **It never nudges.** A waiting acknowledgement is shown to the person when they look. It is not pressed on them, and no count of "unaccepted" items is shown to others.

## 5. Before publishing

A statement becomes permanent when the patch that carries it is sealed and the repository is fetched by someone else. The tool acts before that point:

- It writes the statement as a file that the person can read in full.
- It says, in fixed words, which fields will be public and permanent.
- It never commits and never seals. The person does both with Prikk, as a separate act.
- It reminds the person that the message they give to Prikk when they commit is permanent too.

At a host, anything that will leave host state and enter signed history is shown in full first, with the same words.

## 6. Ending, and what it does

| The person does this | Hosts that follow the record | Copies that others hold | The signed history |
|---|---|---|---|
| Withdraws an acceptance | Stop showing the statement with the person. | Still hold the earlier acceptance, if it was a signed one. | Keeps both statements. |
| Withdraws a statement that they made | Stop showing it when they read the withdrawal. In a project's record that is after a maintainer sealed it. A host where the person asks stops at once. | Still hold it. | Keeps both statements. |
| Ends a binding | Stop showing later work by that key as the actor's. | Still hold the binding. | Keeps both statements. |
| *(a project)* removes a statement from its record | Stop showing it, and say that the project removed it. | Still hold it. | Keeps the statement and the removal. |
| Changes or deletes profile text at a host | It is gone at that host. | Nothing was copied by regn. Someone may have saved the page. | Was never in it. |
| Deletes their account at a host | Host state and the observations about the account are deleted. | As above. | Signed statements stay. The format has no field for a name; free text may hold one, and it stays. |

regn states the limits in the same place where it offers the act: **a withdrawal stops regn's hosts from showing something. It cannot recall what others already copied. And in a project's record it reaches the readers of that record only when a maintainer seals it.** The person does not have to wait for that: a host stops showing a statement at the request of its speaker or its subject.

## 7. Personas

A person may keep several actors: one for work, one for a community, one for a cause. To regn they are different actors.

- regn offers no feature that reveals or suggests a link between two actors.
- A host does not use what it knows about a sign-in to relate two accounts.
- A person who binds one key to two actors has linked them in public, by their own signed statements. The tool says so before it writes the second binding.

## 8. Sources that are not public, and sources that go away

- **A host shows a record no more widely than its owner allows.** A host cannot read off the way a copy travels who else may read it: an ssh remote and a file say nothing about that. So whoever registers a record at a host says whether everyone may read it, and answers for saying so. A record that only some people may read needs rules about who they are. That design is later work; until then a host follows only records that were registered as public.
- **Hidden looks like absent.** A reader who may not see something cannot learn from an error, a count or a delay that it exists.
- **A source that disappears.** A forge answers the same for a repository that the caller may not read and for one that does not exist, so a host cannot tell why a source went away. What a host does with what it already holds is a [question for the owner](../project/open-questions.md). The architect's leaning is to stop showing it after a short time and to say that the source went away.

## 9. Readers, and operators

**Readers.** A page loads nothing from a third party. A host sets no cookie for a reader who is not signed in, and keeps no profile of what a reader looked at.

**Operators.** regn is software. Whoever runs a host for others answers for the personal data that the host holds, under the law that applies to them. regn's part is to make that duty small and possible: little personal data, no e-mail addresses, no keys, an export of everything about one person, and a deletion that deletes. Before the project itself, or anyone in its name, runs a host for the public, the texts shown to people and the duties of the operator need a review by someone qualified. That is a decision of the owner at decision point 2.

## 10. What regn cannot promise

- That a copy of signed history, once fetched by others, can be taken back.
- That an identifier with no name in it can never be traced to a person by someone who knew the link at the time.
- That a host run by someone else follows these rules. A person chooses whom to trust with host state; the signed record does not depend on that choice.
- That a project seals a person's withdrawal quickly, or at all. The project's record is the project's. A host stops showing at the person's request.
- That a person behind two personas stays unlinked if they link them elsewhere.
