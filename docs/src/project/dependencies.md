# Dependencies

| | |
|---|---|
| **Document** | The policy for the dependencies of regn, the ledger of what was accepted, and the ledger of what was turned down. |
| **Status** | **Decided** by RFC 001, "The ground", section 7.11. The RFC is accepted since 2026-12-28. Section 1 holds its rules in its own words. |

**regn has no dependency today.** `Cargo.lock` holds the workspace's own crate and nothing else. The scripts under `tools/` use Python's standard library and nothing beyond it.

A rule that a check holds names its gate, in brackets. The gates are described in [Working on regn](development.md), section 8.

## 1. The rules

1. **A dependency is a decision.** It is proposed in an RFC, or in a unit that an RFC names, with what was measured: the crates it adds to the lock file, their licences, their `unsafe` code, their build scripts and procedural macros, whether they start a process or open a connection, who maintains them, and what regn would have to write without it.
2. **Every dependency is declared once**, in the workspace, and a crate inherits it: its entry is `CRATE.workspace = true`, and nothing beside it. *(gate `repo`)*
3. **The lock file is committed**, and every command of a gate that resolves dependencies says `--locked`: none of them can change the file, or build with other versions than it names.
4. **No standing exception to an advisory.** The list of ignored advisories in `deny.toml` is empty and stays empty. A new advisory is the first work of whoever sees it. The file holds the policy and nothing else: the gate compares it with the policy key by key, and fails on anything more or less, such as an exception for one crate. **And no second file holds an exception.** `cargo deny` reads exceptions from a file beside the manifest or in any folder above it, and `cargo audit` from a file `audit.toml`; [Working on regn](development.md), section 8, names the places. The repository tracks none, and the gate `deps` names the policy file to `cargo deny` and fails where such a file exists, on a developer's machine as in CI. *(gates `deps` and `repo`)*
5. **Licences** come from an allow list in `deny.toml`. It starts with Apache-2.0 and MIT, and grows by decision. *(gate `deps`)*
6. **Sources:** the public registry only. No dependency on a Git repository or a path outside the workspace. *(gate `deps`)*
7. **What was turned down is written down**, so that it is not proposed again without new facts.

The rules hold for the scripts as they hold for the program: a library for a script is a dependency.

## 2. What a proposal must show

Rule 1 names seven things. Each is measured on the version that is proposed, and the proposal says how.

| The proposal shows | Because |
|---|---|
| The crates that it adds to the lock file, each with its version | One name in a manifest can bring many crates, and each of them is code that regn then ships. |
| Their licences | Rule 5. |
| Their `unsafe` code | regn forbids `unsafe` in its own code. A dependency brings back what the lint took away. |
| Their build scripts and procedural macros | Both run on the machine that builds, before any test does. |
| Whether they start a process or open a connection | Shipped code starts a process in one function only, and a lint holds that for regn's own code. It does not reach into a dependency. |
| Who maintains them | A dependency is also a dependence on people. |
| What regn would have to write without it | The other side of the scale. |

A dependency that is accepted enters the ledger of section 3 in the commit that adds it. One that is turned down enters the ledger of section 4.

## 3. What was accepted

**Nothing.** The ledger is empty.

| Dependency | Since | Decided in | What was measured, and why it was taken |
|---|---|---|---|
| *none* | | | |

## 4. What was turned down

| What | When, and where | Why | What would reopen it |
|---|---|---|---|
| **A library for parsing arguments.** | 2026-12-28, RFC 001, section 7.11. | The command's surface is small, and its messages are part of the design. regn parses its arguments itself, as Prikk does. | The surface grows beyond what a table of commands can describe. |

## 5. What is not a dependency

The tools that build and check regn are not shipped with it: the compiler, mdBook, `cargo-deny` and `cargo-audit`. Each is named with its exact version, in `rust-toolchain.toml` or in `tools/versions`, and a gate fails with any other version. The actions of CI are pinned by their commits. [Working on regn](development.md) says how each is used.
