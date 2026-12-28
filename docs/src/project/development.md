# Working on regn

| | |
|---|---|
| **Document** | The page for people who work on regn: what exists today, how the work is organized, the rules that hold for every change, and the checks that hold them. |
| **Status** | True of the repository on 2026-12-28. Sections 5 to 11 describe what RFC 001, "The ground", decided and what was built from it. The RFC is accepted. Its release, 0.1.0, awaits the owner, and so does its reading by a reviewer who did not build it ([ADR 0017](../adr/0017-the-architect-builds-the-ground.md)). Sections 2 to 4 are **proposed** with the charter, but for the rules marked *(given)*. |

**A rule that a check holds names its gate**, in brackets: *(gate `repo`)*. A rule without a gate is held by review.

## 1. What exists today

**The documents, and the ground.** regn is a Cargo workspace with one crate: the command `regn`, which prints its version and its help and does nothing else. Around it stand the gates that hold the rules of the house, the guard for heavy runs, and CI.

| Where | What |
|---|---|
| `README.md` | What regn is, in one page. |
| `ROADMAP.md` | The plan with versions and target dates. It is proposed, and awaits the owner. |
| `CHANGELOG.md` | What changed, release by release. |
| `CONTRIBUTING.md` | How to take part. |
| `SECURITY.md` | How to report a vulnerability. |
| `docs/` | This book, in `docs/src/`, and the one page at the root of the site, in `docs/landing/`. |
| `rfcs/` | The RFCs, their index, their templates, and the handoffs. |
| `Cargo.toml`, `Cargo.lock` | The workspace with the lints that every crate inherits, and its lock file. |
| `rust-toolchain.toml` | The one compiler for developers, CI and releases. |
| `clippy.toml` | The one call that only one function may make. |
| `deny.toml` | What a dependency must satisfy. |
| `crates/regn/` | The command. |
| `tools/` | The script of the gates, the guard for heavy runs, the versions of the tools that the gates need, the planted faults that prove the gates, and the tests of the scripts. |
| `.github/workflows/` | `ci.yml` runs the gates on every push and pull request. `docs.yml` publishes the site. |
| `.gitattributes` | A checkout does not change a file: regn checks signed text, and a signature is made over bytes. |

To build the program and to run it:

```text
cargo build
cargo run -- --help
```

## 2. How a change is made

regn is **schedule-first, design-first and RFC-compliant**.

1. **The roadmap** says what comes when. The architect proposes it, and the owner authorizes it.
2. **An RFC** carries every change of substance: a requirement, a design, a format, a dependency, a rule. It is written before the code. Its lifecycle is in `rfcs/done/000-rfc-lifecycle-policy.md`, and `rfcs/README.md` is the index. *(gate `rfcs`, for the folder)*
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
- **The repository is public.** Never commit the name of a machine or of an account on one, a private path, a network or hardware address, a secret, or a file that is not the project's. *(given to another project of the owner's; proposed here)* *(gate `repo`, as a net: section 8)*
- **No release tag starts with a letter.** A version is `0.1.0`, not `v0.1.0`. *(given)* *(gate `repo`)*
- **Less is more.** *(given)* Nothing is added that no requirement asks for. *(proposed: how regn holds the rule)*
- **One word for one thing.** The [glossary](../reference/glossary.md) is to bind every document, message and page from the day the owner authorizes the charter. It also lists the words that belong to Prikk and Planeter and what regn does about each.
- **Say how a thing is known.** A document keeps apart what was *measured*, what was *read*, what is *assumed*, what is *proposed*, and what the owner *decided*.
- **Measured, not assumed.** A claim about Prikk, about cost or about behaviour is measured, with its date and version.
- **A dependency is a decision.** The policy and its two ledgers are on the page [Dependencies](dependencies.md). *(gate `deps`)*

## 5. The workspace

| | |
|---|---|
| **The crates** | One today: `crates/regn/`, the command. A crate arrives with the RFC that needs it. The workspace names each of its crates, and holds no pattern that takes in a folder by its place. |
| **The compiler** | One for developers, CI and releases. `rust-toolchain.toml` names it by its exact version, and `rustup` reads that file. A gate that builds fails with any other compiler. It is moved on purpose, at the start of a cycle, in a commit of its own. |
| **The lowest Rust version** | 1.85, as Prikk's: whoever can build Prikk can build regn. *(gate `msrv`)* |
| **The lock file** | Committed. Every command of a gate that resolves dependencies says `--locked`, so that none of them can change the file. |
| **Publishing** | Off: `publish = false`, until the owner decides about the names on the registry (open question OQ-10). |

### The lints

The workspace's manifest holds the lints, and every crate inherits them with `[lints] workspace = true`. *(gate `lint`, which makes every warning an error; gate `repo`, for a crate that does not inherit them)*

| Lint | What it takes away |
|---|---|
| `unsafe_code`, forbidden | `unsafe` code. |
| `missing_docs` | A crate without a doc line at its top, a file under `tests/` included; and a public item without documentation. |
| `unwrap_used`, `expect_used` | `unwrap` and `expect`. |
| `indexing_slicing`, `string_slice` | An index, and a slice of a string. |
| `arithmetic_side_effects` | Arithmetic that can overflow or divide by zero. |
| `panic`, `unreachable`, `todo`, `unimplemented` | The macros that end the program. |
| `dbg_macro` | A `dbg!` that was left behind. |
| `print_stdout`, `print_stderr` | `println!` and its three siblings: they panic when the output cannot be written. Shipped code writes with `write!`, and answers the error. |
| `disallowed_methods` | `std::process::Command::new`. Shipped code starts a process in one function only, which will stand in the crate `regn-prikk`; `clippy.toml` names the call. |

**Shipped code never panics on input** (requirement SEC-4). The lints take away the common ways, and not every way: `assert!` is not among them, and many calls of the standard library panic on a wrong index or length. So three things hold the rule together: these lints; from RFC 002 on, tests that run every reader over mutated and truncated input; and the catch of section 6.

**No lint is switched off in passing.** No `allow` and no `expect` of a lint stands in a source file, with two exceptions: the one attribute of test files (section 7), and the one function that starts a process. `clippy.toml` holds one key and no exemption. Where a lint stands in the way, that is a question for an RFC. The form in which an attribute is written does not matter: the gate reads a source file as the compiler's first step does (section 8). *(gate `repo`)*

**Shipped code is the same in every build.** The lints read one build on one system: the one that CI makes on Linux. Code that another build holds, or another system, is code that no lint has read. So a source file that is not a test file holds no `cfg` and no `cfg_attr`, but for the one `#[cfg(test)]` before `mod tests;`; no `include!`; and no attribute `path`. Code for one system needs an RFC first, which extends the lints to that system. *(gate `repo`)*

### The layers

Which crate of regn may depend on which is a table at the top of `tools/gate.py`. Its source is the [architecture](../design/architecture.md), section 5. A crate that the table does not name fails the gate. Changing the table is a change of the architecture, and needs an RFC. *(gate `layers`)*

## 6. A defect of regn never looks like an answer

A panic in shipped code is a defect of regn. Everything that the program does runs inside one catch, in `crates/regn/src/defect.rs`.

- **regn prints one fixed message on standard error**, with the name of the source file and the line where it stopped, and without any folder:

  ```text
  regn: an internal fault (FILE:LINE). This is a defect of regn, not of your input. Please report it: https://github.com/prikk-vcs/regn/issues
  ```

- **Nothing of Rust's own message is printed.** That message can hold a piece of the input, and a path of the machine that built the program.
- **The exit code is 1.** A check that could not finish is never a pass.
- **No profile sets `panic` to anything but `unwind`.** Under `abort` the program ends by a signal and says nothing. *(gate `repo`)*

The catch cannot see a stack that overflows, memory that runs out, a panic while another panic is still unwinding, or a panic in a second thread. The first three end the program by a signal, which is no pass either. The program starts no thread, and the first RFC that starts one says how its panics reach the catch.

**The exit codes** are three, and a program that calls regn sees no other (requirement UX-5):

| Code | Meaning |
|---|---|
| 0 | It holds. |
| 1 | It does not hold, or regn could not find out, or regn could not say. |
| 2 | The command was not understood. |

## 7. Tests

- **A module's tests are in a file of their own:** `foo.rs` has `foo/tests.rs`, declared as `#[cfg(test)] mod tests;`, in exactly this form: no build but a test build then holds a test file. No `#[test]` stands in any other file, and no other attribute that names `test`. *(gate `repo`)*
- **No file is named `mod.rs`.** *(gate `repo`)*
- **Tests of the built program** are under `crates/regn/tests/`.
- **A test names the requirement that it holds**, in a comment of one fixed form on the line before it: `// holds: UX-5`. A later RFC adds the check that lists the requirements which no test names.
- **A test holds the design.** Where an RFC fixes a text or a number, the test holds it word for word.
- **Test code may panic, and says so in one attribute.** A *test file* is a `.rs` file of a crate at one of two places: under the crate's folder `tests/`; or under its folder `src/`, where it is named `tests.rs` or stands below a folder named `tests`. A program under `src/bin/` is a program, whatever its name is, and nothing outside a crate is a test file. Every test file holds this attribute before its first item, and no other file holds it. *(gate `repo`)*

  ```rust
  #![allow(
      clippy::unwrap_used,
      clippy::expect_used,
      clippy::indexing_slicing,
      clippy::string_slice,
      clippy::arithmetic_side_effects,
      clippy::panic,
      clippy::unreachable,
      clippy::disallowed_methods
  )]
  ```

  `dbg!`, `todo!`, `unimplemented!` and the printing macros are left out on purpose: they are leftovers in a test as anywhere else.

- **The tests of the scripts** are under `tools/tests/`. *(gate `proof`, which runs them)*

## 8. The gates

A gate holds one rule of the project. One script runs them, from the root of the repository:

```text
python3 -B tools/gate.py NAME
```

The last line of a run is `gate NAME: PASSED` or `gate NAME: FAILED`, with the commit and whether the working tree was clean. The exit code is 0 or 1.

**A run that you interrupt says neither.** Its last line is `gate: interrupted. Nothing is said about the gate.`, and the script ends as an interrupted program does: no further gate is run, and a shell loop around it stops.

**A gate never skips.** Where a tool is missing, or is there in another version than `tools/versions` names, the gate fails and says which tool. The compiler is such a tool.

| Gate | It holds that | It runs |
|---|---|---|
| `fmt` | the code is formatted | `cargo fmt --all --check` |
| `lint` | no lint fires | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| `test` | the tests pass | `cargo test --workspace --locked` |
| `msrv` | the workspace builds with the lowest Rust version that it declares | `cargo check` with that version, which `rustup` must have installed |
| `doc` | the API documentation builds without a warning | `cargo doc --workspace --no-deps --locked`, with warnings as errors |
| `deps` | no dependency breaks the [policy](dependencies.md) | `cargo deny check`, then `cargo audit`, then a look at where every package comes from, and a comparison of `deny.toml` with the policy. It needs the network. |
| `layers` | no crate depends on a crate that the table of layers forbids | `cargo metadata`, compared with the table at the top of the script |
| `repo` | the rules of the repository hold | A reading of every file that Git tracks, and of the tags. See below. |
| `book` | the book builds without a warning, and no link of the site or of a page beside it leads nowhere | mdBook, then a reading of every built page. See section 11. |
| `rfcs` | the RFC folder follows its policy | A reading of `rfcs/`. See below. |
| `proof` | every gate above fails on each of its planted faults, and names it | See below. |
| `prepush` | what is to hold before a push | The gates that the change touches. See below. |
| `all` | everything | Every gate from `fmt` to `proof`, in the order of this table. It goes on after a failure, and ends with one line for each gate. CI runs it. |

### What the gates need

| Tool | Version | Used by |
|---|---|---|
| Python | 3.11 or newer; nothing beyond its standard library | every gate |
| Git | any | the gates that read the repository: `repo`, `book`, `rfcs`, `proof`, `prepush`. Every gate asks it for the commit of its last line. |
| `rustup` | any; it installs the compiler that `rust-toolchain.toml` names | the gates that build |
| The lowest Rust version | the one that `Cargo.toml` declares as `rust-version` | `msrv`, `proof` |
| mdBook, `cargo-deny`, `cargo-audit` | each as `tools/versions` names it | `book`; `deps`; and `proof`, which proves both |

A gate that lacks its tool says so, and `msrv` says the command that installs the lowest Rust version. The three tools of the last row are installed with `cargo install --locked NAME --version VERSION`. CI builds mdBook without the parts that serve and watch, with `--no-default-features --features search`: the pages that it builds are the same.

### Every gate is proven

A check that was never seen to fail may check nothing. So each gate comes with planted faults, under `tools/fixtures/GATE/`, one folder for each.

The gate `proof` copies the repository **as it is**, plants one fault in the copy, runs the gate on the copy, and is content only with three things together: exit code 1, the last line `gate GATE: FAILED`, and every line of the file `expect` somewhere in the output. A gate that fails for another reason proves nothing.

Because the copy holds the workspace as it is, a rule that is taken out of the workspace is found by its own proof. Switch a lint off in `Cargo.toml`, and `proof` says that the lint's case is not proven.

| In the folder of a case | Meaning |
|---|---|
| `add/` | Files that are copied over the copy of the repository. |
| `append/` | Files that are added, byte for byte, to the end of the file of the same path. Prefer it: the fault is then the one difference to the real file, and a file that is replaced whole goes stale when the real one changes. |
| `not-text` | Names of files, one on a line, to each of which a NUL byte is added. A file that is not text cannot be kept among the planted faults: the gate `repo` would find it there. |
| `tags` | Names of tags that are made in the copy, one on a line. |
| `relock` | If the file is there, the lock file of the copy is made again after planting. A case that plants a crate needs it. |
| `expect` | The words that the failing run must print: every line of the file. They name the planted thing, and not only the kind of failure. |

Three things follow for whoever changes a rule:

- **A new lint needs its planted fault.** `proof` fails while the workspace names a lint that has no case, and while a case names a lint that the workspace does not have.
- **A new check needs its case, and the script must know it:** the list `CASES` at the top of `tools/gate.py`.
- **A copy that did not prove its case stays**, under `target/proof/`, and the gate says where. Read it, then run `proof` again.
- **A file under `tools/fixtures/` belongs to a case.** One that no case reads fails the gate.
- **One proof at a time in one folder.** A second one would remove the copies of the first, so it fails and says so.

The gate also runs the tests of the scripts, under `tools/tests/`.

### The rules of the repository

The gate `repo` reads every file that Git tracks. The planted faults under `tools/fixtures/` must look like what it forbids, so they are held to two things only: each is a plain file of text, and none holds a text with the shape of a token.

| Rule | It fails on |
|---|---|
| **Every tracked file is a plain file of text.** | A link; a repository inside the repository; a name that is not UTF-8; a file that holds a NUL byte, or that is not UTF-8. The gates read nothing else: a file of another kind would pass every other rule unread. |
| **Nothing private is committed.** | In the text of a file or in its name: a home directory path; the name of the folder that the project keeps out of Git, anywhere but in `.gitignore`; an e-mail address; an IPv4 or IPv6 address, unless it is a loopback address or of a range that is kept for documentation; a hardware address; a line of a private key, in the forms that programs write; a text with the shape of a token of a large host. |
| No file is named `mod.rs`. | Such a file. |
| A test stands in a test file, and a test file in a test build only. | In a source file that is not a test file: an attribute that names `test`, but for `#[cfg(test)]` before `mod tests;`; a `mod tests` in any other form than `#[cfg(test)] mod tests;`. A manifest that names the file of a target or of the build script. |
| Every crate inherits the lints. | A crate's manifest without `[lints] workspace = true`; a manifest that cannot be read. |
| One workspace holds every crate, and names each. | A package in the manifest at the root; a member that is not the folder of one crate under `crates/`, such as a pattern; a folder that the workspace leaves out; a second workspace; a crate that the workspace does not name. |
| No lint is switched off in passing. | A test file without the attribute of test files, or with it twice; that attribute in any other file; any other attribute that holds `allow` or `expect`, in whatever form it is written; an attribute that holds a variable of a macro; a key in `clippy.toml` other than `disallowed-methods`; a second configuration of Clippy. |
| Shipped code is the same in every build, and the gate reads all of it. | In a source file that is not a test file: `cfg_attr`; a `cfg` other than the one before `mod tests;`; `include!`; an attribute `path`. A source file that cannot be read as Rust. |
| A panic can be caught. | `panic` set to anything but `unwind` in a profile. |
| No configuration of Cargo is tracked. | A file in a folder `.cargo`. Such a file can change what every build does, and what `cargo audit` passes over. |
| One function starts a process. | `#[allow(clippy::disallowed_methods)]` outside the crate `regn-prikk`; a second one inside it; one that does not stand on a function. |
| Every action is pinned. | A `uses:` in a workflow that does not name a commit by its forty characters. |
| A workflow may do what its list gives it. | A workflow file that the list `WORKFLOWS` at the top of the script does not name; one that starts on other events than its list names; an action that its list does not name; a workflow without `permissions:` at its top; a job that the list does not name, where it names the jobs; a permission that the list does not give to that job; a use of a secret, or of the token of the run; an expression that reads what the list `READABLE` does not hold; `continue-on-error`; and whatever the gate cannot read with certainty. |
| A tag is a bare version. | A tag that is not three numbers with dots between them. |
| Every dependency is declared once. | A dependency in a crate's manifest that does not say `workspace = true`. |

**The rule for private things is a net, not a proof.** Its patterns are broad on purpose, and a reviewer still reads every change.

**A false alarm of the rule for private things** is answered by an entry in the list `ALLOWED` at the top of `tools/gate.py`: the file, the text that was found, and the reason why that text is not private. A review reads the entry. An entry that the gate no longer needs fails the gate, so that none outlives its reason. No entry can allow a key or a token, and an entry without a text fails the gate. **Never narrow a pattern until the repository passes.**

**How a source file is read.** The gate does not search the text. It reads the file as the compiler's first step does: comments are dropped, what stands in quotes is not read, a raw identifier is the word that it names, and white space is what Rust takes for white space. So an attribute in a comment or in a text is not found, and an attribute that is written in an unusual form is. A source file that cannot be read in this way fails the gate. Macros are not expanded: what a macro of another crate adds is not seen, and the [policy on dependencies](dependencies.md) is what stands against that.

**How a workflow is read.** Python's standard library reads no YAML, so the gate knows plain block structure only, and **fails on what it cannot read with certainty**: a control character, and any space other than U+0020; a list or a mapping in brackets or braces, but for `permissions: {}`; a tag; an anchor; a key in quotes or in its long form; a text in quotes that goes on in the next line, or that holds an escape; a text on a line of its own; a block of text that states its own indentation; an expression that does not end on its line; a second document; `on:` or `permissions:` in a short form; the word `permissions` anywhere but at the top of the file and at the top of a job. Write a workflow plainly.

**What an expression of a workflow may read** is the list `READABLE`: the workflow's own `matrix` anywhere; `github.ref`, `runner.temp` and the output of a step outside a script only. The host puts the value into the file before anything else reads it, so inside a script it becomes a part of the script. An expression holds names, texts in quotes and comparisons, and nothing else.

**To give a workflow more, change the list first:** that is a change of RFC 001, section 7.9.

**What the gate does not hold** is what a workflow does: which commands its scripts run, on which machine, and whether a job runs the gates at all. A review reads that.

### The RFC folder

The gate `rfcs` holds what the lifecycle policy names as invariants. It fails on:

- a file under `rfcs/` at a place that the policy does not name: the places are the index, an RFC in the folder of its state, a file of a handoff in the folder of its RFC, and a template;
- a file in a folder of a state that is not named `NNN-slug.md`;
- a status that does not begin with the word of its folder: `Proposed` in `proposed/`, `Accepted` in `accepted/`, `Implemented` in `done/`, `Withdrawn` or `Superseded` in `archive/`. The status is the first line `**Status.**` outside a block of code;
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
| `book` | When a Markdown file or anything under `docs/` changed, or when a file is gone from its place: a page may lead there. |
| `proof` | Whenever the whole workspace is checked. |

Where the difference cannot be found, everything is checked. A file that was moved counts at both of its places. The gates `doc`, `deps`, `layers` and `msrv` are left to CI, which runs everything.

Its heavy steps, which are `lint`, `test` and `proof`, run through the guard of section 9, without your doing. A `prepush` that you interrupt still says what the guarded part cost.

## 9. Heavy runs

A build or a test run can take a whole machine. On a developer's machine such a run goes through the guard:

```text
python3 -B tools/heavy.py -- COMMAND…
```

| The guard | How |
|---|---|
| runs the command at the lowest priority | `nice -n 19`, and `ionice -c 3` where the system has it and allows it. |
| on at most half of the cores | It sets `CARGO_BUILD_JOBS` and `RUST_TEST_THREADS` to half of the cores, and keeps a lower number that is already set. |
| one guarded run at a time | It holds a lock of the user for the time of the run, and waits while another guarded run holds it, in whatever folder that one runs. The lock is a file in the user's runtime folder, or in the system's folder for temporary files. Before the start it also waits while the load of the machine is above half of its cores. |
| pauses the run while the processor is too hot | It reads the temperature before the start and every five seconds. At 85 °C it stops the processes of the run, and under 70 °C it lets them go on. **It never ends a run for heat.** A reading that fails during a pause changes nothing. A pause that lasts is said again every five minutes. |
| names a run that stalls | A run that uses no processor time for five minutes is named. The guard does not end it: that is yours to decide. |
| prints the cost | The duration, the time paused, and the highest temperature. |

Every line of the guard starts with `heavy:`. The command gets no input from the keyboard.

**Its exit code is the command's.** A command that a signal ended gives 128 and the number of the signal. Two codes can be the guard's own: 2 where it does not start, for a wrong call or a limit that is not allowed, and 127 where the command cannot be started.

**An interrupt reaches the command through the guard.** The guard lets a paused run go first, waits for the command to end, prints the cost, and then ends as an interrupted program does. A request to end, a hang-up and a quit are passed on in the same way. A signal that was ignored where the guard was started stays ignored.

**A stop from the keyboard stops the run with the guard**, and when you let the guard go on, the run goes on.

**A guard that is killed outright can pass nothing on.** A run that was going on then goes on at its low priority, with nobody watching it. A run that was paused is ended by the system (seen on Linux, 2026-12-29).

**On a machine that other work keeps hot, a guarded run can wait for a long time.** A step of ten seconds was seen to stay paused for 56 minutes (2026-12-28). The guard says every five minutes that it still waits, and never gives up. Plan heavy runs to be few: the light gates by themselves, and the heavy ones once, in `prepush`.

**The gate `prepush` uses the guard by itself**, as one session for `lint`, `test` and `proof`: one lock, one wait for the machine, one cost. Any other heavy run is yours to guard, for example:

```text
python3 -B tools/heavy.py -- python3 -B tools/gate.py all
```

**The limits can be lowered, and never raised:**

```text
REGN_HEAVY_PAUSE_AT=80 REGN_HEAVY_RESUME_AT=65 python3 -B tools/heavy.py -- COMMAND…
```

A higher value is refused, and so is a first limit that is not above the second.

**A guard inside a guard does not guard again.** The guard sets `REGN_HEAVY=1` for what it starts, and a guard or a gate that finds it runs its command as it is. The inner one would otherwise wait for the lock that the outer one holds. The mark is believed only while a guarded run holds the lock: a shell that kept the mark from an earlier run is guarded as any other, and the guard says that it found a leftover.

The rules are for a developer's machine, and do not apply in CI. The guard was built and tried on Linux. Elsewhere it does what the system allows, and says once, for each thing, what it could not do: by its code it finds no sensor on macOS, and on Windows it can neither read the load nor pause a run. That was not tried.

## 10. CI

The workflow `.github/workflows/ci.yml` runs on every push and on every pull request.

| Job | System | What |
|---|---|---|
| `all` | Linux | `python3 -B tools/gate.py all`: every gate. |
| `test` | macOS, Windows | `gate.py test`: the tests, because the tool is to run there. |

- **CI runs what you can run.** A job is one call of the gate script, with the compiler of `rust-toolchain.toml` and the tools at the versions of `tools/versions`. Nothing is checked in CI only.
- **How to read a failure.** Go to the end of the job's log. `all` ends with one line for each gate, and the first `FAILED` names the gate. Above it, that gate's own lines say what it found, each with its file and line. Then run the same gate on your machine.
- **What CI may do** is two lists at the top of the gate script, `WORKFLOWS` and `READABLE`: the events that start a workflow, the actions that it uses, the permissions of each job, and what an expression may read. Every job of `ci.yml` may read the repository, and nothing more. Every action is pinned by its commit. No workflow names a secret or the token of the run. The checkout uses that token, as every action can, and does not leave it behind. No action that keeps anything from one run to the next is on the list. *(gate `repo`)*
- **A pull request from a fork** runs the same jobs, with a token that can read and nothing more.
- **A newer push to a branch ends the run of an older one.** On `main` every commit gets its answer.
- **Whoever pushes to `main` watches CI to its end.** A red `main` is that person's only work until it is green again.
- **A job that never started is no answer.** The hosted service can lack a machine, for macOS most of all. It then ends the job after about a quarter of an hour without having run it, and the run is shown as failed. Seen on the first run of this workflow, 2026-12-28. Start that job again from the page of the run.

The three tools are built from source on every run, which takes minutes. A cache would be one more thing that CI may do, and needs a decision.

## 11. The book and the site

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
| **When** | On every push to `main` that changes `docs/`, while regn has no release. By RFC 001 the site is published on a release tag from 0.1.0 on, so that it says what the newest release does. The switch is made in the commit that is tagged, and the owner has the last word on it (RFC 001, section 14). |
| **What stops it** | A build that fails, and any warning of mdBook. The site then stays as it was. |
| **What it may do** | The job that builds may read. The job that publishes may write to the site and nowhere else. Every action is pinned by its commit and comes from the list, and no step names a secret or the token of the run. *(gate `repo`)* |
| **Which mdBook** | The version that `tools/versions` names, as in CI. |

## 12. Where to ask

A question about the design is a question to the architect. The answer goes into the RFC or the handoff that it concerns, so that the next reader finds it there.
