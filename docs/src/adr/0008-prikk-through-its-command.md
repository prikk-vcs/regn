# ADR 0008: Prikk through its command, from 0.74.0

| | |
|---|---|
| **Status** | Proposed. The second point of the decision is established, with its exception for 0.2.0. |
| **Date** | 2026-12-28. The lowest version was changed from 0.73.0 to 0.74.0 on 2026-12-29. The exception for the guide of 0.2.0 was made on 2026-12-31. |
| **Decided by** | The owner, 2026-12-28 and 2026-12-29, for the lowest version, and 2026-12-31, for the exception. The rest awaits the owner. The first point follows a ruling that Prikk made for itself. |
| **Concerns** | Requirements INT-1, INT-2, INT-6; threat T-8; residual risk RR-7. |

## Context

Prikk ruled for itself how other programs build on it: its command's output, as text and as `--format json`, is the interface, and its library crates are not a supported surface. Its JSON reports are described on a contract page that a test holds. Before its 1.0, Prikk promises no stability for formats, reports or libraries.

Prikk 0.71.0 was published on 2026-12-28. `prikk remote`, pulling and pushing by name over the user's own ssh, is designed in Prikk's RFC 176. It was planned for 0.73.0, and Prikk moved it to 0.74.0 on 2026-12-29. That design is proposed and explicitly not frozen.

## Decision

1. **regn uses Prikk only by starting the `prikk` command and reading its reports.** The program links no Prikk crate and reads no file inside a repository's `.prikk` folder. *(Proposed. Prikk rules what its interface is; that regn keeps to it without exception is regn's choice. One thing stands outside the program: a tool that prepares test files which Prikk's commands cannot make may use Prikk's crates at one pinned version. It is no part of the program or of anything that the program depends on; RFC 003, section 4.)*
2. **The lowest Prikk version is 0.74.0.** *(Established. The owner, on 2026-12-28: "our development assumption is prikk 0.73, where extension about `prikk remote` will be released, or higher". On 2026-12-29 Prikk moved `prikk remote` to 0.74.0, and the owner moved regn's lowest version with it.)*

   **One exception, for 0.2.0.** regn 0.2.0 starts no Prikk, but its guide "A first record" holds commands of Prikk that a person types, and each of them is run before the release. The guide of 0.2.0 is run on the newest Prikk that is published when the release is prepared, and on none below 0.73.0. *(Established. The architect recommended it in these words, and the owner answered on 2026-12-31: "Accepted as recommended.")* If no such Prikk is published when the release is ready, the tag of 0.2.0 waits for one. The guide names the version of its run, and says in one sentence that the lowest version of the project is for the releases in which regn starts Prikk itself. Every later release that carries the guide runs it again before its tag. *(These three sentences are how the architect carries the exception out.)*

The points 3 to 6 are proposed.

3. **Nothing that needs `remote` is built before 0.74.0 is published**, and everything built on it is confirmed against the release.
4. **regn names a tested range of Prikk versions** and widens it release by release, after repeating its measurements ([Upstream](../project/upstream.md), section 2.3).
5. **regn accepts only the report versions that it was tested with**, treats a value that it does not know as unknown, and never as passed.
6. **Everything that knows Prikk is in one crate**, `regn-prikk`.

## Alternatives

- **Linking Prikk's crates.** Faster, with typed data. Prikk says they are not a supported surface and may change at any release.
- **A lower lowest version.** 0.70.0 would do for everything that the first phase needs: it is the lowest version that no published advisory affects in which a copy with no key can follow a branch. The owner set the release that brings `prikk remote`: 0.73.0 at first, and 0.74.0 since Prikk moved it. The owner gave no further reason. The architect reads it as this: following is then built once, on `remote`, and not first on whole bundles.
- **Reading the repository's files directly.** It would bind regn to a storage format that Prikk may change with a migration.

## Consequences

- Until 0.74.0 is published, measurements run on the newest published release, and a regn release that names 0.74.0 waits for it, unless the owner allows a lower version for that release. The owner did so once, for the guide of 0.2.0 (point 2).
- regn asks Prikk nothing that its reports do not answer. Where a report does not decide a question, regn says *not judged* and the question becomes a request ([Upstream](../project/upstream.md), section 2.4).
- Starting a process for each question costs time. Prikk publishes measurements for its reading commands; regn measures its own use.
- A change of a report's meaning upstream is caught by the version check and by the repeated measurements, not by the compiler.

## What would change it

Prikk giving a stability promise for a library, or a ruling of the owner.
