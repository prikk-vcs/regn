# Handoff of RFC 001 — The ground

| | |
|---|---|
| **RFC** | [RFC 001, The ground](../../done/001-the-ground.md) |
| **Release** | 0.1.0 |
| **Written** | 2026-12-28, by the architect. |
| **Built by** | The architect, by the owner's decision of 2026-12-28 ([ADR 0017](../../../docs/src/adr/0017-the-architect-builds-the-ground.md)). |

A handoff says how to build what the RFC decided. It never changes what the RFC decided: where the two disagree, the RFC is changed first.

## 1. Purpose

When every unit is done:

- regn is a Cargo workspace with one crate and one command, `regn`, which prints its version and its help and does nothing else;
- every rule of the house that a check can hold is held by a gate, and every gate was seen to fail on a planted fault;
- CI runs the gates on Linux, and the tests on macOS and Windows as well;
- the pages for contributors describe what exists;
- 0.1.0 can be tagged, when the owner authorizes it.

## 2. What to read first

1. [RFC 001](../../done/001-the-ground.md), whole. It decides. Section 16 says what the builder may decide and what not.
2. The decision records [0015, the shared rules](../../../docs/src/adr/0015-the-shared-rules.md), and [0017, who builds the ground](../../../docs/src/adr/0017-the-architect-builds-the-ground.md).
3. [Working on regn](../../../docs/src/project/development.md).
4. In the [requirements](../../../docs/src/project/requirements.md): PU-8, SEC-4, SEC-8, SEC-9, OPS-4 and UX-5.
5. In the [threat model](../../../docs/src/design/threat-model.md): T-15, T-16, T-17 and T-21.

## 3. What holds for every unit

- **The RFC decides.** Where a unit and the RFC differ, the RFC is right, and the unit is corrected. Where the RFC cannot be built as written, the RFC is changed first, in a commit of its own that says why, and the history of the RFC lists the change.
- **Every commit on `main` builds.** A commit message has one sentence that says what the commit does, and a body that says why.
- **Before a push.** From unit 03 on: `python3 -B tools/gate.py prepush`. Until then, the commands of the gates that exist are run by hand, and the review request names them.
- **A heavy run** goes through the guard from unit 04 on. Until then it is started at the lowest priority and on at most half of the cores, by hand.
- **Whoever pushes watches CI to its end**, from unit 05 on. A red `main` is that person's only work until it is green again.
- **Tests.** A module's tests are in `foo/tests.rs`. Tests of the built program are under `crates/regn/tests/`. Every test file carries the one attribute of section 7.3 of the RFC. Every test names the requirement that it holds, on the line before it: `// holds: UX-5`.
- **Every check comes with a planted fault** on which it fails and which it names.
- **Words.** The [glossary](../../../docs/src/reference/glossary.md) binds a message as it binds a page. A message says what was found and where.
- **Nothing private** enters a tracked file: section 7.7 of the RFC. What is planted under `tools/fixtures/` is made up.
- **No dependency** is added, neither to the program nor to the scripts. The scripts use Python's standard library, from 3.11 on.
- **Documentation moves with the code.** A unit updates the pages that describe what it changes, in the same commit or the next. Unit 06 completes them.
- **Evidence.** A unit ends with a review request in the form of [`templates/review-request.md`](../../templates/review-request.md): exactly what was run, on which commit, with which result, and what was not run. Nothing is reported as passed that was not run on the commit that the request names.

## 4. When to stop and ask

Stop that part of the work and write a question, instead of deciding, when:

- the RFC, a unit, the code or a design page contradict each other;
- a public interface, a fixed text or an exit code would have to change;
- a security or privacy boundary would move;
- a dependency would be added, to the program or to the scripts;
- an acceptance criterion cannot be tested as written;
- the work turns out to be much larger than described.

Go on with what does not depend on the answer.

Because the architect builds this handoff, a question about the design is answered by changing the RFC or this handoff first, in a commit of its own. **A question that is the owner's is put to the owner, and is never answered by building:** anything that would change a requirement, the list of gates, what CI may do, a setting of the repository, or the release.

## 5. The units

In the order of the build.

| Unit | Title | Depends on | Outcome of its review |
|---|---|---|---|
| [001/01](01-the-workspace-and-the-command.md) | The workspace and the command | | Read 2026-12-29. Found sound; one test was missing (finding 9). Answered 2026-12-29. Second reading: the new test found sound. |
| [001/02](02-the-gates-that-build.md) | The gates that build, and the proof | 01 | Read 2026-12-29. The proof found sound; notes on its cases. Answered 2026-12-29. Second reading: **changes needed**, findings 5, 6 and 12. Answered 2026-12-29. |
| [001/03](03-the-gates-that-read.md) | The gates that read, and the two that run others | 02 | Read 2026-12-29. **Changes needed:** findings 2 to 7, 10, 14, 15 and 17 to 20. Answered 2026-12-29. Second reading: **changes needed**, findings 1 to 4, 7, 8 and 12 to 14. Answered 2026-12-29. Third reading: every answer held; **changes needed**, findings 1 to 4, 6 and 7. Answered 2026-12-29. |
| [001/04](04-the-guard.md) | The guard for heavy runs | 03 | Read 2026-12-29. **Changes needed:** findings 1, 8 and 11 to 13. Answered 2026-12-29. Second reading: **changes needed**, findings 9 to 12. Answered 2026-12-29. Third reading: every answer held; two notes, stated in the RFC. |
| [001/05](05-ci.md) | CI | 04 | Read 2026-12-29. The workflow found sound; its words about the token were not (finding 16). Answered 2026-12-29. Second reading: notes on the commit of an action and on the matrix. Answered 2026-12-29. |
| [001/06](06-the-pages.md) | The pages | 05 | Read 2026-12-29. **Changes needed:** finding 16. Answered 2026-12-29. Second reading: **changes needed**, finding 15. Answered 2026-12-29. Third reading: **changes needed**, finding 5. Answered 2026-12-29. |
| [001/07](07-the-release.md) | The release 0.1.0 | 06, the reading of the whole, and the owner | The commit of the release is built, with the security review. **Done on 2026-12-29.** The owner authorized the tag, and the architect made it. The site's workflow published the book from it, and the site shows the book of the tag. CI on the tag: Linux and Windows passed, and the service had no machine for macOS (unit 07). The site's environment no longer allows `main`. |

**Who reviews.** Nobody reviews their own code, and here the architect builds. So units 01 to 06 are read as a whole, against the RFC, by a reviewer who did not build them and who does not get the builder's account of them ([ADR 0017](../../../docs/src/adr/0017-the-architect-builds-the-ground.md)). The table holds the outcome for each unit, with the date. Unit 07 does not start before that reading is answered. Section 7 holds both readings and their answers.

## 6. Done

Beyond each unit:

- every acceptance criterion of the RFC, section 15, is met, and the last review request says where each is shown;
- `python3 -B tools/gate.py all` passes on a clean checkout on Linux, and CI is green for `all` and for the tests on macOS and Windows, on the commit that is to be tagged;
- the security review of the release is written: the catch, the paths of output, what the workflows may do, and the patterns of the gate `repo`;
- the threat model says that control C-21 is built;
- the changelog has its section, and the pages describe what exists;
- the reading of the whole is done and answered;
- the owner has authorized the tag.

## 7. The reading of the whole

### The first reading

**Who read.** The owner had named no reviewer, so the architect chose one: a reviewer that did not build the ground, read the repository at the commit of unit 06 against RFC 001, was given no account of the build, and changed nothing. **The owner may name another reviewer** ([ADR 0017](../../../docs/src/adr/0017-the-architect-builds-the-ground.md), point 3), and the development team's first reading is still to come.

**What it gave**, on 2026-12-29: one fault that broke a promise, seven ways past a gate or the guard, twelve smaller points, and notes. The weights are the reviewer's. Every answer was committed on the same day. Where the design changed, RFC 001 was changed first, and its history lists the change.

**The one thought behind most answers:** a gate searched the text of a file for a forbidden form, and whoever wrote the thing in another form passed it. A gate now reads a file as the tool that it guards reads it, and fails on what it cannot read with certainty (RFC 001, section 6.2).

| | Weight | What the reading found | Answer |
|---|---|---|---|
| 1 | blocker | `prepush` ran its proof outside the guard, while the page said that its heavy steps go through it. | Corrected. The run of `prepush` holds the session of the guard, and a test holds that every heavy step goes through it. A `prepush` that is interrupted prints the cost. |
| 2 | major | The reader of workflows read valid YAML in another way than the host does: a carriage return and two more characters as the end of a line, steps in brackets or behind a tag, a list in brackets that goes on. | The reader refuses every form that it cannot read with certainty. RFC 001, section 7.9, lists them. |
| 3 | major | The rule for secrets was passed by a call, by `secrets: inherit`, and by an index into `github`. | An expression holds names, texts in quotes and comparisons, and reads what a list holds. The key `secrets` is a finding. |
| 4 | major | Forms of an attribute passed the rule that no lint is switched off: a comment inside the attribute, a raw identifier, a character that only Rust takes for white space, an attribute that a macro makes, a `cfg` for another build or system, `include!`, `#[path]`. Forms of `#[test]` passed likewise. | The gate reads a source file as the compiler's first step does. Shipped code holds no `cfg`, no `include!` and no attribute `path`. RFC 001, section 7.3. |
| 5 | major | One NUL byte took a file out of every rule, and a tracked path that could not be read was passed over. | A new first rule: every tracked file is a plain file of text. |
| 6 | major | Shipped code could stand in a test file: `mod tests;` without `#[cfg(test)]`, or a crate named `tests`. | A test file is exactly defined, `mod tests` has one form, and no manifest names the file of a target. |
| 7 | major | An entry of the allow list with an empty text allowed every key and token of its file. | No entry allows a key or a token, and an entry without a text fails the gate. |
| 8 | major | The guard passed an interrupt and a request to end on, and nothing else: a hang-up, a quit and a stop from the keyboard left the run alone. | A hang-up and a quit are passed on. A stop from the keyboard stops the run with the guard. What a guard that is killed outright leaves behind was measured and is stated. *Not taken:* letting the command hold the lock as well. A run that stays stopped would then hold it for ever. |
| 9 | minor | No test held that nothing of Rust's own message is printed. | A test counts the calls of Rust's own hook, inside the catch and outside it. |
| 10 | minor | A crate outside the workspace escaped the lints and the layers. | A new rule: one workspace holds every crate, and names each. |
| 11 | minor | A mark that was left in the environment switched the guard off, and so does `CI`. | The mark is believed only while a guarded run holds the lock. `CI` still switches the guard of `prepush` off: the rules are not for CI, and the RFC now says so. |
| 12 | minor | The lock: where it lives, another user, and every error taken for a lock that is held. | An error that does not mean "held" is said, and the run goes on. Where the lock lives is an open point: RFC 001, section 14. |
| 13 | minor | One reading of the temperature that failed ended a pause. | Corrected: a paused run waits for a reading that lets it go. |
| 14 | minor | `prepush` did not see the old place of a moved file, or a file that is gone. | Both are seen, and `book` runs when a file is gone. |
| 15 | minor | What the rule for private things never read: links, files under the planted faults that no case uses, more forms of a key, the home of the administrator, a hardware address with full stops, an e-mail address in any file named as a licence. | A link fails the first rule and a stray file fails the proof. The patterns are wider. The exemption for licence texts is gone: no licence text here holds an address. |
| 16 | minor | Pages that said more than was done: that the token of the run is not used; that nothing is kept between runs; that a gate holds "no standing exception"; "from anywhere in the repository"; "fails on what it cannot read with certainty"; "says once what it could not do"; and that nothing in shipped code can end the program unasked. | The checkout uses the token, and the pages now say that no workflow names it. A list of actions holds that nothing is kept. `deny.toml` is compared with the policy. The other sentences are corrected, or are true now. |
| 17 | minor | The gate `rfcs`: files outside the four folders, a status that only begins like a word of the policy, a status inside a block of code, a stray file under `handoffs/`. | Each is a finding now. |
| 18 | minor | The reader of Markdown links: fences, and forms of a link that it does not read. | A block of code is read as CommonMark fences it. The other forms are a stated limit: RFC 001, section 6.2. |
| 19 | minor | The rule for `panic` knew one word, and passed over a file that it could not read. | Anything but `unwind` fails, and no configuration of Cargo is tracked at all. |
| 20 | minor | Nothing held what starts a workflow. | A list of events for each workflow. |
| 21 | notes | Five cases expected words that name a kind of failure. Colours in mdBook's output could hide a warning. The rule for tags took any digit. A request to end outside a guarded step. Two proofs in one folder. The guard's own exit codes. A signal that was sent twice, an interrupt that was ignored and then was not, a wait that was said once. A test that compared with the wrong handler. A panic during unwinding, missing from what the catch cannot see. The command that installs mdBook. Git and the lowest Rust version, missing from the contributing page. A second home of mdBook's version. No reason given for the key `homepage`. | Each is corrected or stated. A case may hold several lines of words, and names the planted thing. |
| 22 | notes, not taken | That the tests take the version from the build. That the list of hidden characters is too short. | The manifest is the one home of the version, and a test holds the text. The list is RFC 002's: an open point, in RFC 001, section 14. |
| 23 | criterion 2 | Six things that a rule looks for had a test and no planted fault: a second configuration of Clippy, `panic` in a configuration of Cargo, the attribute not on a function, a job that the list does not name, the token of the run, a private thing in the name of a file. | Each has its planted fault, and so has each new rule. Three things cannot be kept as files: RFC 001, section 12, says which, and what holds them. |

**What the reading found sound:** the crate, with its texts, its table of hidden characters and its exit codes, and no way to a panic; the removal of a copy and the proof; the guard while it lives; the plain forms of permissions; the check of the site; the lists against the RFC; `ci.yml`; the rules of dependencies; and the requirement named on every Rust test.

**What the answers added.** A second look by the builder at the corrected code found more of the kind that the reading had found, and closed it: a program named `tests` under `src/bin/`, which Cargo builds and the definition took for a test file; a build script that a manifest moves; an escape in double quotes that spells the beginning of an expression; a text of a script that goes on in the next line; a space that is not U+0020; and a configuration of Cargo, which could switch off anything. Each has a test. *Corrected after the second reading:* the text said here that each also has a planted fault where a file can hold one. Four of them had none, and they have one now.

**What this reading is not.** It was one reading, by a reviewer of the architect's choosing. It does not replace the team's first reading, and it does not authorize the tag.

### The second reading

**Who read.** The answers to the first reading were new code that nobody but their builder had read. So a second reviewer read them, again of the architect's choosing, and another one than the first. It got the repository at the commit of the corrections, the first reading's report and this section, and no account of how the corrections were made. It changed nothing.

**What it gave**, on 2026-12-29: no fault that broke a promise, six ways past a gate that somebody has to want, nine smaller points, and notes. The weights are the reviewer's. None of the six is a form that a contributor writes by accident. Where the design changed, RFC 001 was changed first, and its history lists the change.

**The one thought behind most answers.** The first corrections made a gate refuse the forms that it could not read. That was still a list of forbidden forms, and a form outside the list passed: an anchor whose name begins with a hyphen, a table of a manifest under its old name. **A gate now accepts a list of forms, and never whatever is left when the forbidden forms are taken away** (RFC 001, section 6.2). A workflow is written in one plain form, a manifest holds what a list names, and shipped code defines no macro.

| | Weight | What the reading found | Answer |
|---|---|---|---|
| 1 | major | Behind an anchor whose name begins with a hyphen, a workflow said anything: an action that is not pinned, a secret spelled with escapes, `continue-on-error`. | The reader of workflows accepts one plain form and refuses every other. A key is a plain name with its colon behind it, and a text begins with a letter, a digit or one of four marks, or stands in quotes: nothing can stand before either. RFC 001, section 7.9. |
| 2 | major | A byte order mark before a line for a shell hid the first lines of a source file from the gate, and not from the compiler. | No tracked file begins with a byte order mark, and the reader of source files refuses one. Measured: the compiler does what the reading said, and an `allow` in the hidden line held. |
| 3 | major | A macro of the same crate wrote what the rules look for: an attribute, `mod tests;`, a call of `include!`. `include!` also passed under a name that a `use` gave it. | **Shipped code defines no macro**, and names `include` in no `use`. Measured: eight of the thirteen Clippy lints are silent on what a macro of the crate writes, so reading the body of a macro would not have been enough. An attribute that a variable follows in place of its bracket is a finding in every source file. |
| 4 | major | A manifest that said `[project]` was no crate for the rules, and `[dev_dependencies]` was not read. | **A manifest holds what a list names, and nothing else** (RFC 001, section 7.1). Every key of the shared package data is inherited, the edition among them. |
| 5 | major | `cargo deny` reads exceptions for licences from a second file, and no gate looked at it. | No such file is tracked. The gate `deps` names the policy file to `cargo deny`, and does not run beside a file from which one of its two tools would read an exception: in the repository, above it, or in Cargo's own folder of the user. Shown on a planted crate with a licence that is not allowed: `cargo deny` alone passed it beside such a file, and the gate failed. |
| 6 | major | A crate that lay among the planted faults could be built into the program by a path, and no rule read it. | A path in the workspace's dependencies names the folder of a tracked crate under `crates/`, and no manifest stands anywhere else. The gate `layers` asks Cargo itself where each crate stands and where each path leads. |
| 7 | minor | A script that went on in a line with a dash was read as an entry of a list, and what it read as outside a script. | The lines of a workflow form one tree. A line that stands deeper than a text is refused. |
| 8 | minor | A condition in quotes was read as a text, so a call passed in it. | The quotes are taken off before the condition is read. A condition is one text on the line of its `if:`. |
| 9 | minor | A mark that was left over was believed while any other guarded run held the lock. | The mark names its run, and the file of the lock holds the same name. The mark is believed only where the two agree. |
| 10 | minor | In `prepush`, a reader of the output that went away ended the guard and left the run alone. | A sentence that the guard cannot say ends neither the guard nor the run. A gate whose output is gone ends as a program does whose reader went away, after the guarded step. |
| 11 | minor | A pause was not said again while the temperature could not be read. | It is said again every five minutes, with a reading or without one. |
| 12 | minor | Tests and planted faults held less than the pages said: that `lint` and `test` of a `prepush` are guarded; two of the three things that a test was said to make; four planted faults that the text above claimed; and more that a change of the scripts could break unnoticed. | Each named thing has its test now, and the four have their planted faults. RFC 001, section 12, says what a planted fault proves and what a test does. *Below* is how that was tried. |
| 13 | minor | The edit of `docs.yml` for 0.1.0 could not be written as the RFC said: the gate refused every condition that says "on a release tag". | An expression may read `github.ref_type` outside a script, and a test holds that the gate takes the workflow in the form of the release. |
| 14 | minor | A block of code was not passed over "as CommonMark fences it": in five forms a renderer showed a link that the gate had not read. | The sentence is withdrawn. Outside the book the gate is a check of links against slips: it knows one form of a block, of a span and of a comment, and refuses a list of other forms (RFC 001, section 6.2). |
| 15 | minor | Sentences that said more than the code holds: the date and the state of the working page; "three things" above five; "the form of an attribute does not matter"; "no exception" in the policy; that an anchor is refused. | Each is corrected, or true now. |
| | notes | The list named an action and not its commit. An expression could stand in the matrix, and a script could read it there. `CI` with any text switched the guard of `prepush` off. Two short windows in which a stop from the keyboard reached the guard alone. `cfg_select!`. A folder `.Cargo`. Two attributes of one name on a tag of a page, and `srcset`. | The list holds one commit for each action. No expression stands in or below `strategy:`. Only `CI=true` switches the guard off. Both windows are closed. `cfg_select!` is refused, the name of the folder is read without regard to case, and a page is read as a browser reads it. |
| | notes, stated | A request to end that reaches a gate outside a guarded step ends the command that the gate started, and not what that command started. Work that leaves the group of processes is neither paused nor limited. | Both are limits, and RFC 001, section 7.10, states them. |
| | notes, not taken | Refusals that are wrong and have a clear sentence: the word `permissions` in the name of a step; a list in brackets, such as `branches: [main]`; a field or a variable named `cfg` in shipped code; a number in a condition. | Each costs another word or a plainer form, and a rule that knew the exceptions would be a search again. One was taken: `true`, `false` and `null` in a condition now get the sentence that fits them. |

**What the builder found while answering,** beyond the reading, and closed: the lints that are silent in a macro, which decided the answer to finding 3; `autotests = false`, under which `cargo test` passed beside a failing test; `[lib] test = false` and `[patch]`, of the same kind, and all three are what made the list for manifests a list of what is allowed; a build script, which needs no line in a manifest; a key such as `Uses:` in another case; an expression in `shell:`; `if:` as a block; a second `jobs:`; texts that the first form of the new reader passed and a second reader of YAML refused, which is why the lines form one tree; a comment directly below a row of a table, and a backtick inside a tag, where a renderer of Markdown differed from the gate; and a fault of the guard itself, which had asked `nice` for 19 and got 15 from a terminal with a priority of its own.

**The criterion for planted faults.** The second reading asked what "one planted fault for each rule" means where a rule can be broken in many forms. RFC 001, section 12, now says it: a planted fault proves that the gate, as the program that CI runs, fails for a rule and names the fault, and a rule has at least one; each form has a test of the scripts. So the list of the reading's finding 12, of forms with a test and no planted fault, is answered by the criterion and not by more planted faults, but for the four that the text had claimed.

**How the answers were checked,** beyond the tests and the planted faults. Each was done by hand, with scripts and with second readers that are no part of the repository.

- **Every input of the second reading** was tried again on the corrected scripts. Each is found.
- **The reader of workflows beside a reader of YAML**, PyYAML 6.0.5: 150,000 changed texts of a small workflow and of the two real ones. The gate passed 15,982 of them. PyYAML could read each of these, and read in none another action, key, permission, event or script than the gate did. The first form of the new reader had failed this comparison: it passed texts that PyYAML refuses.
- **The reader of Markdown beside a renderer**, md2html 0.6.0: 360,000 made-up texts, half in CommonMark and half in the dialect with tables. 13,750 of them were in the form that the gate accepts, and the gate read 26,870 links in them. In none did the renderer show a link that the gate had not read. As a control, the same comparison without the refusals found such a text in 383 of 4,000.
- **Single checks taken out.** 151 small changes of the two scripts, each of which takes out or weakens one check that the answers added or changed. A test noticed 137 of them, and a planted fault one more. Nothing noticed 13: seven in the reader of workflows and its lists, one in how `prepush` gives the guard its voice, and five in the guard. Each of the 13 has a test now, and the trial was repeated for them.
- **The tools themselves.** What the compiler, Clippy, `rustfmt`, Cargo and `cargo deny` do with the inputs of the reading was measured: RFC 001, section 3.

The scripts have 159 tests, and the gates 105 planted faults: 63 of them for the gate `repo`.

**What this reading is not.** Like the first, it was one reading by a reviewer of the architect's choosing. It ran no compiler, no Cargo and no mdBook, and it could not ask the host of the workflows; what it said of those tools was measured afterwards by the builder, and RFC 001, section 3, holds the results. It does not replace the team's first reading, and it does not authorize the tag.

**The answers to the second reading were new code again.** They were checked by programs, as this section says. Whether a reviewer reads them before the tag was the owner's to say, and the owner said so: the third reading, below.

### The third reading

**Who read, and why.** The architect asked the owner whether the two readings were the reading that [ADR 0017](../../../docs/src/adr/0017-the-architect-builds-the-ground.md) asks for, and recommended that the answers to the second be read before the tag. The owner accepted that on 2026-12-29. So a third reviewer, started by the architect, read the repository at the commit of those answers against RFC 001. Like the two before, it had built nothing of what it read, got no account of the build beyond what the repository holds, and changed nothing. It was given the second reviewer's own report.

**What it gave**, on 2026-12-29: *corrections required, narrowly*. **Every answer to the second reading holds**, for the inputs of that reading and for the neighbouring forms that the third reviewer tried. One way past a gate was left, older than those answers, and six smaller points, and notes. The weights are the reviewer's.

**The one thought:** the second reading's lesson had not been applied to the oldest rule. *A gate accepts a list of forms* was written into the RFC, and the rule for attributes still searched for two forbidden words.

| | Weight | What the reading found | Answer |
|---|---|---|---|
| 1 | major | **A lint is switched off with `warn`.** The rule for attributes looked for `allow` and `expect`. An attribute that sets a lint to `warn`, with the group `warnings` beside it, lowers what the workspace denies: Clippy prints and passes. | Measured, and true (RFC 001, section 3). **A source file holds the attributes of a list**, and every attribute that names a level of a lint is a finding, `warn`, `deny` and `forbid` among them. The list is in the RFC, section 7.3. `rustfmt::skip`, which lets unformatted code pass, is refused by it as well. *Not taken:* failing a gate on every warning that its tool prints; the RFC says why, in section 13. |
| 2 | minor | Nothing held what the shared package data says. A workspace of an older edition passed, and the reader of source files reads the tokens of edition 2024: under edition 2018 the compiler reads one of its texts as three tokens, and an attribute inside it counts. | Measured, and true. The gate holds the edition and `publish = false` by their value. |
| 3 | minor | A test attribute under another name passed the rule for test files: `use std::prelude::v1::test as check;`, then `#[check]`. | Measured, and true. The list of attributes refuses the new name. And no `use` in shipped code names `test`, `derive` or `global_allocator`, so that none of them can take the name of an attribute of the list. |
| 4 | minor | A tracked file that Git was told not to look at was not read, and the last line said "clean tree". A pre-push would then check less than is pushed. | A file that Git is told not to look at is a finding of the first rule: `skip-worktree`, a sparse checkout, and `assume-unchanged`, which the builder found beside it. |
| 5 | minor | Words that said more than the code holds: "a list in a list" failed in one of its two forms only; the sentence of section 6.2 against finding 1; the page still spoke of target dates; and the RFC did not say that the gate `rfcs` fails on a form of Markdown that the reader refuses. | A list in a list fails in both forms. The sentence of section 6.2 is true of the rule for attributes now. The page follows the roadmap, which holds no calendar since the same day. The RFC says what the gate `rfcs` does there, and a planted fault holds it. |
| 6 | minor | One check of the reader of workflows was held by no test and no planted fault: the reviewer took 60 single checks out, and 59 were noticed. | It has a test. |
| 7 | minor | Refusals that a contributor will not understand: the word `permissions` in the name of a step; a dash with a comment behind it; and two sentences that did not say the way out. | The key `permissions` is refused where the gate does not read it, and the word in a text is a word. A dash with a comment is a dash that holds no text. The two sentences name the way out: quotes, or a block. |
| | notes | Ordinary forms of a link in Markdown that were not read: a picture as the words of a link, words over two lines, brackets in the words, parentheses in the aim. `version.workspace = 1` passed as `true`. | A link is read from the end of its words, which reads all four. An inherited key is `true`, and not 1. |
| | notes, stated | A guard that is stopped, and not ended, watches nothing until it goes on. A command inside a guarded run that takes the guard's mark away and calls the guard waits for its own lock. A job that uses a workflow, and a step that is a plain text, pass the gate; the host refuses them. | The first two are in the RFC, section 7.10, among what the guard cannot do. The third harms nothing: the host fails first. |

**What the reading found sound:** the reader of workflows beside a second reader of YAML, over about 450,000 changed texts of the reviewer's own; the inputs of the first reading, tried again, with no step back; the lists for manifests against what Cargo accepts; the guard in ordinary use, and its niceness; and no wrong refusal in the project's own files.

**What the builder added while answering.** The owner's decisions of the same day on the site (RFC 001, section 7.9) were checked before they were built, and two things followed. A site that stands still between two releases must say so: the first page of the book names the release that its pages belong to, and a rule of the gate `repo` holds it. And a tag that publishes must be the release that it names: a tag is the version of its commit, and the job that builds the site runs the gate `repo` before it builds.

**How the answers were checked.** Each input of the reading was tried on Clippy, `rustfmt` and the test runner, and then on the corrected gate. Then 39 single checks of the new code were taken out, one at a time: a test noticed 37 of them, the planted tag one more, and the last was a check that nothing needed, which is gone. The scripts have 169 tests, and the gates 112 planted faults: 69 of them for the gate `repo`.

**What this reading is not.** Like the two before, it was one reading by a reviewer of the architect's choosing, and all three were readers of one kind. It ran no compiler. It does not replace the team's first reading, and it does not authorize the tag.

**The answers to the third reading were new code once more**, small beside the two rounds before. The same reviewer read them.

### The third reviewer's second look

**What it gave**, on 2026-12-29: *conditionally approved*. Every answer holds; no way past the list of attributes that works today; nothing that held before fails now. The new code that nobody had read, which is the rule for tags, the rule for the first page, the reading of how Git holds a file, and the step in the site's workflow, was found sound but for the three conditions. The reviewer tried about 170 inputs on the rules, seven small repositories for the tags and for Git's entries, about 380,000 changed workflows beside the second reader of YAML, and took 28 single checks out. **The reviewer said that none of the conditions needs a further reading.**

| | Weight | What it found | Answer |
|---|---|---|---|
| 1 | minor | A file in a merge conflict got the sentence of a file that Git is told not to look at, which sends a contributor the wrong way. | A file in a merge conflict is said to be that: finish the merge, then run the gate. |
| 2 | minor | A workspace that names no version passed, and the rule for the first page was then silent. | The gate holds that the workspace names a version of three numbers. |
| 3 | minor | The RFC said that the first page says where the newer state is. The page did not, and the gate found the version in a comment or in code as well, where no reader sees it. | The page says it. The gate reads the version outside code and comments. That the page says where the newer state is, is held by review, and the RFC says so. |
| | notes | `should_panic` alone passed in shipped code. Two words of an attribute were compared as one. | `should_panic` is on the list for test files only. Two words are two words. |
| | notes, stated | A dependency could bring an attribute macro under a name of the list. `ignore` is refused in a test file, and tests that need another program on the machine will want it. The planted tag proves one of the rule's two sentences; the other is held by a test alone. Text outside code that looks like the end of a link's words is read as a link. | The first is an open point of the RFC, bound to the first dependency with a procedural macro: the program has none today. `ignore` enters the list with the RFC that needs it. The last two are said here and in the RFC, section 6.2. |

**How the answers were checked.** A test for each. The scripts have 170 tests. The planted faults are as they were: 112.
