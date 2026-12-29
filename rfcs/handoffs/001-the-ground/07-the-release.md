# Unit 001/07 — The release 0.1.0

| | |
|---|---|
| **RFC** | [RFC 001](../../done/001-the-ground.md), sections 7.9 and 17. |
| **Requirements** | PU-8, SEC-8. |
| **Depends on** | 001/06; the reading of units 01 to 06 by a reviewer who did not build them, answered; **the owner's authorization of the tag.** |

## Purpose

0.1.0, "the ground": the commit that is tagged, and the site published from the tag.

## Change scope

Changed: `.github/workflows/docs.yml`, `CHANGELOG.md`, `ROADMAP.md`, `rfcs/README.md`, `docs/src/project/development.md`, and RFC 001, which moves to `rfcs/done/`.

## What to build

In one commit, the one that is tagged:

1. **`docs.yml`.** It runs on a tag that is a bare version, and by hand. It no longer runs on a push to `main`. The job `deploy` publishes when the run is on such a tag, and not otherwise. (mdBook's version already comes from `tools/versions`, since the correction of 2026-12-29.)
2. **The changelog.** The section for 0.1.0, with its date. It says that regn can be built and does nothing yet.
3. **The RFC** moves to `rfcs/done/`, its status names the release, and the index and every link follow in the same commit.
4. **The roadmap** says that 0.1.0 is released.

Then, and not before:

5. **The security review of the release** is written, as the handoff's section 6 lists it.
6. **The owner authorizes the tag**, and says whether the site's environment stops allowing `main`. The tag is the bare version.
7. Whoever pushed the tag watches the two workflows to their end, and reads the site.

## Not in scope

Publishing a crate or a binary. Reserving a name (OQ-10).

## Not allowed

- A tag without the owner's word.
- A tag on a commit whose CI is not green.
- Changing a setting of the repository without the owner's word.

## Acceptance criteria

1. CI is green on the commit that is tagged.
2. The site shows the book of the tag, and a push to `main` that changes `docs/` publishes nothing.
3. Criterion 8 of the RFC, which is the same, and every other criterion of its section 15, each with the place where it is shown.

## Evidence to bring back

The runs of the two workflows on the tag; the published page that names the version; the security review.

## Corrected after the second reading

On 2026-12-29 RFC 001 was changed again, after a second reading of the corrections (the handoff's section 7). Where this unit says otherwise, the RFC holds, in its section 7.9:

- **The edit of `docs.yml` is written out there.** Under `push:`, `tags:` with a pattern for a bare version takes the place of `branches:` and `paths:`, and the condition of the job `deploy` becomes `github.ref_type == 'tag'`. An expression may read that name since this correction, and a test of the scripts holds that the gate takes the workflow in that form. The form that the first text of this unit would have led to, a call such as `startsWith`, is refused by the gate.

## Corrected after the third reading, and after the owner's decisions

On 2026-12-29 the owner decided what this unit had left open, and RFC 001 was changed (its sections 7.9 and 17). Where this unit says otherwise, the RFC holds:

- **The site is published from the release tag from 0.1.0 on, and with that tag its environment stops allowing `main`.** Both are decided. Step 6 no longer asks the owner about the environment: the architect changes the setting when the site of the tag is published and read.
- **A third reviewer read the corrections before the tag**, as the owner decided, and the tag is asked for when that reading is answered and its answers are read (the handoff's section 7).
- **The job that builds the site runs the gate `repo` first**, with the tags. This is built already, and is no part of the release commit. On the tag it holds that the tag is a bare version and the version of its commit.
- **The first page of the book** says in the release commit that its pages belong to 0.1.0, that the site is built from a release, and where the newer state is. The gate `repo` holds the version there.
- **The day in the changelog's heading is the day of the tag.** If the tag is made on a later day than the release commit, the heading is corrected in one more commit, and the tag stands on that one.
- **The owner authorized the tag on 2026-12-29**, and told the architect to make it. One commit follows the commit of the release, and the tag stands on it: it says so, and it takes the open question on the names on the registry (OQ-10) off the tag, because 0.1.0 publishes no crate.
- **Done on 2026-12-29.** The tag `0.1.0` is signed and stands on the commit after the commit of the release. CI was green on that commit before the tag was made. On the tag, the site's workflow built and published the book, and the published first page names 0.1.0. On the tag, every gate passed on Linux and the tests passed on Windows; the job for macOS was cancelled twice by the service, which had no machine for it, and passed at its third start; the tests on macOS had passed on the same commit in the run on `main` before the tag was made. Then the architect took `main` out of the site's environment, which now allows a tag of the form of a version and nothing else.
- The schedule holds no calendar ([ADR 0018](../../../docs/src/adr/0018-the-schedule-holds-no-calendar.md)): the roadmap says that 0.1.0 is released, and names no day for what follows.
