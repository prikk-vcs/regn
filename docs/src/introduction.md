# regn

**A prikk is a dot. Many prikker fall as regn (rain).**

regn is a contribution network for people and projects. It lets a project say who contributed what, lets each person hold and show their part of it under a name they choose, and lets every reader see who says so and how far it was checked.

It is a companion to [Prikk](https://github.com/prikk-vcs/prikk), a version control system, and to [Planeter](https://github.com/prikk-vcs/planeter), a forge for Prikk. Prikk knows keys and no people. Planeter knows accounts on one forge. regn carries what lies between: people, and what they did.

## Where the project stands

**regn is being built toward the first release that a project can use for something, 0.2.0.** In the repository the program writes statement files and checks their form. It checks nothing about who signed or sealed them: that needs Prikk, and is the release after it. [A first record](guide/a-first-record.md) shows the commands, and [The record format](reference/record-format.md) says what the files hold.

**These pages belong to regn 0.1.0, "the ground",** and to the work that is under way for the next release. 0.1.0 prints its version and its help and does nothing else: the owner decided that the architect builds that ground ([ADR 0017](adr/0017-the-architect-builds-the-ground.md)). The published site is built from a release, and stands still until the next one. The pages in the repository run ahead of it, and `ROADMAP.md` and `CHANGELOG.md` there say where the work stands.

This book holds the foundation that the architect proposed on 2026-12-28: what regn is for, what it must do, how it is to be built, and in which order. **The owner authorized the charter, the development plan and the roadmap on 2026-12-31** ([ADR 0020](adr/0020-the-foundation-is-authorized.md)). The requirements and the pages of the design are proposals still, and each is decided with the RFC that builds on it. Every document of the project and of the design says at its top what its status is, and each [decision record](adr/index.md) says whether it is established or proposed.

Before it was published, the foundation was read by two independent reviews and measured twice against the published Prikk. They changed it: the first design took more from Prikk's signatures than they say. The history at the end of the [charter](project/charter.md) tells what happened.

## Three ideas to start from

1. **Say who says it.** Everything regn shows is a statement with a speaker and with the checks that were made. A signature is shown as a signature, a project's acknowledgement as an acknowledgement, a person's own word as their own word. Nothing is made to look stronger than it is.
2. **Only you say who you are.** A project can acknowledge anyone. Only the person concerned can attach their name to it. Pseudonyms and several personas are ordinary.
3. **People, not scores.** regn connects people. It gives nobody a number and ranks nobody.

## How it is meant to work

A project keeps a **record** of contributions in a Prikk repository. The record's first statement names the maintainer keys that speak for the project. A contributor writes a statement about their work, which names the record and the contributor's own key, and signs it with that key. A maintainer of the project seals it into the record with a key that the record names. That seal is the project's acknowledgement. Prikk already has both acts, and regn uses them as they are: regn itself holds no key and signs nothing.

**regn concludes nothing that the signed text does not itself say.** A signature shows that a key signed. Whose word a statement is, and which record it belongs to, are written in the statement, and the signature is checked against what is written.

The `regn` tool writes such statements for a person to sign, checks a record, and makes pages from it. It needs no server. A **host** can follow many records, take in people who do not use Prikk, and help people and projects find each other. Anyone can run one.

## Where to read

| If you want | Read |
|---|---|
| the idea in plain words | [Concepts](design/concepts.md) |
| how to start a record | [A first record](guide/a-first-record.md) |
| what a statement file holds, and why one is refused | [The record format](reference/record-format.md), [Kinds of work](reference/kinds-of-work.md) |
| why regn exists, and what it will not be | [Charter](project/charter.md) |
| what is decided and what is only proposed | [Decision records](adr/index.md), [Open questions](project/open-questions.md) |
| how it is built, and what else was considered | [Architecture](design/architecture.md) |
| how people are protected | [Privacy and consent](design/privacy.md), [Threat model](design/threat-model.md) |
| what comes when | [Development plan](project/development-plan.md), and `ROADMAP.md` in the repository |
| to work on regn | [Working on regn](project/development.md) |
| the meaning of a word | [Glossary](reference/glossary.md) |

Guides for people who run a host will be written with the release that gives them something to use.
