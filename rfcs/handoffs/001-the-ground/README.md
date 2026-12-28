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
| [001/01](01-the-workspace-and-the-command.md) | The workspace and the command | | |
| [001/02](02-the-gates-that-build.md) | The gates that build, and the proof | 01 | |
| [001/03](03-the-gates-that-read.md) | The gates that read, and the two that run others | 02 | |
| [001/04](04-the-guard.md) | The guard for heavy runs | 03 | |
| [001/05](05-ci.md) | CI | 04 | |
| [001/06](06-the-pages.md) | The pages | 05 | |
| [001/07](07-the-release.md) | The release 0.1.0 | 06, the reading of the whole, and the owner | |

**Who reviews.** Nobody reviews their own code, and here the architect builds. So units 01 to 06 are read as a whole, against the RFC, by a reviewer who did not build them and who does not get the builder's account of them ([ADR 0017](../../../docs/src/adr/0017-the-architect-builds-the-ground.md)). The table holds the outcome for each unit, with the date. Unit 07 does not start before that reading is answered.

## 6. Done

Beyond each unit:

- every acceptance criterion of the RFC, section 15, is met, and the last review request says where each is shown;
- `python3 -B tools/gate.py all` passes on a clean checkout on Linux, and CI is green for `all`, for the tests on macOS and Windows and for `msrv`, on the commit that is to be tagged;
- the security review of the release is written: the catch, the paths of output, what the workflows may do, and the patterns of the gate `repo`;
- the threat model says that control C-21 is built;
- the changelog has its section, and the pages describe what exists;
- the reading of the whole is done and answered;
- the owner has authorized the tag.
