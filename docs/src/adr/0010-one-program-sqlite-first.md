# ADR 0010: One program, and SQLite first

| | |
|---|---|
| **Status** | Proposed. It concerns phase 2 and is confirmed by the RFC of the host. |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, principle 8; requirements OPS-1 to OPS-3, OPS-5, CAP-16. |

## Context

A host must be easy to run by one person on one machine, and must be able to serve more people later. The preliminary architecture study compared a single service, a control plane with workers, federated instances, a local-first hybrid and an overlay, and recommended starting central and modular. The hosting study recommended a modular single service in Rust, with SQLite only for a single instance and PostgreSQL for a hosted service with many tenants.

With records in Prikk repositories ([ADR 0006](0006-records-live-in-prikk-history.md)), a host's database holds far less than those studies assumed: host state, observations and projections. The statements themselves are in the repositories on disk.

## Decision

1. **A host is one program**, built as clearly separated modules with a rule of layers that a check holds. The tool and the host are the same program.
2. **No microservices, no message broker, no cluster manager.** Work that takes long, such as following a source, runs inside the program, one bounded task at a time for each source.
3. **SQLite is the default storage**, in one file, with the database code in one crate.
4. **The storage interface is made of whole operations**, not of tables or queries, as Planeter's is. A set of tests defines what a storage engine must do.
5. **Stored data moves forward only.** Migrations are numbered and never edited after release, and an older program refuses data that a newer one wrote.
6. **Another database is added only when a real host needs one**, behind the same interface, by its own RFC.

## Alternatives

- **A control plane with workers.** It answers a load that does not exist, and it multiplies what an operator must run and secure.
- **PostgreSQL from the start.** A second service to install, upgrade and back up, for data that is small and written by one program. It stays possible behind the interface.
- **An embedded key-value store.** Fewer features where they are needed: the projections want queries.
- **No database: files only.** Enough for the tool. Not enough for accounts, choices and search on a host.

## Consequences

- One host, one machine, one file to back up, besides the copies of repositories, which can be fetched again.
- A host cannot be spread over several machines. That is accepted until a real host needs it.
- The projections can be dropped and rebuilt, so the schema for them can change freely; only host state and observations need migrations that preserve data.

## What would change it

A host whose measured load one machine cannot carry.
