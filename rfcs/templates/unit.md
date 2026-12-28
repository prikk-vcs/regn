# Unit NNN/UU — Title

<!--
One unit is one piece of work that can be reviewed by itself. It must be specific enough that nobody
who builds it has to invent a decision about the product or the architecture.
-->

| | |
|---|---|
| **RFC** | The RFC, and the sections that apply. |
| **Requirements** | The identifiers that this unit serves. |
| **Depends on** | Units that must be done first. |

## Purpose

What this unit brings, in one or two sentences.

## Background

What the builder needs to know that the RFC does not already say.

## Change scope

The crates, modules and files that this unit creates or changes.

## Not in scope

What this unit must leave alone, named explicitly.

## What to build

The behaviour, step by step where the order matters. Interfaces, messages and formats are given, not left open.

## Boundaries

The modules and layers that the work must respect.

## Tests

The tests that must exist, each with the requirement that it holds and the planted fault that proves it can fail.

## Documentation

The pages, the API documentation and the changelog line that this unit writes.

## Compatibility

What must keep working, or be migrated.

## Security and privacy

What must hold, by the identifiers of the threat model.

## Not allowed

Shortcuts that would make the unit pass without doing its work.

## Known risks

## Acceptance criteria

What a reviewer checks. Each can be answered with yes or no.

## Evidence to bring back

The commands to run and what to keep of their output. The review request follows `rfcs/templates/review-request.md`.
