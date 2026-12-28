# Working on regn

| | |
|---|---|
| **Document** | The page for people who work on regn: how the work is organized, what exists today, and the rules that hold for every change. |
| **Status** | **Proposed** by the architect on 2026-12-28, and true of the repository on that day. RFC 001 is accepted and is being built: it adds the workspace and its gates, and this page grows with each unit. |

## 1. What exists today

**The documents, and the beginning of the ground.** RFC 001 is being built, unit by unit. The command `regn` exists: it prints its version and its help.

| Where | What |
|---|---|
| `README.md` | What regn is, in one page. |
| `ROADMAP.md` | The plan with versions and target dates. It is proposed, and awaits the owner. |
| `CHANGELOG.md` | What changed, release by release. |
| `CONTRIBUTING.md` | How to take part. |
| `SECURITY.md` | How to report a vulnerability. |
| `docs/` | This book, in `docs/src/`, and the one page at the root of the site, in `docs/landing/`. |
| `.github/workflows/docs.yml` | The workflow that publishes the site. |
| `rfcs/` | The RFCs, their index and their templates. |
| `Cargo.toml`, `Cargo.lock` | The Cargo workspace with the lints that every crate inherits, and its lock file. |
| `rust-toolchain.toml` | The one compiler for developers, CI and releases. |
| `clippy.toml` | The one call that only one function may make. |
| `crates/regn/` | The command. |
| `deny.toml` | What a dependency must satisfy. |
| `tools/` | The script of the gates, the versions of the tools that it needs, the planted faults that prove the gates, and the tests of the script. |

## 2. How a change is made

regn is **schedule-first, design-first and RFC-compliant**.

1. **The roadmap** says what comes when. The architect proposes it, and the owner authorizes it.
2. **An RFC** carries every change of substance: a requirement, a design, a format, a dependency, a rule. It is written before the code. Its lifecycle is in `rfcs/done/000-rfc-lifecycle-policy.md`, and `rfcs/README.md` is the index.
3. **A handoff**, under `rfcs/handoffs/`, turns an accepted RFC into units of work.
4. **A unit** is built with its tests and its documentation by the development team, then reviewed by the architect. The ground, RFC 001, is the exception: the owner decided that the architect builds it ([ADR 0017](../adr/0017-the-architect-builds-the-ground.md)).
5. **A release** is a theme delivered. The owner authorizes every tag.

The order of design is fixed: requirements, external design, internal design, program design, implementation, tests. A later step does not correct an earlier one silently: where a design cannot be built as written, the design is changed first.

## 3. Who does what

| Role | Does |
|---|---|
| The **owner** | Decides direction, scope, milestones and releases, and everything that this book marks as the owner's. |
| The **architect** | Proposes the roadmap; writes requirements, designs and RFCs; hands work over; reviews it. |
| The **development team** | Implements, tests, verifies and reports what a handoff describes. |


## 4. Rules of the work

The rules marked *(given)* are established: the owner or a shared rule of the owner's projects set them ([ADR 0015](../adr/0015-the-shared-rules.md)). The others are proposed with the charter, and this book already holds to them.

- **English** for all documentation and for all comments in code. *(given)*
- **The repository is public.** Never commit the name of a machine or of an account on one, a private path, a network or hardware address, a secret, or a file that is not the project's. *(given to another project of the owner's; proposed here)*
- **No release tag starts with a letter.** A version is `0.1.0`, not `v0.1.0`. *(given)*
- **Less is more.** *(given)* Nothing is added that no requirement asks for. *(proposed: how regn holds the rule)*
- **One word for one thing.** The [glossary](../reference/glossary.md) is to bind every document, message and page from the day the owner authorizes the charter. It also lists the words that belong to Prikk and Planeter and what regn does about each.
- **Say how a thing is known.** A document keeps apart what was *measured*, what was *read*, what is *assumed*, what is *proposed*, and what the owner *decided*.
- **Measured, not assumed.** A claim about Prikk, about cost or about behaviour is measured, with its date and version.

## 5. Building the book

The book is an [mdBook](https://rust-lang.github.io/mdBook/). From the root of the repository:

```text
mdbook build docs
```

The output goes to `docs/book/`, which is not committed. The book is configured to fail on a page that `SUMMARY.md` names and that does not exist.

Three things that a build on your machine does not tell you. Until RFC 001 builds the gate that holds them, they are yours to watch:

- **A warning is a fault.** mdBook ends with success after a warning, for example for a word in angle brackets outside code, which a browser takes for an HTML tag and does not show. Write such a word as code.
- **No page of the book is named `README.md`.** mdBook publishes such a page as `index.html` and does not correct the links that lead to it. The index of a folder is `index.md`.
- **A page of the book links only to pages of the book** by a relative path. Anything else in the repository is named in words or by its full address, because the published book does not hold it.

### The site

The workflow `.github/workflows/docs.yml` publishes the book at <https://prikk-vcs.github.io/regn/docs/>. The root of the site, <https://prikk-vcs.github.io/regn/>, holds one page that leads there.

| | |
|---|---|
| **When** | On every push to `main` that changes `docs/`, while regn has no release. RFC 001 proposes that from 0.1.0 the site is published on a release tag, so that it says what the newest release does. |
| **What stops it** | A build that fails, and any warning of mdBook. The site then stays as it was. |
| **What it may do** | The job that builds may read. The job that publishes may write to the site and nowhere else. Every action is pinned by its commit, and no secret is used. |

## 6. The gates

A gate holds one rule of the project. One script runs them, from anywhere in the repository:

```text
python3 -B tools/gate.py NAME
```

The last line of a run is `gate NAME: PASSED` or `gate NAME: FAILED`, with the commit and whether the working tree was clean. The exit code is 0 or 1.

**A gate never skips.** Where a tool is missing, or is there in another version than `tools/versions` names, the gate fails and says which tool. The compiler is such a tool: a gate that builds fails unless the compiler is the one that `rust-toolchain.toml` names. The script needs Python 3.11 or newer, and nothing beyond Python's standard library.

| Gate | It holds that | It runs |
|---|---|---|
| `fmt` | the code is formatted | `cargo fmt --all --check` |
| `lint` | no lint fires | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| `test` | the tests pass | `cargo test --workspace --locked` |
| `msrv` | the workspace builds with the lowest Rust version that it declares | `cargo check` with that version, which `rustup` must have installed |
| `doc` | the API documentation builds without a warning | `cargo doc --workspace --no-deps --locked`, with warnings as errors |
| `deps` | no dependency breaks the policy for dependencies | `cargo deny check`, then `cargo audit`, then a look at where every package comes from. It needs the network. |
| `layers` | no crate depends on a crate that the table of layers forbids | `cargo metadata`, compared with the table at the top of the script |
| `proof` | every gate above fails on each of its planted faults, and names it | See below. |

### Every gate is proven

A check that was never seen to fail may check nothing. So each gate comes with planted faults, under `tools/fixtures/GATE/`, one folder for each.

The gate `proof` copies the repository **as it is**, plants one fault in the copy, runs the gate on the copy, and is content only with three things together: exit code 1, the last line `gate GATE: FAILED`, and the words of the file `expect` somewhere in the output. A gate that fails for another reason proves nothing.

Because the copy holds the workspace as it is, a rule that is taken out of the workspace is found by its own proof. Switch a lint off in `Cargo.toml`, and `proof` says that the lint's case is not proven.

| In the folder of a case | Meaning |
|---|---|
| `add/` | Files that are copied over the copy of the repository. |
| `append/` | Files whose text is added to the end of the file of the same path. Prefer it: a file that is replaced whole goes stale when the real one changes. |
| `tags` | Names of tags that are made in the copy, one on a line. |
| `relock` | If the file is there, the lock file of the copy is made again after planting. A case that plants a crate needs it. |
| `expect` | One line: the words that the failing run must print. |

Three things follow for whoever changes a rule:

- **A new lint needs its planted fault.** `proof` fails while the workspace names a lint that has no case, and while a case names a lint that the workspace does not have.
- **A new check needs its case, and the script must know it:** the list `CASES` at the top of `tools/gate.py`.
- **A copy that did not prove its case stays**, under `target/proof/`, and the gate says where. Read it, then run `proof` again.

The gate also runs the tests of the script, under `tools/tests/`.

## 7. What RFC 001 will still add

RFC 001 is accepted since 2026-12-28, and the architect builds it. With its next units this page gains:

- the gates for the rules of the repository, for the book and for the RFC folder, and the two gates that run others: one before a push, one for everything;
- how a heavy run is started so that it does not take the whole machine;
- CI: what runs on a push, and on which systems;
- how a release is prepared.

The page is brought into its final order when the last of these is built.

## 8. Where to ask

A question about the design is a question to the architect. The answer goes into the RFC or the handoff that it concerns, so that the next reader finds it there.
