# Handoff of RFC 001 — The ground

| | |
|---|---|
| **RFC** | [RFC 001, The ground](../../accepted/001-the-ground.md) |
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

1. [RFC 001](../../accepted/001-the-ground.md), whole. It decides. Section 16 says what the builder may decide and what not.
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
| [001/01](01-the-workspace-and-the-command.md) | The workspace and the command | | Read 2026-12-29. Found sound; one test was missing (finding 9). Answered 2026-12-29. |
| [001/02](02-the-gates-that-build.md) | The gates that build, and the proof | 01 | Read 2026-12-29. The proof found sound; notes on its cases. Answered 2026-12-29. |
| [001/03](03-the-gates-that-read.md) | The gates that read, and the two that run others | 02 | Read 2026-12-29. **Changes needed:** findings 2 to 7, 10, 14, 15 and 17 to 20. Answered 2026-12-29. |
| [001/04](04-the-guard.md) | The guard for heavy runs | 03 | Read 2026-12-29. **Changes needed:** findings 1, 8 and 11 to 13. Answered 2026-12-29. |
| [001/05](05-ci.md) | CI | 04 | Read 2026-12-29. The workflow found sound; its words about the token were not (finding 16). Answered 2026-12-29. |
| [001/06](06-the-pages.md) | The pages | 05 | Read 2026-12-29. **Changes needed:** finding 16. Answered 2026-12-29. |
| [001/07](07-the-release.md) | The release 0.1.0 | 06, the reading of the whole, and the owner | |

**Who reviews.** Nobody reviews their own code, and here the architect builds. So units 01 to 06 are read as a whole, against the RFC, by a reviewer who did not build them and who does not get the builder's account of them ([ADR 0017](../../../docs/src/adr/0017-the-architect-builds-the-ground.md)). The table holds the outcome for each unit, with the date. Unit 07 does not start before that reading is answered. Section 7 holds the reading and its answers.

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

**What the answers added.** A second look by the builder at the corrected code found more of the kind that the reading had found, and closed it: a program named `tests` under `src/bin/`, which Cargo builds and the definition took for a test file; a build script that a manifest moves; an escape in double quotes that spells the beginning of an expression; a text of a script that goes on in the next line; a space that is not U+0020; and a configuration of Cargo, which could switch off anything. Each has a test, and a planted fault where a file can hold one.

**What this reading is not.** It was one reading, by a reviewer of the architect's choosing. It does not replace the team's first reading, and it does not authorize the tag.

**The answers are new code, and nobody but their builder has read them yet.** A reviewer who did not write them reads them before the tag is asked for, and what that reading gives is written here.
