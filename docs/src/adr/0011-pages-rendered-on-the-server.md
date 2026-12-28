# ADR 0011: Pages rendered on the server

| | |
|---|---|
| **Status** | Proposed. It concerns the pages of phase 1 and the host of phase 2. It differs from the preliminary hosting study. |
| **Date** | 2026-12-28 |
| **Decided by** | Awaits the owner. |
| **Concerns** | The charter, principle 8; requirements STD-2, UX-3, UX-4, PRV-10, SEC-9; threat T-19. |

## Context

The preliminary hosting study recommended a Rust web server with Leptos: pages rendered on the server and then made interactive in the browser by a WebAssembly program.

What regn's pages are for is reading: a project's record, a person's page, one statement with its speaker and its bases, a list, a search result. Their hardest requirement is that nobody misreads them.

Planeter, in the same ecosystem, renders its pages on the server from templates, ships no script, and has a strict content security policy. Its dependency policy asks that each dependency be measured before it is taken, and it has turned down large stacks for their weight.

## Decision

1. **Pages are HTML rendered by the program** from templates that are compiled into it.
2. **Every page works without scripts.**
3. **A strict content security policy:** nothing inline, nothing from a third party.
4. **A small script may improve a page that already works.** It is never needed, and it is taken by its own decision.
5. **The same templates make the static pages of the tool and the pages of a host.**
6. **The read API is complete**, so that anyone can build another client.

## Alternatives

- **Leptos, rendered on the server and hydrated.** One language for server and browser, and rich interaction. Its costs here: a WebAssembly program on every page; a second build chain for the browser target; a framework before its 1.0, whose next version was in release candidates when this was written; a content security policy that must permit WebAssembly to run; a far larger tree of dependencies to watch; and behaviour without scripts and for assistive technology that must be built with care instead of being given by plain HTML. Static pages from the tool would also need a different path.
- **Leptos with islands.** Less WebAssembly, the same build chain and dependencies.
- **A JavaScript framework.** A second language and its own supply chain.

A graph that a reader can drag about is the picture that the words "contribution graph" suggest. For the question that regn exists to answer, who and what could I join, a list that can be filtered serves better, and a drawing can be made on the server as an image when one helps.

## Consequences

- Pages are plain, fast, and readable by any browser and by assistive technology from the start.
- Interaction that needs the browser must be argued for, feature by feature.
- The dependency tree stays small, which is most of the work of keeping it safe.

## What would change it

A requirement that pages rendered on the server cannot meet, shown by a prototype. Then a richer client is added for that page alone, by an RFC that measures what it brings in.
