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
| `.github/workflows/` | `ci.yml` runs the gates on every push and pull request. `docs.yml` publishes the site. |
| `.gitattributes` | A checkout does not change a file: regn checks signed text, and a signature is made over bytes. |
| `rfcs/` | The RFCs, their index and their templates. |
| `Cargo.toml`, `Cargo.lock` | The Cargo workspace with the lints that every crate inherits, and its lock file. |
| `rust-toolchain.toml` | The one compiler for developers, CI and releases. |
| `clippy.toml` | The one call that only one function may make. |
| `crates/regn/` | The command. |
| `deny.toml` | What a dependency must satisfy. |
| `tools/` | The script of the gates, the guard for heavy runs, the versions of the tools that the gates need, the planted faults that prove the gates, and the tests of the scripts. |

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

**A build on your machine does not tell you enough.** mdBook ends with success where the reader gets a broken page. The gate `book` holds what the build does not:

```text
python3 -B tools/gate.py book
```

It builds the book into `target/book/`, puts the site together as the workflow does, and reads every built page as a browser does.

| It fails on | Why, and what to do |
|---|---|
| any warning of mdBook | **A warning is a fault.** mdBook ends with success after a warning, for example for a word in angle brackets outside code, which a browser takes for an HTML tag and does not show. Write such a word as code. |
| a reference in a built page that leads to no file of the site, or to a place that the page does not hold | A link to a page named `README.md` is the common case: mdBook publishes such a page as `index.html` and does not correct the links that lead to it. **No page of the book is named `README.md`:** the index of a folder is `index.md`. |
| a reference that leads out of the book, or that starts at the root of the host | **A page of the book links only to pages of the book**, by a relative path. Anything else in the repository is named in words or by its full address, because the published book does not hold it. And the site does not live at the root of its host. |
| a Markdown file under `docs/src/` that `SUMMARY.md` does not name | Nobody can read such a page in the book. |
| a page at the root of the site that does not lead into the book | The root holds one page, and its one task is to lead there. |
| a relative link in any other Markdown file of the repository that leads to no file | The README, the roadmap, the RFCs and the handoffs are read in the repository, and their links are followed there. |

mdBook's own two pages, for "not found" and for printing, are read for files and not for places.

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

**A run that you interrupt says neither.** Its last line is `gate: interrupted. Nothing is said about the gate.`, and the script ends as an interrupted program does: no further gate is run, and a shell loop around it stops.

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
| `repo` | the rules of the repository hold | A reading of every file that Git tracks, and of the tags. See below. |
| `book` | the book builds without a warning, and no link of the site or of a page beside it leads nowhere | mdBook, then a reading of every built page. See *Building the book* above. |
| `rfcs` | the RFC folder follows its policy | A reading of `rfcs/`. See below. |
| `proof` | every gate above fails on each of its planted faults, and names it | See below. |
| `prepush` | what is to hold before a push | The gates that the change touches. See below. |
| `all` | everything | Every gate from `fmt` to `proof`, in the order of this table. It goes on after a failure, and ends with one line for each gate. CI runs it. |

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

The gate also runs the tests of the scripts, under `tools/tests/`.

### The rules of the repository

The gate `repo` reads every file that Git tracks, but for the planted faults under `tools/fixtures/`, which must look like what it forbids.

| Rule | It fails on |
|---|---|
| **Nothing private is committed.** | In the text of a file or in its name: a home directory path; the name of the folder that the project keeps out of Git, anywhere but in `.gitignore`; an e-mail address, anywhere but in `LICENSE` and `NOTICE`; an IPv4 or IPv6 address, unless it is a loopback address or of a range that is kept for documentation; a hardware address; the first line of a private key; a text with the shape of a token of a large host. |
| No file is named `mod.rs`. | Such a file. |
| A test stands in a test file. | `#[test]` in a file that is neither named `tests.rs` nor below a folder named `tests`. |
| Every crate inherits the lints. | A crate's manifest without `[lints] workspace = true`. |
| No lint is switched off in passing. | A test file without the attribute of test files, or with it twice; that attribute in any other file; any other attribute that holds `allow` or `expect`, also inside `cfg_attr`; a key in `clippy.toml` other than `disallowed-methods`; a second configuration of Clippy. |
| A panic can be caught. | `panic = "abort"` in a manifest or in a configuration of Cargo. |
| One function starts a process. | `#[allow(clippy::disallowed_methods)]` outside the crate `regn-prikk`; a second one inside it; one that does not stand on a function. |
| Every action is pinned. | A `uses:` in a workflow that does not name a commit by its forty characters. |
| A workflow may do what its list gives it. | A workflow file that the list `WORKFLOWS` at the top of the script does not name; one without `permissions:` at its top; a job that the list does not name; a permission that the list does not give to that job; a use of a secret, or of the token of the run; and whatever the gate cannot read with certainty. |
| A tag is a bare version. | A tag that is not three numbers with dots between them. |
| Every dependency is declared once. | A dependency in a crate's manifest that does not say `workspace = true`. |

**The gate is a net, not a proof.** Its patterns are broad on purpose, and a reviewer still reads every change.

**A false alarm of the first rule** is answered by an entry in the list `ALLOWED` at the top of `tools/gate.py`: the file, the text that was found, and the reason why that text is not private. A review reads the entry. An entry that the gate no longer needs fails the gate, so that none outlives its reason. No entry can allow a key or a token. **Never narrow a pattern until the repository passes.**

**A false alarm of another rule** is answered by other words. The gate does not parse Rust: it also finds an attribute that stands in a comment.

**How a workflow is read.** Python's standard library reads no YAML, so the gate knows plain block structure only, and **fails on what it cannot read with certainty**: `permissions:` in any form but a block of lines `name: level`, or `{}` for none; the word `permissions` anywhere but at the top of the file and at the top of a job; a mapping in braces; an anchor; a key in quotes; a tab in the indentation; a second document. Write a workflow plainly. To give a workflow more, change the list first: that is a change of RFC 001, section 7.9.

### The RFC folder

The gate `rfcs` holds what the lifecycle policy names as invariants. It fails on:

- a file in a folder of a state that is not named `NNN-slug.md`;
- a status that does not begin with the word of its folder: `Proposed` in `proposed/`, `Accepted` in `accepted/`, `Implemented` in `done/`, `Withdrawn` or `Superseded` in `archive/`;
- a number that appears twice;
- an RFC that `rfcs/README.md` does not list at its path, and a path in that index that does not exist;
- a folder under `rfcs/handoffs/` that does not carry the name of an RFC, and a folder of a state inside a handoff.

An RFC that moves to another folder changes its status and its line in the index in the same commit, or this gate fails.

### Before a push

```text
python3 -B tools/gate.py prepush
```

**It fails first on a working tree with changes that are not committed:** what would be pushed is then not what was checked. Then it reads which files differ between the remote `main`, as it was last fetched, and the commit that is checked out. It prints what it decided to run, and why, and runs it:

| Gate | When |
|---|---|
| `fmt`, `repo`, `rfcs` | Always. |
| `lint`, `test` | For the crates that hold a changed file, and for the crates that depend on them. For the whole workspace when a manifest, the lock file, `rust-toolchain.toml`, `clippy.toml` or `deny.toml` changed, or anything under `tools/`, `.github/` or `.cargo/`. |
| `book` | When a Markdown file or anything under `docs/` changed. |
| `proof` | Whenever the whole workspace is checked. |

Where the difference cannot be found, everything is checked. The gates `doc`, `deps`, `layers` and `msrv` are left to CI, which runs everything.

`proof` proves the gate `msrv` as well. So it needs the lowest Rust version that the workspace declares, beside the compiler of `rust-toolchain.toml`. Where it is missing, the gate `msrv` says the command that installs it.

## 7. Heavy runs

A build or a test run can take a whole machine. On a developer's machine such a run goes through the guard:

```text
python3 -B tools/heavy.py -- COMMAND…
```

| The guard | How |
|---|---|
| runs the command at the lowest priority | `nice -n 19`, and `ionice -c 3` where the system has it and allows it. |
| on at most half of the cores | It sets `CARGO_BUILD_JOBS` and `RUST_TEST_THREADS` to half of the cores, and keeps a lower number that is already set. |
| one guarded run at a time | It holds a lock of the user for the time of the run, and waits while another guarded run holds it, in whatever folder that one runs. Before the start it also waits while the load of the machine is above half of its cores. |
| pauses the run while the processor is too hot | It reads the temperature before the start and every five seconds. At 85 °C it stops the processes of the run, and under 70 °C it lets them go on. **It never ends a run for heat.** |
| names a run that stalls | A run that uses no processor time for five minutes is named. The guard does not end it: that is yours to decide. |
| prints the cost | The duration, the time paused, and the highest temperature. |

Its exit code is the command's. The command gets no input from the keyboard.

**An interrupt reaches the command through the guard.** The guard lets a paused run go first, waits for the command to end, prints the cost, and then ends as an interrupted program does. A request to end the guard is passed on in the same way.

**The gate `prepush` uses the guard by itself**, as one session for `lint`, `test` and `proof`: one lock, one wait for the machine, one cost. Any other heavy run is yours to guard, for example:

```text
python3 -B tools/heavy.py -- python3 -B tools/gate.py all
```

**The limits can be lowered, and never raised:**

```text
REGN_HEAVY_PAUSE_AT=80 REGN_HEAVY_RESUME_AT=65 python3 -B tools/heavy.py -- COMMAND…
```

A higher value is refused, and so is a first limit that is not above the second.

**A guard inside a guard does not guard again.** The guard sets `REGN_HEAVY=1` for what it starts, and a guard or a gate that finds it runs its command as it is. The inner one would otherwise wait for the lock that the outer one holds.

The rules are for a developer's machine, and do not apply in CI. The guard was built and tried on Linux. Elsewhere it does what the system allows, and says once what it could not do: by its code it finds no sensor on macOS, and on Windows it can neither read the load nor pause a run. That was not tried.

## 8. CI

The workflow `.github/workflows/ci.yml` runs on every push and on every pull request.

| Job | System | What |
|---|---|---|
| `all` | Linux | `python3 -B tools/gate.py all`: every gate. |
| `test` | macOS, Windows | `gate.py test`: the tests, because the tool is to run there. |

- **CI runs what you can run.** A job is one call of the gate script, with the compiler of `rust-toolchain.toml` and the tools at the versions of `tools/versions`. Nothing is checked in CI only.
- **How to read a failure.** Go to the end of the job's log. `all` ends with one line for each gate, and the first `FAILED` names the gate. Above it, that gate's own lines say what it found, each with its file and line. Then run the same gate on your machine.
- **What CI may do** is the list `WORKFLOWS` at the top of the gate script, and the gate `repo` holds it. Every job may read the repository, and nothing more. Every action is pinned by its commit. Neither a secret nor the token of the run is used. Nothing is kept from one run to the next.
- **A pull request from a fork** runs the same jobs, with a token that can read and nothing more.
- **A newer push to a branch ends the run of an older one.** On `main` every commit gets its answer.

The three tools are built from source on every run, which takes minutes. A cache would be one more thing that CI may do, and needs a decision.

## 9. What RFC 001 will still add

RFC 001 is accepted since 2026-12-28, and the architect builds it. With its last unit this page gains how a release is prepared, and it is then brought into its final order.

## 10. Where to ask

A question about the design is a question to the architect. The answer goes into the RFC or the handoff that it concerns, so that the next reader finds it there.
