# Contributing

regn is at its foundation: there are documents and no program yet. This page is for people outside the
project's team. It says how to take part today, and what a contribution must meet.

Like the rest of the foundation, this page is a proposal of 2026-12-28 that awaits the project's owner.

## Where the project stands

Almost everything in the repository is a proposal. Each document says at its top what its status is, and
the [decision records](docs/src/adr/index.md) say what is established. The plan is in
[`ROADMAP.md`](ROADMAP.md).

regn is **design-first**. A change of substance (a requirement, a design, a format, a dependency, a rule)
is written as an **RFC** in [`rfcs/`](rfcs/README.md) and accepted before it is built. That holds for a
change from outside as well.

## How to take part today

- **Read the foundation and question it.** The [charter](docs/src/project/charter.md), the
  [concepts](docs/src/design/concepts.md) and the [architecture](docs/src/design/architecture.md) are
  proposals. A weakness found now costs the least.
- **Open an issue** for a question, a contradiction between two documents, a term that can be misread, or
  a risk that the [threat model](docs/src/design/threat-model.md) does not name.
- **Send a small correction** as a pull request: a wrong link, a slip of the pen, a sentence that says
  something other than it means.
- **For anything larger, open an issue first.** It needs an RFC, in the form of
  [`rfcs/templates/rfc.md`](rfcs/templates/rfc.md), and the issue is where the idea is weighed before
  anyone writes it out.
- **A vulnerability** is not an issue: see [`SECURITY.md`](SECURITY.md).

Contributions of code begin when the first RFC is built. This page then gains the checks that a change
must pass, and how to run them.

## What a contribution must meet

- **English** for documentation and for comments in code.
- **The repository is public.** A contribution holds no name of a machine or of an account on one, no
  private path, no network or hardware address, no secret, and no file that is not yours to give.
- **One word for one thing.** The [glossary](docs/src/reference/glossary.md) binds every document, message
  and page.
- **Say how a thing is known:** measured (with date and version), read, assumed, or proposed.
- **A decision of lasting effect** changes a [decision record](docs/src/adr/index.md) in the same change.
- **Less is more.** Nothing is added that no requirement asks for.
- **One purpose for each change.** Its message is one summary sentence, then a body that says why.

## Who decides

The project's owner decides what is accepted. How the project is governed when more people take part,
and how changes from outside are taken in, is an
[open question](docs/src/project/open-questions.md) (OQ-5) that the owner will settle before
contributions are invited more widely.

## Conduct

regn exists to connect people. Treat everyone here as you would want a contributor to your own project
to be treated.

## License

By contributing you agree that your contribution is licensed under Apache-2.0, as the project is.
