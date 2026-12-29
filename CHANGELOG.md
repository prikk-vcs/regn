# Changelog

All notable changes to regn are recorded here. This file follows
[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), with one house rule: when a release asks
something of the people who use it, an **Upgrading** section says so first, and when it changes what a
command prints or what a report holds, an **Output changes** section lists each change.

Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Before 1.0 a minor version may
change anything, and says so here. A release tag is the bare version, with no letter before it.

## Unreleased

### Added

- **The foundation of the project**, as proposals that await the owner's authorization: the charter, the
  requirements, the concepts, the architecture, the privacy rules, the threat model, the development plan,
  the decision records, the roadmap, and the first three RFCs.
- **The roadmap is an order with conditions, and holds no calendar.** The owner decided so on
  2026-12-29: it names what comes after what, and what each release waits for, and no day.
- **RFC 001, "The ground", is accepted.** The owner decided on 2026-12-28 that the architect builds it.
- **The command `regn`.** It prints its version for `--version` and a short text for `--help` or for no
  argument, and ends with exit code 2 on anything else. A defect of regn itself ends with one fixed message
  and exit code 1, and so does an answer that cannot be written. The program has no dependency.
- **The gates.** One script, `tools/gate.py`, holds the rules of the project that a check can hold:
  formatting, the lints, the tests, the lowest Rust version, the API documentation, the policy for
  dependencies, the layers of the crates, the rules of the repository, the book with its links, and the
  RFC folder. Every gate is proven: it must fail on each fault that is planted for it. `prepush` runs what
  a change touches, and `all` runs everything.
- **The guard for heavy runs**, `tools/heavy.py`. It runs a command at the lowest priority, on at most
  half of the cores, one guarded run at a time, and pauses it while the processor is hot.
- **CI.** Every gate on Linux, and the tests on macOS and Windows, on every push and pull request.
- **The policy for dependencies**, with a ledger of what was accepted and one of what was turned down.
  regn has no dependency.
- **The site.** A workflow publishes the book at <https://prikk-vcs.github.io/regn/docs/> on every push to
  `main` that changes it.
