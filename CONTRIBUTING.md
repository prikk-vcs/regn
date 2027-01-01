# Contributing

regn is being built. In this repository the program writes statement files and checks their form; the
release that is out prints its version and its help. Most of the design beyond that is still proposed.
This page is for people outside the project's team. It says how to take part today, what a contribution
must meet, and the checks that a change must pass.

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

Code for a new feature begins with its RFC. What is built so far is the ground: a workspace, one command,
and the checks below.

## The checks that a change must pass

Every rule of the project that a check can hold is held by a **gate**. One script runs them, from the root
of the repository:

```text
python3 -B tools/gate.py NAME
```

| Gate | It holds that |
|---|---|
| `fmt` | the code is formatted |
| `lint` | no lint fires |
| `test` | the tests pass |
| `msrv` | the workspace builds with the lowest Rust version that it declares |
| `doc` | the API documentation builds without a warning |
| `deps` | no dependency breaks the [policy](docs/src/project/dependencies.md) |
| `layers` | no crate depends on a crate that the table of layers forbids |
| `repo` | the rules of the repository hold: nothing private is committed, no lint is switched off in passing, every action of CI is pinned |
| `book` | the book builds without a warning, and no link leads nowhere |
| `rfcs` | the RFC folder follows its policy |
| `proof` | every gate above fails on each of the faults that are planted for it |
| `all` | everything: every gate above |

**Before you push, run one command:**

```text
python3 -B tools/gate.py prepush
```

It runs the gates that your change touches, and says which and why. It runs its heavy steps through
a guard, so that they do not take your whole machine: the guard waits while the machine is busy, pauses
the run while the processor is hot, and says so when it does.

The last line of a gate says `PASSED` or `FAILED`. **A gate never skips:** where a tool is missing, it
fails and says which. **A gate accepts a list of forms:** a manifest, a workflow and the code in a
Markdown file are written in the plain forms that the gates read, and a gate says what it refuses. The gates need Python 3.11 or newer, Git, `rustup`, the lowest Rust version that
the workspace declares beside the pinned one, and three tools at the versions that `tools/versions`
names. [Working on regn](docs/src/project/development.md) describes each gate, what it needs, and how
to read a failure.

CI runs every gate on Linux, and the tests on macOS and Windows as well, on every push and pull request.

## What a contribution must meet

- **English** for documentation and for comments in code.
- **The repository is public.** A contribution holds no name of a machine or of an account on one, no
  private path, no network or hardware address, no secret, and no file that is not yours to give.
- **One word for one thing.** The [glossary](docs/src/reference/glossary.md) binds every document, message
  and page.
- **Say how a thing is known:** measured (with date and version), read, assumed, or proposed.
- **A decision of lasting effect** changes a [decision record](docs/src/adr/index.md) in the same change.
- **Less is more.** Nothing is added that no requirement asks for.
- **Code comes with its tests** and with the pages that describe it. A test names the requirement that it
  holds.
- **No dependency without a decision.** regn has none, and the
  [policy](docs/src/project/dependencies.md) says what a proposal for one must show.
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
