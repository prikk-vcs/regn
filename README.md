# regn

**A contribution network for people and projects**, built beside the
[Prikk](https://github.com/prikk-vcs/prikk) version-control system.

*A prikk is a dot. Many prikker fall as regn (rain).*

> **Status: being built.** The release that is out, 0.1.0, prints its version and its help and nothing
> more. In this repository the program writes statement files and checks their form, for the release
> 0.2.0. It checks nothing about who signed or sealed them. Plan: [`ROADMAP.md`](ROADMAP.md).

## Overview

regn lets a project say who contributed what, lets each person hold and show their part of it under a name
they choose, and lets every reader see who says so and how far it was checked.

It is a companion to Prikk and to [Planeter](https://github.com/prikk-vcs/planeter), the forge for Prikk.
Prikk knows keys and no people. Planeter knows accounts on one forge. **regn carries what lies between:
people, and what they did**, including the work that leaves no patch: review, design, translation, support,
care for a community.

## What makes it different

- **Say who says it.** Everything regn shows is a statement with a speaker and with the checks that were
  made. A signature is shown as a signature, a project's acknowledgement as an acknowledgement, a person's
  own word as their own word. Nothing is made to look stronger than it is.
- **Only you say who you are.** A project can acknowledge anyone. Only the person concerned can attach
  their name to it. Pseudonyms and several personas are ordinary, and nothing is linked by guessing.
- **People, not scores.** No number for a person, no ranking, no streak.
- **Your record is yours.** Signed statements live in Prikk repositories that their owners hold. A host is
  an index that can be replaced.
- **regn signs nothing and holds no key.** People sign with Prikk on their own machines. A project
  acknowledges a contribution with the same act it uses for code: a maintainer seals it, with a key that
  the project's record names.
- **Nothing is read into a signature.** A statement names its speaker's key and its record, and a record
  names its own keys. A signature is checked against those names, and is never the source of one.

## When it will be useful, and when not

It is meant for a project that wants to acknowledge every sort of contribution in a form that lasts and
can be checked; for a contributor who wants to carry what they did from one project and one host to
another; and for people and projects who look for each other.

It is not a score or a reputation system, not an identity provider, not a forge, not a social network,
and not a way to pay or to watch people. The [charter](docs/src/project/charter.md) lists what regn will
not be.

## Getting started

No program and no crate is published. To build the program from source you need Rust, installed with
`rustup`, which takes the compiler's version from the repository:

```text
cargo run --release -- --help
```

What it does today: `regn write` makes a statement file, and `regn check --files-only` checks the form
of the files. The guide [A first record](docs/src/guide/a-first-record.md) shows both. Checking who
signed and who sealed is planned as 0.3.0; see the [roadmap](ROADMAP.md).

## Documentation

The book is published at **<https://prikk-vcs.github.io/regn/docs/>**. Its source is in
[`docs/src/`](docs/src/SUMMARY.md). Good places to begin:

| To learn | Read |
|---|---|
| the idea in plain words | [Concepts](docs/src/design/concepts.md) |
| how to start a record | [A first record](docs/src/guide/a-first-record.md) |
| what a statement file holds | [The record format](docs/src/reference/record-format.md), [Kinds of work](docs/src/reference/kinds-of-work.md) |
| why regn exists and what it will not be | [Charter](docs/src/project/charter.md) |
| how it is built, and what else was considered | [Architecture](docs/src/design/architecture.md) |
| what is decided and what is only proposed | [Decision records](docs/src/adr/index.md), [Open questions](docs/src/project/open-questions.md) |
| how people are protected | [Privacy and consent](docs/src/design/privacy.md), [Threat model](docs/src/design/threat-model.md) |
| the designs to be built | [`rfcs/`](rfcs/README.md) |

To take part, read [`CONTRIBUTING.md`](CONTRIBUTING.md). To work on the code, read
[Working on regn](docs/src/project/development.md). To report a vulnerability, read
[`SECURITY.md`](SECURITY.md).

## License

Apache-2.0. See [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).
