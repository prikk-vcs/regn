# RFC 003 — Reading Prikk

**Status.** Proposed
**Tracks.** Roadmap release 0.3.0. Requirements CAP-4, CAP-5 (its first part), EV-1 to EV-6, EV-8, EV-10 to EV-12, PRV-7, SEC-1, SEC-2, SEC-4, SEC-11 to SEC-14, INT-1, INT-2, INT-6, UX-5. Decision records 0003, 0006, 0007, 0008, 0016. Upstream dependencies UD-2, UD-3, UD-8.
**Touches.** New crate `regn-prikk`. `regn-model` (bases, standing, their rules). `crates/regn` (`regn check`, `regn show`). `.github/workflows/ci.yml` (Prikk in CI). [Upstream](../../docs/src/project/upstream.md). The [threat model](../../docs/src/design/threat-model.md).

| | |
|---|---|
| **Author** | The architect |
| **Date** | 2026-12-28 |
| **Depends on** | [RFC 002](../accepted/002-statements-and-the-record-format.md). **Prikk 0.74.0, published**, for the release; the measurements run on the newest published Prikk until then. |
| **Decision records** | It supplies the evidence that [ADR 0006](../../docs/src/adr/0006-records-live-in-prikk-history.md) and [ADR 0016](../../docs/src/adr/0016-a-record-names-its-own-keys.md) still need. |

*The form.* This RFC keeps the headings of the template, with one difference: section 3 is "What was measured", section 4 "What is not measured yet", and section 5 holds goals and non-goals together. What is true today is, for this RFC, what was measured.

**This is a second version, written on the day of the first, and it is validation first.** The first took the speaker of a statement from Prikk's report of who signed, and "sealed by the project" from the keys that a copy adopts. A review showed both to be wrong, and a second measurement confirmed it (section 3). Sections 3 and 4 hold what was measured and what was not. The design of sections 6 and 7 stands on the measured part. A branch with a merge was measured last, on 2026-12-30, and section 7.5 has its rule since then. **One part of that rule is not written here yet, and the RFC is not ready to be accepted until it is** (section 14).

## 1. In brief

- regn learns everything about signatures, seals and order by **starting the `prikk` command and reading its reports**. It verifies no signature itself.
- **A fixed list says which Prikk commands regn may start.** All of them read. None can read a seed, and each is started with an empty home, where no key can be found. A test fails on any other.
- **Prikk's reports are compared with what the signed text names.** A speaker counts when Prikk reports a signature by exactly the key that the statement names. A seal is the project's when the record names the key that made it. regn never takes a name from a signature, and never takes the keys of a copy for the keys of a project.
- **Everything is derived from history, never from the files of a working folder.**
- **What Prikk does not say, regn does not conclude.** A listing that was cut short, a report of an unknown version, a value that regn does not know, or a call that fails stops the check or gives *not judged*. It never gives a pass, and it is never read as "no".
- This RFC adds the full **`regn check`** and **`regn show`**.
- **A branch with a merge is read along one line only:** the line that each merge was made into. After a merge two copies with the same newest block need not list one line (measured), and on the other line regn stops and says so. So it gives one answer for one newest block, or none (derived; section 7.5 names what it rests on). How regn tells the lines apart is held back for now (section 14).

## 2. Problem and motivation

[RFC 002](../accepted/002-statements-and-the-record-format.md) defines what a statement says about itself: its record, and the key of its speaker. Whether that is true is decided here, from Prikk's history. This RFC measures what Prikk's command reports, lists what it does not report, and designs the one crate that turns the reports into regn's vocabulary, so that every gap ends in "not judged" and none in a pass.

## 3. What was measured

### 3.1 How

**On 2026-12-28, on the published Prikk 0.71.0, on Linux, with throwaway keys made for the purpose.** An earlier measurement of the same day asked narrower questions; this one repeats them and replaces it.

Two ways of starting `prikk` were kept apart:

| | Environment | Used for |
|---|---|---|
| **As a person** | Cleared, with a home folder of that person's own, which holds their keys. Four people: a maintainer, two contributors, one more maintainer. And a "host" with a home that holds no key. | Every command that writes: `setup`, `commit`, `seal`, `sync`, `merge`, `trust`, `bundle`. |
| **As regn would** | Cleared, with four variables: `HOME`, a new folder that holds nothing but one empty folder; `XDG_CONFIG_HOME`, that empty folder; `LANG`, set to `C.UTF-8`; and `PATH`, the folder of `prikk` and two system folders. **No file is in that home.** | Every read. |

For each call the standard output, the standard error and the exit code were stored. An exit code is given below wherever it was not 0.

### 3.2 The commands

```text
# A. A maintainer starts a project and its record
prikk setup project ; prikk key public --role author ; prikk key public --role maintainer
prikk commit -m … ; prikk seal --allow-no-audit            # the root; then a statement about a translator

# B. A contributor writes a statement about their own work and proposes it
prikk bundle export --ref heads/main --output … --with-ref-log                    (maintainer)
prikk setup … ; prikk trust maintainer add --key-id … --public-key …             (contributor)
prikk bundle import --input … --adopt
prikk commit -m … ; prikk seal --allow-no-audit                                   (contributor)
prikk sync have heads/main --output …                                             (maintainer)
prikk sync build heads/main --have … --output …                                   (contributor)
prikk sync accept … --claims-out … --format json ; prikk sync pending --format json   (maintainer)
prikk sync seal heads/main --claims …
prikk bundle export … --with-ref-log ; prikk bundle import … --adopt   # the contributor takes the branch back

# C. The reads, started as regn would
prikk --version
prikk verify --format json
prikk log --paths --format json --limit N          # also: without --paths, without --limit, --limit 0, --after BLOCK, --ref REF
prikk show <patch id> --format json                # also: <block id>
prikk tree --prefix .regn/statements --format json # also: --ref <block id>
prikk cat --path … --format json                   # also: --output FILE, --ref, --max-bytes
prikk trust maintainer list --format json ; prikk trust author list --format json
prikk trust maintainer check --key-id … --format json
prikk status --format json ; prikk sync pending --format json ; prikk format show

# D. A copy with no signing key, fed from a bundle
prikk init ; prikk trust maintainer add … ; prikk bundle import --input … --adopt ; the reads of C ; prikk seal
#    and a second one, fed without --adopt: the branch is "received"

# E. Later changes of statement files, each committed and sealed
an edit ; prikk mv ; two new files in one commit ; a deletion ; the same path created again ; a symbolic link

# F. Two commits, then one seal.   G. 35 blocks.   H. A maintainer key retired in a copy.
# I. Two branches merged.          J. The same statement text committed by another person.
# Q. Reads where there is nothing: not a repository; an id that nothing has.
```

### 3.3 The results

| # | Question | Result |
|---|---|---|
| M-1 | Do the reads work with an empty home? | **Yes, all of them.** No read needs a key or a configuration. |
| M-2 | What does `show <patch id>` report? | One `author` object: `outcome`, `key_id`, and the full `public_key`. Every operation of the patch, and for a created file its text. A `state`: `sealed`, `queued` or `pending`. It works for a patch in any of the three states. |
| M-3 | After "an author proposes, the receiving maintainer seals": what is on the patch and on the block? | The contributor's signature is on the patch (`sound`, with the contributor's public key). In the project's repository the block is sealed by the maintainer's key. |
| M-4 | **In the contributor's own copy, before the project sealed: which key sealed the block?** | **The contributor's own maintainer key.** That copy adopts two keys, its own and the project's, and `verify` names the contributor's key in its field `trusted_by` for the block. |
| M-5 | And after the contributor took the project's branch back? | The same block carries **both seals**, each `sound`. The field `trusted_by` names **one**: the contributor's. |
| M-6 | How are sealing keys named? | `verify` and `log`: by **key id only**. `trust maintainer list` gives the public key for each key id that the copy adopts. For keys made by 0.71.0 a key id is `ed25519-` and the first 16 digits of the public key. |
| M-7 | A maintainer key is retired in a copy. What then? | `verify` still passes and still reports that key's seals as `sound`. `trust maintainer list` no longer lists the key; its entry in the copy's trust history has no public key; `trust maintainer check` answers `trusted: false, public_key: null` with exit code 1. **No read gives the public key of a retired key.** |
| M-8 | Does a copy with no signing key read the same? | **Yes.** `verify` passed; `log --paths`, `show` and `tree` gave the same. `seal` was refused, exit code 1. |
| M-9 | And a copy that received the branch without adopting it? | `verify` passed. `log`, `show <patch id>` and `tree --ref` work. **`log --paths` refuses, exit code 1.** |
| M-10 | What do later changes look like in `log --paths`? | An edit: `edit-text`. A move: `rename-path` with both paths. A deletion: `delete-node`. A path created again after a deletion: a second `create-file`, in another patch. Each operation carries its patch id. |
| M-11 | One commit with two new statement files? | **One patch** with two `create-file` operations. A commit takes every change of the working folder into one patch. |
| M-12 | Two commits, one seal? | One block with two patches. Its operations are listed in the order of the patches. |
| M-13 | A symbolic link in the working folder? | `commit` refuses, exit code 1, and so does every later commit until the link is gone. |
| M-14 | A patch that is committed and not sealed? | Not in `log`, not in `tree`. `status` lists it, and `show` reports it as `queued`. A proposal that was accepted and not sealed is listed by `sync pending` and reported as `pending`. |
| M-15 | How much does `log` list? | **20 blocks unless told otherwise**, with `truncated: true` when there are more. With `--limit 100000` it listed all 35, with `truncated: false`. |
| M-16 | A merge that Prikk proves safe? | A block of kind `Merge` with two parents. In the branch's listing it carries the operations of the patches that came from the other branch. The other branch's own block is not listed. `show` works on the merged patch and on the merge block. A copy with no key reads the same. |
| M-17 | Which kinds of block and of operation appeared? | Blocks: `Root`, `Normal`, `Merge`. Operations: `create-file`, `edit-text`, `rename-path`, `delete-node`. With `--paths`, every block had its operations. |
| M-18 | What does a refusal look like? | A JSON report `refusal-v1` on standard output, exit code 1, with a short id (`not-a-repository`, `object-not-found`, `refused`) and a `message`. **The message, and the field `repository` of other reports, hold paths of the local machine.** |
| M-19 | The same statement text and commit message, committed by another person? | **Another patch id.** |
| M-20 | Time? | All reads of the same history, by then 37 blocks long: about a hundredth of a second each. |

The schema versions seen: `verify-report-v1`, `log-report-v1`, `show-report-v1`, `tree-listing-v1`, `path-content-v1`, `trust-list-v1`, `trust-author-list-v1`, `trust-check-v1`, `status-report-v1`, `sync-pending-v1`, `sync-accept-v1`, `bundle-import-report-v1`, `refusal-v1`.

The scripts and all their outputs are kept by the architect outside the repository, because the outputs hold paths of the machine that ran them. The commands above are enough to repeat the measurement.

### 3.4 What was read, and could not be measured

Prikk's reference states:

- that signatures are kept outside what identifies an object, so that adding one does not change the object's id;
- that a patch signed again by another key, delivered with that key, "verifies perfectly";
- that two signers of the same content become one stored object which carries both signatures, and that no signer outranks another;
- that where a patch has several AUTHOR signatures, `show` names one: the one that failed, else the first without a recorded key, else the first by key id.

**Prikk's own commands make none of this** (M-19). On 2026-12-29 it was made with a test tool and measured: section 3.5. The design below is safe under every reading of these sentences, and under what was measured: it accepts a speaker only on an exact match.

### 3.5 A replaced and an added signature, key ids, and a folder (V-1, V-5 and V-7)

**On 2026-12-29, on the published Prikk 0.72.0, on Linux, in the way of section 3.1.** Three more people: a contributor whose statement names their own key as its speaker and is sealed by the project; **a passer**, who holds a copy of the project's history and keys of their own; and readers with no key.

**The test tool.** About seventy lines of Rust on Prikk's library crates `prikk-store` and `prikk-object` at exactly 0.72.0. It changes the signatures beside one stored patch of a repository, in the passer's copy: it adds one, replaces what is there by one, or leaves none. Adding uses the store's ordinary way of writing, which unites signatures. Replacing and leaving none use a function that the crate offers for tests. The passer then makes a bundle with Prikk's own command. The tool is no part of regn and of nothing that regn depends on, and it is kept outside the repository.

| # | Question | Result |
|---|---|---|
| M-21 | **The contributor's signature is replaced by one of the passer's key.** What does a new reader of the passer's bundle see? | The import succeeds. `verify` passes, counts no unverifiable signature, and reports the project's seal as `sound`. **`show` names the passer: `sound`, with the passer's key id and public key.** The copy's list of author keys does not hold the contributor's key at all. |
| M-22 | **A signature of the passer's key is added.** | The stored patch carries both. `show` names one, `sound`: the one whose key id sorts first. Here that was the passer's. |
| M-23 | **A signature is added under a key id for which no key is recorded.** Any label serves. | A new reader's `show` names that one: `unverifiable`, with the label and no public key, whether the label sorts first or last. `verify` passes and counts one unverifiable author signature. A reader who already holds the patch drops the signature on import, and the import's report lists it under `dropped_signatures`. |
| M-24 | **No signature is left.** | A new reader's `show` reports no author. A reader who already holds the patch keeps the signature that it has. |
| M-25 | **The passer's key signs under the contributor's key id,** in place of the contributor's signature or beside it. | The passer's own `verify` fails, exit code 1, and `show` there says `invalid` with the contributor's public key. **Every import of the bundle is refused,** exit code 1, `admission-refused`. |
| M-26 to M-28 | Three further results, on two observations about Prikk 0.72.0. | **Held back.** The owner conveyed both observations to the Prikk team on 2026-12-29. The team confirmed them on the same day and proposes corrections. Their details are held back at the request of the Prikk team until a Prikk release corrects what they show. The architect keeps the evidence. Neither observation lets a statement get a speaker that its text does not name. |
| M-29 | **V-5: two maintainer keys under one key id; one key under two ids.** | With the commands of 0.72.0 neither can be made: `trust maintainer add` refuses a key id of the fingerprint's shape that is not the key's own, and refuses a key that is already adopted under another id, exit code 1 each. The fields `defect` and `also_adopted_as` stayed empty. They can still be filled in a copy that an older Prikk wrote; that was not measured. |
| M-30 | **V-7: the folder `.regn/statements` is moved with `prikk mv`; then the folder `.regn` disappears from the working folder.** | **One operation for each file, and none that names a folder.** The move: a `delete-node` for each old path and a `create-file` for each new one, in one patch. It is no `rename-path`, which a move of one file gives (M-10). The disappearance: a `delete-node` for each file. `tree` then lists nothing under `.regn`. |

**What the rule of section 7.6 gives.** Its table was applied by hand to each report. M-21 and M-22: *not judged*, by the row "`sound`, and another key". M-23 and M-24: *not judged*, by the row "any other outcome, or no signature". M-25: Prikk refuses the bundle. In the results that are held back: *not judged* as well. **In no case did a statement get a speaker that its text does not name. V-1 is answered.**

**What the measurement adds** is held back with those results. It changes no rule of this RFC. It makes request UD-3 weigh more than this RFC had assumed, and section 14 says where that request stands.

**The first measurement, again.** The first script of 2026-12-28 was run again on 0.72.0: 117 of its 123 calls ended with the same exit code, and the six others follow from a flaw of that script which its second part had corrected. The second and third parts were not repeated; V-9 repeats everything on 0.74.0.

### 3.6 Two seals on one block (for OQ-16)

**On 2026-12-30, on the published Prikk 0.72.0, on Linux, in the way of section 3.1, with Prikk's own commands only.** Two people who each hold a maintainer key of one project, three readers, and a stranger.

| | Question | Measured |
|---|---|---|
| M-31 | One holder seals a change (block X). The other, who stands at the block before, accepts a proposal of the same patches and seals it. Is that one block? | **Yes: the same block id.** Each copy holds X with one seal, its own holder's. |
| M-32 | The two copies meet through an adopting import, after the first holder built two more blocks on X. | **X then carries both seals,** each `sound`. No id changes, and the later blocks are as they were. A reader that took the earlier copy sees one seal on X, and both after it takes the later copy. |
| M-33 | A reader whose copy adopts only one of the two keys. | The other key's seal: `unverifiable`. |
| M-34 | A stranger seals the same proposal with a key that the receiving copy does not adopt. | The same block id again. A copy that already holds X drops that seal on import, and says so: "its maintainer key is not adopted here". |

**What it means.** The id of a block does not cover its seals, and no later block names them. So nothing in a history fixes which seals a block has. **Whoever holds a key can seal an old block at any later time, and that seal then travels with the history.** regn's rules for the keys of a record must hold under that. RFC 002, sections 7.5, 13 and 14, draws the conclusions: a change of keys that waits for a second seal on its block is not a sound rule, and a change of keys that does not count must not lie in a history unnoticed.

### 3.7 A rollback (V-2)

**On 2026-12-30, on the published Prikk 0.72.0, on Linux, in the way of section 3.1, with Prikk's own commands only.** A project with two statement files; then `rollback-draft --append-inverse` and `seal`, several times.

| | Question | Measured |
|---|---|---|
| M-35 | What is a rollback in the history? | **One more block,** of kind `Normal`, with `rollback_block: true` and `rollback_patch_count: 1`. It holds one patch, and `log --paths` gives its operations like those of any block, each with the id of that patch. `verify` passes. |
| M-36 | What does it undo? | **Everything.** The patch inverts every operation of the whole history before it: a `delete-node` for each file. Afterwards the branch has no file, and so no statement and no root. Prikk's guide says the same: a sealed rollback "takes the ref to the empty state". |
| M-37 | And a second rollback? | One patch that holds, for each file, a `create-file` and then a `delete-node`. The branch stays empty. So one patch can create and delete the same path. |

**What it means.** A rollback of Prikk is not the undoing of one change. It deletes every statement file of a record, and the root with them. A record cannot go on across it. **So regn keeps the rule of section 7.5: it does not judge a history that holds a rollback block, and it says why**, in these words: "This history holds a rollback. A rollback of Prikk takes the branch back to the empty state, with every statement of this record." By the ordinary rules the same history would have the fault `project-statement-deleted` and every contribution removed, and a second rollback would create and delete every statement in one patch (M-37). Nothing is gained by judging that, so the refusal stays. Prikk says that the mark of a rollback block is a classification only, so regn needs no further rule for it.

### 3.8 Two holders who seal in turn, and both at once (for RFC 004)

**On 2026-12-30, on the published Prikk 0.72.0, on Linux, in the way of section 3.1, with Prikk's own commands only.** Two people who each hold a maintainer key of one project, each in a copy of their own that adopts both keys, and a reader with no key. The statement files were stand-ins: Prikk reads no statement.

| | Question | Measured |
|---|---|---|
| M-38 | One holder commits a `project` statement, then a statement that is to name it, then seals once. | One block with two patches, listed in their order, as in M-12. |
| M-39 | The other holder takes that branch with an adopting import, commits a file, and seals. The first holder takes that branch back with an adopting import. | **The history is built in turn.** The second holder's block stands on the first holder's, with the second holder's seal alone. The first holder's import adopts it, and that branch then ends at the new block. A reader sees each block with the seal of the holder who made it, each `sound`, and each patch under its own block. |
| M-40 | Both holders build a block on the same block. One takes the other's branch with an adopting import. | **The import does not adopt.** The other's branch lands as a received branch, and the report says that both sides advanced. The holder's own branch is as it was. |
| M-41 | That holder merges the received branch. | `merge-plan` reports the merge as proven confluent, and `merge` makes one block of kind `Merge`, **sealed by the holder who merged.** It names two parents: the other holder's block and the block of this branch. Their order says nothing (M-48). `log --paths` lists the other holder's patch under the merge block. **The other holder's own block is not in the listing of the branch;** `verify` still reports it, with that holder's seal. A reader who takes the merged branch sees the same. |

**A second measurement of the same day, in the same way,** after a reviewer of RFC 004 asked what a merge does to a side with several blocks. Two holders as before, a reader with no key, and a stranger with a key of their own. One holder builds three blocks, Y1 to Y3, on the block W: one patch, two patches, and one patch. The other holder still stands at W.

| | Question | Measured |
|---|---|---|
| M-42 | The holder who stands at W builds one block X on it, takes the other's branch, and merges. | One block M of the kind `Merge`, with the merging holder's seal, and the parents Y3 and X, in that order. **In this copy the branch lists W, X, M.** Under M stand all four patches of the other side, in their order. Y1 to Y3 are not listed; `verify` reports each with its seal. |
| M-43 | The other holder, who stands at Y3, takes the merged branch with an adopting import. | It is adopted, and the report says that this copy published it with its own key. **In this copy the branch lists W, Y1, Y2, Y3, M:** another line than in the copy of M-42, to the same newest block. **Two further things that this listing shows are held back** until the Prikk team has been told of them. The architect keeps the evidence. |
| M-44 | A reader with no key, who followed the other holder's branch to Y3, takes the merged branch with an adopting import. | **It is not adopted.** It lands as a received branch, and the report says that both branches advanced from one state, so neither holds the other. The reader's branch still ends at Y3. |
| M-45 | `show` with the id of a block that a copy holds and its listing leaves out: X in the copy of M-43, Y3 in that of M-42, M and X in that of M-44. | The patches of that block with their operations, exit code 0. `verify` gives for every block its id and its seals, and neither its kind nor its parents. |
| M-46 | Can the other holder seal the merge block M, which exists? That holder makes the same merge in a second copy, which stands at X. | **It is the same block.** When the copies meet, M carries both seals, each `sound`. |
| M-47 | The stranger seals block X in the way of M-33, takes the holder's seal on X as well, and passes that history on. | A new copy that adopts the two holders' keys keeps both seals on X: the holder's is `sound`, the stranger's `unverifiable`. The branch lands as a received branch, because the stranger's key signed its state. A copy that already held X drops the stranger's seal, as in M-34. |

**A third measurement of the same day** (V-11), with a statement file on each side, and with every kind of copy that can take the branch: the holder who merged, the holder of the other side, a reader who stands at W, a reader who followed the other side, and a new reader.

| | Question | Measured |
|---|---|---|
| M-48 | Does a merge block say which side it was made into? | **Not in `log`, and not in `show`.** It named its two parents in one order in the second measurement and in the other in the third, each time in the order of their ids. No field of its entry in `log` names a side, and `show` gives its patches and nothing else of it. `merge-evidence` speaks of a merge that is still to be made. |
| M-49 | Who takes the branch from the copy of the holder who merged, and what do they list? | A reader at W and a new reader adopt it and list that holder's line: W, X, M. On that line the listing gives steps 4 to 7 of section 7.5 what they need; this was held against `tree --prefix .regn`, with a statement file on each side. A reader who followed the other side does not adopt it (M-44). |
| M-50 | Who takes the branch from the copy of the holder of the other side, after that copy adopted M? | A reader at W, a new reader, and the reader who followed the other side adopt it, and list that holder's line, as in M-43. **So a line travels with the branch as a copy passes it on.** A copy that lists the merging holder's line does not change: the report says that it holds the newest block already, and that the chains differ. |
| M-51 | The holder of the other side builds a block N on M. | The holder who merged adopts it and lists W, X, M, N. A copy of a reader on that line does not adopt N from the copy that built it: it lands as a received branch. Another copy of the same reader adopts it from the copy of the holder who merged. **After a merge there are two published lines to the same blocks, and a reader follows one of them.** |
| M-52 | Both sides create a file at one path, and one holder merges. | `merge-plan` reports a conflict, and `merge` refuses with exit code 1 and writes nothing. Prikk 0.72.0 says that it resolves no conflict. No other kind of conflict was tried. |
| M-53 | Each holder merges the other's side into their own line. | **Two merge blocks, with two ids.** Each lists the patches of the side that it took in. Neither holder's copy adopts the other's merge: it lands as a received branch. |
| M-54 | The holder who merged merges the other side a second time, after it grew. | A second merge block on the same line. The line reads like that of M-49, and a new reader lists the same. |
| M-55 | The side that is taken in holds a merge itself: it took in a block that the merging line holds as well. | The merge block lists the patches that the merging line did not hold, and not the one that it held already. The line reads like that of M-49. |
| M-56 | One patch on both sides: each holder accepted and sealed the same proposal of a third person before the merge. | The patch has one id in both blocks. The merge block does not list it. On the merging holder's line it stands under that holder's own block. |
| M-57 | Two lines that each hold all the work of the other (M-53), and one holder merges again. | **Prikk refuses:** there is no patch to take. So no merge block without a patch came from any merge that was tried. |
| M-58 | A third holder, who stands at a block of their own on W, takes the branch from the copy of M-43 and merges it. | One merge block, which lists each patch that the third holder's line did not hold. It is the same block as when that holder takes the branch from the copy of M-42. The line reads like that of M-49. |
| M-59 | The side that is taken in holds a merge that took in a third side, which the merging line does not hold. | The merge block lists the patches of both, each of them. The line reads like that of M-49. |

**What it means.**

- **A merge is made into one line.** In a copy that lists that line, the patches of the side that was taken in stand under the merge block, with the seal of whoever merged (M-42, M-49, M-54 to M-56, M-58, M-59). For a contribution nothing follows from the seal: any key in force makes the project's seal. RFC 004 draws the conclusion for a statement that counts by the seal of one named key.
- **The line that a listing gives is not fixed by the newest block.** A holder of the side that was taken in keeps another line to the same block, and so does every copy that takes the branch from that holder (M-43, M-50). Steps 4 to 7 of section 7.5 read only the first of the two lines rightly: derived from the text of the steps and from what is held back.
- **The rule that follows** (section 7.5, "A branch with a merge"): regn reads a line through a merge block only where that line is the one that the merge was made into, and stops on the other. It needs nothing new from Prikk. **It rests on what Prikk 0.72.0 lists**, and so it is tied to the Prikk versions that regn was tested with.
- What M-43 shows was put to the Prikk project on 2026-12-30, and it has answered. The two things stay held back for now. A change of what a copy lists changes the ground of the rule, so the rule is measured on the next release of Prikk before this RFC is accepted.
- All of this is measured on Prikk 0.72.0. The lowest Prikk of the release is 0.74.0, and V-9 repeats it there.

## 4. What is not measured yet

| # | Item | Why it matters | When |
|---|---|---|---|
| V-1 | **A patch whose signature was replaced, and one with a second signature.** What `show` reports for each, and that the rule of section 7.6 gives *not judged* or a refusal, and never a wrong speaker. | It is the attack that the model is built against. | **Measured on 2026-12-29:** section 3.5, M-21 to M-28. |
| V-2 | **A rollback.** `log` says that it lists rollback blocks, and a block has the fields `rollback_block` and `rollback_patch_count`. What a rollback does to the operations of a statement file. | "Written once" must name it. | **Measured on 2026-12-30:** M-35 to M-37. A rollback takes the branch to the empty state. regn does not judge a history that holds one, and says why. |
| V-3 | **Cost.** Time and memory for a record of 1,000 and of 10,000 statements, and for a code history of 100,000 blocks: one `log --paths`, and one `show` for each patch that creates a statement. | The bounds of section 7.3 are set from it. | Before 0.3.0 is released. Prikk's architect measured on 0.72.0, and wrote on 2026-12-29: a `show` costs more with the number of blocks before it than with the number of patches, about 1 ms in a history of 20 blocks and about 8 ms in one of 2,000. For 10,000 statements in as many blocks, a process for each statement is then the wrong way, and one walk that carries the signatures would be the right one. Prikk notes that as a candidate and promises nothing. regn measures it itself before it sets a bound. |
| V-4 | **macOS and Windows.** Paths, line endings, the name of the program, and which variables give Prikk its home there. | The tool is to run there (requirement OPS-4). | In CI, with the build |
| V-5 | **Two adopted keys under one key id; a key adopted under two ids.** What `trust maintainer list` reports in its fields `defect` and `also_adopted_as`. | A key id must lead to exactly one public key, or to none. | **Measured on 2026-12-29** as far as the commands of 0.72.0 reach: M-29. The rule stays as designed: a key with a `defect`, or one that is also adopted under another id, is not judged. |
| V-6 | **Histories written by older versions of Prikk, and older repository formats.** Whether every block still comes with its operations. | Fail closed is designed; how often it happens is not known. | Before 0.3.0 is released |
| V-7 | **A deletion or a move of the folder `.regn` or `.regn/statements`.** Whether it is reported as one operation on the folder, or as one for each file. | The rules of section 7.5 must see every statement that it touches. | **Measured on 2026-12-29:** M-30. Every file has its own operation, so the rules see each statement. A folder that was moved reads as statements that were deleted, and files that were created where no statement lives. |
| V-8 | **`prikk remote`:** its reports and its refusals. | Following, in phase 2. | When Prikk 0.74.0 is published |
| V-9 | **Every measurement of section 3, again, on Prikk 0.74.0.** | The lowest Prikk version is 0.74.0. | When it is published |
| V-11 | **A branch with a merge, beyond the first two measurements of section 3.8.** | The reading of a merge is designed from it. | **Measured on 2026-12-30:** M-48 to M-59. Left: a merge after a conflict, which no Prikk makes today, and whatever kind of history this list did not think of. Section 7.5 reads no merge with a Prikk that regn was not tested with, so such a merge is measured before regn reads one. |
| V-10 | **One patch that creates a file at a path, takes it away, and creates it there again.** Whether Prikk makes such a patch, and how `log` lists its operations. | A statement id is a patch and a name, and must name one statement. Section 7.6 has the rule, which holds whatever the answer is: the first file is the statement, and the later one is a fault. | With the build of 0.3.0. The rule does not wait for it. |

**V-1 was answered with a test tool of regn's own** (section 3.5), so that it waited for nobody. The bundles that it made are kept by the architect, and become the prepared bundles of section 12 when this RFC is built. A published test file from Prikk is no longer asked for: the tool is small, and it is needed again only when Prikk's format changes.

## 5. Goals and non-goals

**Goals.** One crate that knows Prikk. A fixed list of commands. Reports read strictly. Bases and standing derived by rules that live in one place and are tested with planted wrong inputs. The full check of a record, for people and for programs.

**Non-goals.**

- Fetching anything. The tool reads a repository that is already on the machine. The RFC on following adds sources.
- Reading a branch that a copy received and did not adopt (M-9). regn refuses it in plain words; design question DQ-14.
- Patches that are committed and not sealed. `regn check` reads history and says that it did not look at what waits.
- Changing anything in a repository, the keys that it adopts included.
- Actors and bindings (the RFC on actors and keys). Pages. Any change to Prikk.

## 6. What people and programs see

### 6.1 `regn check`

```text
regn check [--record RECORD_ID] [--format json]
```

Run at the root of a working copy. It reads the history of the branch that is checked out.

```text
$ regn check
Record    ddf4de42ed8b7580fcd35717aae6f128bcf399357a3784d3a889c8045dcd66c4/project-0000000000000001
          It is the only record on this branch.
          regn cannot tell whether this is the record of the project you mean.
          Compare its id with the one that the project publishes.
Project   "Example project"
          A name is a label. The record is the id above.
Keys      The record names 1 maintainer key:
            b3956dae8776aad8e85a71277100f7f41b4eed897f6c3660c15c240948387574
          This copy adopts it, so Prikk checked its seals here.

3 statements of this record. 3 stand.

  contribution: review, "The storage design."
    id          5057ef3ebf4c4654b8482faee0dd5a9dcd8c9efee2e53a1f1779afd23335fe6a/contribution-0000000000000003
    standing    acknowledged by the project
    speaker     key a411b88bbd62168e82cc066dd459d47b531c7d6482be2fed45e3f6d7c8f24321
                The statement names this key, and Prikk reports its signature on the patch
                that created the statement.
                This does not say who holds the key.
    sealed by   key b3956dae8776aad8e85a71277100f7f41b4eed897f6c3660c15c240948387574
                The record names this key as the project's, and Prikk reports its seal.
                This does not say that its holder checked what the statement says.
    subject     the speaker
    time        the statement says "2027-02"; Prikk records order, not time

  …

Read: the history of the branch heads/main, with prikk 0.74.0.
Not looked at: files in this folder that are not committed, and patches that are not sealed.
  `regn check --files-only` checks the form of the files here. `prikk status` shows what waits.
Nothing was fetched: this is the record as this copy holds it.
```

The ids and keys are those of the measurement. In the contributor's own copy, before the project sealed, the same statement reads:

```text
    standing    said, not sealed by the project
    sealed by   key a14a63a68d2f7f0f194d4e27265d3ad2273b28eba9e0134a1310ca74afe025cc
                The record does not name this key for this block. Its seal says nothing about the project.
```

**The record.** This is the basis *record as told*. Its two fixed sentences are the last two lines under `Record` above, and before them stands who gave the id. With `--record`, regn reads that record and says "Given on the command line." Without it, regn reads the only record whose root lies on the branch, and says "It is the only record on this branch." Where the branch holds several roots, regn stops and lists their ids.

**The keys.** regn lists the keys that the record names at the newest block, and says for each whether this copy adopts it. It also lists a key that the copy adopts and the record does not name, with: "Its seals say nothing about this project." It never says who adopted a key: Prikk's reports do not say.

| Result | Exit code |
|---|---|
| Prikk's own verification passed, the whole history could be read, the record has no open fault, nothing waits that would be one, and every statement of it could be judged. | 0 |
| Anything else. The output says what: an open fault of the record, an act that waits and would be a fault, a statement that is *not judged*, or a check that could not run (section 7.6). | 1 |
| A command that was not understood | 2 |

**Exit code 0 says that the record is in order. It does not say that every statement is acknowledged:** a statement that the project has not sealed is in order, and is shown with the standing it has.

**The report for programs.** `--format json` gives the same content as one JSON object. Four rules hold for it:

- **Ids, not words.** Every fixed sentence of the report for people has an id here. A program reads the id and never the words. The reference page of the report, which is written with the build, gives each id with its sentence.
- **Three answers stay three.** A basis is `present`, `absent` or `not-judged`. No field that can be *not judged* is a true-or-false value.
- **Every field is always there.** Where it has nothing to say, it is `null` or an empty list. A report with another set of fields or of ids has another `schema_version`, and a program that meets a version which it does not know stops, as regn does with a report of Prikk.
- **Nothing of the machine, and no words of Prikk's** (requirement SEC-11). A path is a path inside the repository. A key is a public key: a key id is a label that anyone can choose, and it is never copied. The words of a statement are in one field, `statement`, and they are the speaker's.

The object:

| Field | Value |
|---|---|
| `schema_version` | `regn-check-report-v0`. |
| `regn_version` | The version of this regn. |
| `prikk` | `version`, and `tested`: `yes` or `newer-than-tested`. `null` where Prikk was not found. |
| `result` | `in-order`, `not-in-order` or `could-not-run`. **The exit code is 0 exactly when this is `in-order` and `prikk.tested` is `yes`.** |
| `could_not_run` | `null`, or `reason`: the id of a situation of section 6.3; and `records`: the ids of the records on the branch, where the reason is `several-records`. |
| `read` | `ref`: the branch. `blocks`: how many were read. `newest_block`. `null` where nothing was read. |
| `record` | The record, below. `null` where the check could not run. |
| `statements` | One object for each statement of this record, below, in the order in which the history created them. |
| `open_faults`, `settled_faults` | The faults of the record, below. |
| `would_be_faults` | The acts that wait and would be a fault, below. |
| `not_judged` | Everything that regn could not decide. Each: `what` (`record`, `keys-in-force` or `statement`), `statement` (its id, or `null`), `reason` (an id, below), and `from_block` (a block id, or `null`). |
| `other_records` | For each other record that a statement on the branch names: `id`, and `statements`, their number. They are not judged. |

`record`:

| Field | Value |
|---|---|
| `id` | The record id. |
| `given_by` | `only-record-on-branch` or `command-line`. |
| `name` | The name that the `project` statement which stands gives. A label. |
| `root` | `counts`, `does-not-count` or `not-judged`. |
| `keys_in_force` | `answer`: `known` or `not-known`. `from_block`: the block from which they are not known, or `null`. |
| `keys` | One object for each key that the record names at the newest block, and for each maintainer key that this copy adopts: `public_key`; `named`: `yes`, `no` or `not-judged`; `adopted_here`: `yes` or `no`. |

A statement:

| Field | Value |
|---|---|
| `id` | The statement id. |
| `kind` | The kind that the file gives. `null` where the file does not follow the form. |
| `created` | `block` and `patch`. |
| `statement` | The object of the file as its creating patch wrote it. `null` where the file does not follow the form. |
| `standing` | One id of the next table. |
| `reason` | `null`. For `proposal`: `would-count-with-a-seal-in-force`. For `does-not-count`: `replaces-what-does-not-stand`, `key-may-not-end-it` or `already-ended`. |
| `ended_by` | `null`, or `how`: `withdrawal`, `replacement` or `removal`; with `statement` (the id of the withdrawal or of the replacement, else `null`), `block` and `patch`. |
| `signed` | `answer`: `present` or `not-judged`. `key`: the key that the statement names. `reason`: `null`, `another-signer-named` or `prikk-outcome`. `prikk_outcome`: `null`; or, with that last reason, Prikk's word for the outcome where this regn knows the word, `none` where Prikk reports no signature, and `unknown` otherwise. |
| `sealed` | `answer`: `present`, `absent` or `not-judged`. `block`. `key`: the key in force that sealed it, or `null`. `other_keys`: the keys that sealed it, that this copy can name, and that are not in force. `reason`: `null`, `seal-not-checked-or-key-not-named` or `keys-in-force-not-known`. |
| `evidence` | For each patch that the statement points to (section 7.7): `patch`; `held`: `yes` or `no`; `signed_by`: the public key that Prikk reports, or `null`; `prikk_outcome`, as above. |
| `notes` | The ids of further sentences that the statement carries: `withdrawal-not-sealed-here`, `unjudged-withdrawal-names-this`, `unjudged-replacement-names-this`, `removal-proposed`, `work-not-in-the-core-list`, `holds-characters-that-show-nothing` (RFC 002, section 7.3). |

`standing`:

| Id | Of | In the report for people |
|---|---|---|
| `acknowledged` | a contribution | acknowledged by the project |
| `said-not-sealed` | a contribution | said, not sealed by the project |
| `withdrawn`, `replaced`, `removed`, `removed-after-fault` | a contribution; `replaced` also of a `project` statement | It has ended, and `ended_by` says how. |
| `counts` | a `project` statement that stands; a withdrawal that ended a contribution | It counts. |
| `proposal` | a successor that the project has not sealed | A proposal. `reason` says what would make it count. |
| `does-not-count` | a successor, a withdrawal or a replacement | It has no effect. `reason` says why. |
| `fault` | a statement whose file has a fault, and that is therefore not shown as standing | The fault is in `open_faults` or in `settled_faults`. |
| `not-judged` | any | The reasons are in `not_judged`. |

A fault, in `open_faults` and in `settled_faults`:

| Field | Value |
|---|---|
| `id` | A fault id of section 7.6, or a refusal id of RFC 002. |
| `statement` | The id of the statement whose file it lies in, or `null`. |
| `path` | The path inside the repository. |
| `block`, `patch` | Where the act is. |
| `settled_by` | `null` in `open_faults`. In `settled_faults`: `how`: `deletion`, `successor` or `from-the-start`; with `block`, `patch`, and `statement`: the id of the successor, else `null`. |

An entry of `would_be_faults` has `id`, `statement`, `path`, `block` and `patch` as a fault has them, and `sealed_by`: the keys that sealed that block and that this copy can name.

The reasons in `not_judged`: `root-seal-not-judged`, `keys-in-force-not-known`, `another-signer-named`, `prikk-outcome`, `seal-not-checked-or-key-not-named`, `deletion-in-a-block-not-judged`. The reasons in `could_not_run`, for the situations of section 6.3 in which nothing was judged: `prikk-not-found`, `prikk-too-old`, `unknown-report-version`, `prikk-verify-failed`, `not-a-repository`, `no-record`, `several-records`, `branch-not-adopted`, `history-too-long`, `block-without-operations`, `unknown-kind-of-block`, `unknown-kind-of-operation`, `rollback-in-history`, `line-that-a-merge-took-in`, `merge-with-untested-prikk`, `repository-changed`.

**What the report does not carry:** a time of the check, a name of the machine or of its user, a key id, and a message of Prikk. Two runs on the same copy with the same regn and the same Prikk give the same bytes.

### 6.2 `regn show STATEMENT_ID`

One statement, with everything section 6.1 shows for it, and with the full text of the file as its creating patch wrote it. It takes `--record` as `regn check` does.

### 6.3 When something is in the way

Each has one sentence of regn's own that says what happened, that nothing was changed, and the way on (requirement UX-5). **Prikk's own message is never copied:** it can hold a path of the machine. Where Prikk's account helps, regn names the Prikk command that shows it.

| Situation | regn says |
|---|---|
| `prikk` is not found. | That regn needs Prikk, and where its documentation is. |
| Prikk is older than the lowest version. | Both versions, and that nothing was checked. |
| Prikk is newer than the range that this regn was tested with. | Both, that the check ran, and that its result is marked *not confirmed for this Prikk*. The exit code is 1. |
| A report has a schema version that this regn does not know. | The report's name and version, and that nothing was judged. |
| `prikk verify` does not pass. | That regn judges no statement of a history that Prikk does not verify, and that `prikk verify` gives Prikk's account. |
| This is not a repository. | That. |
| The branch holds no record. | That, and how a record begins. |
| The branch holds several records and none was named. | Their ids, and `--record`. |
| The branch was received and not adopted. | "regn cannot read this branch yet: this copy received it and has not adopted it." |
| The history is longer than regn reads, a block came without its operations, or the history holds a kind of block or of operation that regn does not know. | Which of them, and that nothing was judged. |
| This copy lists the branch along a line that a merge took in (section 7.5). | "regn cannot read the line that this copy lists. Another line took it in by a merge, and regn reads a branch only along the line that each merge was made into." Then the merge block; that regn cannot tell which line is the project's; that a new copy which takes the branch from the repository that publishes the record lists the other line, where its keeper made that merge; and that nothing was judged. |
| The history holds a merge block, and Prikk is newer than the range that this regn was tested with. | Both versions, that regn reads a merge only with a Prikk that it was tested with, and that nothing was judged. |
| The history holds a rollback of Prikk (section 3.7). | "This history holds a rollback. A rollback of Prikk takes the branch back to the empty state, with every statement of this record." And that nothing was judged. |
| The repository changed while regn was reading. | That, and to run the check again. |

## 7. Design

### 7.1 The one crate

`regn-prikk` is the only crate that starts `prikk` and the only one that knows the shape of a Prikk report. It gives the rest of regn values of `regn-model`: a public key, a patch id, "Prikk reports a signature by this key on this patch, with this outcome", "this block carries a seal by this key, with this outcome". If Prikk changes, one crate changes.

### 7.2 The commands that regn may start

| Command | For |
|---|---|
| `prikk --version` | The version check. |
| `prikk verify --format json` | Prikk's own verification; every seal on every block, by key id, with its outcome. |
| `prikk trust maintainer list --format json` | The public key behind each key id that this copy adopts. |
| `prikk log --paths --limit N --format json` | The blocks of the branch, in order; for each, the operations of its patches and the paths they name. |
| `prikk tree --prefix .regn --format json` | The entries under `.regn/` at the newest block: a second account of what the operations must add up to. |
| `prikk show <patch id> --format json` | The signature that Prikk reports for a patch; the text of a file that the patch created. |

**The list is data in one place, and a test fails when `regn-prikk` can start anything that is not on it.** No command on it reads a seed, and each ran with an empty home in the measurement. `commit`, `seal`, `sync`, `setup`, `merge`, `bundle`, every `key` command and every `trust` command that changes something are not on it (requirement SEC-1, invariant INV-1).

### 7.3 How the process is started

- **Directly, never through a shell.** Arguments are a list. An id is checked to be exactly 64 lower-case hexadecimal digits before it is used.
- **The program** is the `prikk` found on `PATH` when regn starts, resolved once to an absolute path. A relative entry of `PATH`, or an empty one, is skipped.
- **The environment is cleared.** On Linux the child gets four variables and no other: `HOME`, a **folder that regn makes new for the run**, readable by the user alone, which holds nothing but one empty folder, and which regn removes at the end; `XDG_CONFIG_HOME`, that empty folder; `LANG`, set to `C.UTF-8`; and `PATH`, which holds the folder of the resolved `prikk` and nothing else. So the child could not find a seed even if a command tried. The measurement of section 3 ran with these variables; its `PATH` held two system folders more, and that the reads need neither is confirmed with V-9. The lists for macOS and Windows are set from V-4.
- **Standard input is closed.** Standard output and standard error are read with a bound on their size, and the call has a bound on its time. Passing a bound stops the child and fails the check. regn sets no bound on the child's memory; on a host, the sandbox does ([threat model](../../docs/src/design/threat-model.md), C-16d).
- **The working folder** is the repository.
- **First values of the bounds:** 120 seconds for a call; 64 MiB for a report; 100,000 blocks for `log`. They are set anew from V-3 before the release, and the reference names them.

### 7.4 How a report is read

1. It is parsed with `regn-json`: a repeated key, or a text beyond the bounds, fails the call.
2. **Its `schema_version` must be one that this regn lists.** Otherwise the call counts as not made.
3. **A key that regn does not know is ignored,** because Prikk's contract says that a version only gains fields.
4. **A value that regn does not know, in a place where Prikk's set of values is open, is carried as "unknown" with its text.** It never equals a known value and never counts as a pass. Examples: an `outcome` other than the four that Prikk documents; a kind of block; a kind of operation.
5. **A field that regn needs and does not find** fails the check.
6. **Free text and local paths are dropped where they are read:** a `message`, a `repository`, the message of a commit. They never reach `regn-model` (requirement SEC-11). A short token of Prikk, such as the id of a refusal or the name of a branch, is passed on only if it is made of ASCII letters, digits, `-`, `_`, `.` and `/`, and is at most 128 bytes long.
7. **A `refusal-v1` report** is read for its id, which regn turns into a sentence of its own (section 6.3).

### 7.5 Reading the history

Every step must succeed, or regn stops and judges nothing. This is requirement SEC-14: no partial reading is ever shown as a record.

| Step | Call | What must hold |
|---|---|---|
| 1 | `--version` | The version is at least the lowest one. |
| 2 | `verify` | `verdict.ok` is true. regn keeps the seals of every block. |
| 3 | `trust maintainer list` | regn keeps, for each entry without a `defect`, its key id and its public key. **A key id that leads to two public keys leads to none.** |
| 4 | `log --paths --limit N` | `truncated` is false. Every block has its `operations`. Every block is of kind `Root`, `Normal` or `Merge`, and no block is a rollback or holds rolled-back patches. Each block names the next older one among its parents, and the oldest is of kind `Root`. A block of kind `Merge` names exactly two parents. Every block has seals from step 2. |
| 5 | `tree --prefix .regn` | Its point is the newest block of step 4. If it is not, the repository changed between the calls. |
| 6 | (no call) | regn walks the blocks from the oldest to the newest, and the operations of each in their order. An operation **touches the record** when one of its paths is `.regn` or lies under it. Section 7.6 says what each kind of operation does. An operation of a kind that regn does not know stops the check wherever it is, because regn cannot tell which paths it touches. **At a block of kind `Merge`, regn goes on only where the line is the one that the merge was made into** (below). |
| 7 | (no call) | The files that step 6 leaves standing must be exactly the plain files that step 5 lists. A difference stops the check: the two accounts disagree. |
| 8 | `show <patch id>`, once for each patch that created a statement file | The operation that names the path is a `create-file` with a text. regn keeps the text, and the one signature that Prikk reports. |

The text of a statement is what step 8 returns: what the creating patch wrote. regn never reads a statement from the working folder, and never from the tip of the branch.

**A branch with a merge.** A merge takes the work of one side into the line of the other (section 3.8). After it, two lines lead to the same newest block, and a copy lists one of them.

- **regn reads a line through a merge block only where it is the line that the merge was made into.** There the patches that came in stand under the merge block, and steps 6 and 7 read them as they read any block (M-42, M-49, M-54 to M-56, M-58, M-59).
- **On the other line regn stops,** with the situation of section 6.3: nothing is judged. It stops also at a merge block where it cannot tell the two apart, and at every merge block when Prikk is newer than the range that this regn was tested with.
- **How regn tells the two lines apart is designed and measured, and is not written here yet.** The block names no side (M-48), and the way rests on the two things that section 3.8 holds back. It uses the listing of step 4 and no further call. It is written here together with a measurement on the next release of Prikk (section 14).
- **One newest block, one record** (derived, and measured for the histories of section 3.8 only): at most one line to a newest block passes, the one that runs at every merge block through the side that the merge was made into. So two copies that regn can read, and that end at the same block, give the same record; a copy on another line gets no answer, and never a different one. It rests on four things that Prikk 0.72.0 does: on the line that a merge was made into, the merge block lists the patches of the other side that this line did not hold (M-42, M-55, M-56, M-58, M-59); a merge block lists a patch (M-57); the same two sides merged the other way make another block (M-53); and a fourth, which is held back with the way itself.
- **Under a merge block, a statement is judged by the seals of the merge block,** as under any block. The seal of the block that first held it says nothing on this line.
- **What it costs.** A holder whose work another holder merged, and who then adopts that merge, lists a line that regn does not read from then on, and so does whoever takes the branch from that holder (M-43, M-50). That comes at every merge, for every holder whose work was taken in. They take the branch into a new copy. Section 11 says what a project does so that the line it publishes stays one that regn reads.

### 7.6 Judging

**Three answers, never two.** Every question of this section has three answers: *yes*, *no* and *not judged*. regn answers "no" only where it could decide it. What it could not decide is *not judged*, and is never treated as "no": not for a signature, not for a seal, not for a deletion, and not for the keys of a record. **And every answer is about this copy.** Another copy can hold a signature or a seal that this one lacks (M-5).

**The operations.** Prikk's reference names seven kinds of operation. The measurement saw four of them (M-17).

| Operation that touches the record | Effect |
|---|---|
| `create-file` at `.regn/statements/<a permitted name>`, where no statement stands | A statement is created. Its id is this patch and this name. |
| `create-file` at such a path, where a statement stands | A fault: `created-where-a-statement-stands`. The statement that stands is not changed. |
| `create-file` at such a path, where no statement stands, by a patch that created a file at that path before | A fault: `created-twice-by-one-patch`. **One id names one statement:** the first file that the patch created there. The later file is no statement. |
| `create-file` of another file directly under `.regn/statements/` | A fault, with the refusal id `bad-file-name`. |
| `create-file` at any other path that touches the record | A fault: `stray-file`. |
| `create-symlink` | A fault, with the refusal id `not-a-plain-file`. regn follows no link. |
| `edit-text`, `replace-binary`, `change-perm` | The statement at that path has a fault: `edited`, with the patch. |
| `rename-path` | Every statement at or under either path has a fault: `moved`. A file that a move brings to a path that touches the record is no statement, because no patch created it there: it is the same fault. |
| `delete-node` | For every statement at or under that path: the rule of deletion, below. |

**Whose act it is.** Every row above is judged together with the project's seal on the block that holds the patch. **Only what the project sealed is the record's.**

| The project's seal on that block | |
|---|---|
| present | The act is the record's. Where the row says "a fault", the record has that fault. |
| absent | **The act waits.** It changes nothing in the record: a statement that it touches keeps its standing, and a statement that it creates is *said, not sealed by the project*. Where the row says "a fault", regn lists the act as **what would be a fault if the project sealed this block**, with the block and the keys that did seal it. |
| not judged | A statement that the act touches is *not judged*, with the reason. No fault. |

So whoever passes a copy on cannot give a record a fault, and cannot take a statement out of a reader's sight, by adding a block of their own. And a contributor who checks their own copy sees what the project would be sealing.

A statement with a fault is not shown as standing. That can only make regn show less.

**The speaker.** For a statement whose text follows the form, with the one signature that Prikk reports for its creating patch:

| Prikk reports | The basis *signed* |
|---|---|
| `outcome` is `sound`, and `public_key` is exactly the key that the statement names | **Present.** |
| `outcome` is `sound`, and `public_key` is another key | **Not judged.** "Prikk names another signer. regn cannot tell whether the key that the statement names signed as well." |
| Any other outcome, an unknown one, or no signature | **Not judged**, with Prikk's outcome. Prikk names a signature that failed before one that did not, so the named key may have signed. |

No row gives a speaker other than the key that the text names. **A signature can hide a speaker; it cannot make one.**

**The project's seal on a block.** For a block, with every seal that `verify` reports on it, and with the keys in force at it:

| The seals of the block | The project's seal |
|---|---|
| One has the outcome `sound`, its key id leads to a public key (step 3), and that key is in force at this block | **Present**, with that key. |
| None is as above, a key is in force, and one seal has another outcome, or a key id that leads to no public key. Or the keys in force at this block are not known. | **Not judged.** "This block carries a seal that Prikk could not check here, or whose key this copy cannot name." Where the keys in force are not known, regn says from which block on. |
| No key is in force: the block stands before the block of the root | **Absent**, whatever the block carries. No seal can be the project's there. |
| Every seal is `sound`, by a key that this copy can name and that is not in force | **Absent** in this copy. For each key that did seal: "The record does not name this key for this block. Its seal says nothing about the project." |

The basis *sealed* of a statement is the project's seal on the block whose operations hold its creating patch. regn reads every seal of a block. It does not use the field `trusted_by`, which names one (M-5).

**The keys in force** follow the rules K-1 to K-6 of RFC 002, along the walk of step 6. Within a block, patches are taken in their order.

| Where | The keys in force |
|---|---|
| Before the block that holds the root | None. |
| At the block that holds the root | The keys that the root names. |
| At every later block | The keys named by the `project` statement that stood when that block began. |
| From the block after a successor that is *not judged* | **Not known**, to the end of the history. |

**The root** is judged by the project's seal on its own block.

| The project's seal there | |
|---|---|
| Present | The root counts (K-1). |
| Absent | The root does not count. The record has the fault `root-does-not-count`, and regn judges no statement of it. |
| Not judged | **regn cannot judge this record in this copy.** It says so, lists the keys that the root names, and says which of them this copy does not adopt. It judges no statement of the record. This is no fault of the record. |

**A successor** is a `project` statement that names this record and replaces a `project` statement of it. Its speaker is shown and judged like any other, and does not decide whether it counts.

| It replaces | The project's seal on its block | |
|---|---|---|
| the `project` statement that stands | present | **It counts** (K-2). It stands from here on, and its keys are in force from the next block. |
| the `project` statement that stands | absent | A proposal. It does not count, and it is no fault. **regn names it and says what would make it count:** the seal of a key that is in force at this block. Such a seal can come later (M-32), and the record would then change from the next block on, backwards for whoever had read it before. |
| the `project` statement that stands | not judged | regn cannot tell whether the keys changed. From the next block on, the keys in force are not known. The statement that stands is then the last one that is known to stand. |
| a successor that is itself not judged | any | **Not judged.** The earlier one may stand, so this one may count as well. |
| a `project` statement that no longer stands | present | It does not count, and the record has the fault `replaces-what-does-not-stand` (K-5). |
| a `project` statement that no longer stands | absent | It does not count, and it is no fault. It waits: regn lists it as what would be the fault `replaces-what-does-not-stand` if the project sealed this block. |
| a `project` statement that no longer stands | not judged | It does not count. Whether the record has the fault is *not judged*. |

**A `project` statement in a format that this regn does not know** is read by its envelope (RFC 002, section 9). Without `record` and `replaces` it has the shape of a root; with both, that of a successor; with one of the two it takes no statement's place and names no record of its own, and changes nothing (RFC 002, section 9, rule 4, the second promise). As a successor that names this record, **regn cannot tell whether it counts**. Where the project's seal on its block is present or not judged, the answer is *not judged*, whatever the statement replaces: from its patch on regn does not know which `project` statement stands, a later successor of the last statement that is known to stand is not judged either, and **from the next block on the keys in force are not known**. Where that seal is absent it does not count, and regn lists it as a `project` statement in a format that it does not know, which the project did not seal: what it would be with that seal, regn cannot tell. It is never a fault of the record. Where it is the root of the record that regn was asked about, regn cannot judge that record, and says that the record is written in a format that it does not know.

**Standing**, for a contribution of this record whose text follows the form:

| *signed* | *sealed* | Standing |
|---|---|---|
| present | present | **acknowledged by the project** |
| present | absent | **said, not sealed by the project** |
| not judged | present, absent, or not judged | **not judged**, with the reasons |
| present | not judged | **not judged**, with the reason |

**The rule of deletion.** For a `delete-node` that touches the file of a statement:

| The statement | The project's seal on the block of the deletion | |
|---|---|---|
| A `project` statement that counts or counted | present | Nothing ends (K-6). The record has the fault `project-statement-deleted`. |
| A `project` statement that counts or counted | absent | Nothing ends. No fault: the deletion waits, and regn lists it as what would be that fault if the project sealed this block. |
| A `project` statement that counts or counted | not judged | Nothing ends. Whether the record has the fault is *not judged*. |
| A successor that is not judged | any | *Not judged*: regn cannot tell whether the statement counted. No fault. |
| A contribution that has not ended | present | It is **removed**: the project's act. |
| A contribution that has not ended | absent | **A proposed removal.** Nothing ends, the statement keeps its standing, and it is no fault. regn adds: "A patch in this copy deletes this statement's file, in a block that the project has not sealed." |
| A contribution that has not ended | not judged | The statement is *not judged*: "A patch deleted this statement's file, in a block whose seal regn could not judge here." No fault. |
| Any other: a withdrawal, a statement that has ended, a statement that does not count | any | Nothing changes: an ending is final (RFC 002, section 7.10). No fault. |

**Endings by a statement,** by the rules of RFC 002, section 7.10:

- **A withdrawal counts** when it is *signed*, names this record, names a contribution of this record that history created before it, and its speaker is the speaker of that contribution or the key that the contribution names as its subject. It ends the contribution, sealed by the project or not. Where the project's seal on its block is not present, regn adds: "This copy holds no seal of the project on this withdrawal. Readers of the project's own record may not see it yet."
- **A replacement of a contribution counts** when it is *signed*, names this record, names a contribution of this record that history created before it, and has the same speaker. The earlier contribution is then *replaced*, and the new one is judged like any other.
- A withdrawal or a replacement that names the right key and is itself *not judged* ends nothing. The statement that it names carries: "A withdrawal that regn could not judge names this statement", or the same for a replacement.
- One that is *signed* by a key that may not end the statement, or that names a contribution which has already ended, **does not count**. regn lists it with the reason, and it ends nothing. **It is not a fault of the record, and it does not change the exit code:** it is somebody's word that has no effect.
- A statement that names a statement which the history of this record did not create before it, or one of another kind than its key asks for, breaks rule R-5 of RFC 002: `of` asks for a contribution, and `replaces` for a statement of the file's own kind. That is the fault `names-no-statement-of-this-record`.
- **An ending is final.** Nothing brings an ended statement back.

**Other statements on the branch.** A statement that names another record is counted and listed with that record's id, and not judged. A file in a format that this regn does not know is held to the strict form and read for its envelope only; RFC 002, section 9, says what the envelope alone decides. A file that does not follow the form is a fault, with its refusal id.

**Five things are kept apart,** and each has its own place in both reports:

| | What it is | Exit code |
|---|---|---|
| **An open fault of the record** | The record breaks a rule of RFC 002, by an act that the project sealed, and the project has not settled it. It has an id, below. | 1 |
| **A settled fault** | The same, and the project has settled it (below). It is listed with what settled it. | It does not change the exit code. |
| **What waits and would be a fault** | An act in a block that the project has not sealed, which would give the record a fault if the project sealed that block. | 1 |
| ***Not judged*** | regn could not decide, in this copy. It names what it could not decide, and why. | 1 |
| **The check could not run** | A situation of section 6.3. Nothing was judged. | 1 |

Something that **does not count**, and a proposal that would be no fault, are none of the five. Each is listed with its reason, and does not change the exit code.

**The faults, and their ids.**

| Fault | Id |
|---|---|
| A statement file was changed after it was created: its text, its bytes, or its permission. | `edited` |
| A statement file, or a folder that holds one, was moved; or a file was moved to a path that touches the record. | `moved` |
| The file of a `project` statement that counts or counted was deleted. | `project-statement-deleted` |
| A file was created at a path that touches the record and is not directly under `.regn/statements/`. | `stray-file` |
| A file was created where a statement stands. | `created-where-a-statement-stands` |
| One patch created a file at one path of the record a second time, after the first was deleted or moved. | `created-twice-by-one-patch` |
| A file directly under `.regn/statements/` does not follow the form, or has a name that is not permitted. | Its refusal id of RFC 002. |
| A statement names a statement that this record does not hold before it, or one of the wrong kind. | `names-no-statement-of-this-record` |
| The project sealed a successor that names a `project` statement which no longer stands. | `replaces-what-does-not-stand` |
| No key that the root names sealed the root's block: another key sealed it, or nobody did. regn then judges no statement of the record. A seal by one of those keys can still reach that block (section 3.6), and then the root counts. | `root-does-not-count` |

**How a fault ends.** A fault is a fact of a history that is never rewritten, so regn lists it for good. But the project can **settle** it in the open, and a settled fault no longer changes the exit code. A fault is settled by a later act in a block that carries the project's seal:

| The fault lies in | It is settled when |
|---|---|
| The file of a contribution or of a withdrawal, a file that is no statement, or a `project` statement that never counted. That is: `edited`, `moved`, `stray-file`, `created-where-a-statement-stands`, `created-twice-by-one-patch`, a refusal id, `names-no-statement-of-this-record`, `replaces-what-does-not-stand`. | **The project deletes that file,** where it now lies. For `moved`: no file of the move is left at a path that touches the record. A contribution whose file had the fault stays not standing, and regn shows it as *removed by the project, after a fault*. |
| The file of a `project` statement that counts or counted: `edited`, `moved`, `project-statement-deleted`. | **A successor that counts replaces that statement.** Its file is never deleted (K-6); the successor says the name and the keys again, in a file that nobody touched. Where the statement no longer stood when the fault was made, the fault is settled from the start. |
| The root: `root-does-not-count`. | Never. There is no record to settle it in. |

Settling brings nothing back: a statement whose file had a fault is written again by whoever wants it said. And it hides nothing: both reports keep the fault, its patch, and the act that settled it.

**These rules are functions in `regn-model`.** They take the facts as values and return bases, standing and faults. They start nothing and read nothing, so each can be tested with a planted wrong input.

### 7.7 Patches that a statement points to

A contribution may point to patches as evidence. For each, regn asks `show` and reports one of:

- "This copy does not hold that patch."
- "Prikk reports a signature by key K on this patch." with the outcome, and always with: "This does not show who wrote the patch. Anyone who holds a patch can sign it."

This is the first part of requirement CAP-5. A listing of every patch of a branch by signer needs one `show` for each patch, and a decision on how such weak facts are shown to people. It waits for the RFC on pages, with the cost that V-3 measures.

### 7.8 Versions of Prikk

`regn-prikk` holds two values: the lowest Prikk version, **0.74.0**, and the range that this release was tested with. [Upstream](../../docs/src/project/upstream.md), section 2.3, says how the range is widened. CI installs the lowest version and the newest tested one, each from its published release with its checksum verified, and runs the tests against both.

## 8. Data, state and lifecycle

regn keeps nothing between runs. Each run starts Prikk anew, in an empty home of its own, and removes that folder at the end. A cache is a later decision, taken from the cost that V-3 measures.

## 9. Compatibility and migration

- A Prikk release that changes a report's schema version makes the check stop, with a sentence, until a regn release lists the new version. That is intended: regn does not guess at a report it was not tested with.
- regn's own report is `regn-check-report-v0`. Within a version, changes only add.
- If Prikk comes to report every signer of a patch (UD-3) and the public key of every sealing key (UD-8), fewer statements are *not judged*. No rule of this RFC changes, and no statement that counts today stops counting.

## 10. Security and privacy

| Threat | What this RFC does |
|---|---|
| T-1: overclaim | The rules of section 7.6 live in one place; an unknown or missing value never passes; exit code 0 is defined narrowly, and section 6.1 says what it does not mean. |
| T-2: a false speaker | The speaker is the key that the text names, and only an exact match with a `sound` signature confirms it. Every other report gives *not judged*. |
| T-3: confusion of key ids | Keys are compared by public key, and shown whole. A key id is turned into a public key through this copy's own list, and a key id that leads to two keys leads to none. |
| T-5: a project imitated | The record id is shown whole, with the sentence that regn cannot tell whose record it is. |
| T-6: a statement changed later | Edits, moves and deletions are read from history; the working folder is never read. |
| T-7: history withheld | A listing that was cut short stops the check. What a source never sent cannot be seen (RR-2), and the report says "nothing was fetched". |
| T-8: the meaning of a report changes | Schema versions are listed; the tested range; the measurements are repeated for each Prikk release. |
| T-15: leaks | Free text and local paths are dropped on reading. A test plants a path in every text field of every report and looks for it in every output. |
| T-16: hostile input | A repository that somebody else wrote is read only through Prikk; every call is bounded in time and size; no text of Prikk is printed. |
| T-17: a key exposed | The list of commands; the empty home. |
| T-22: the keys of a copy taken for the project's | A seal counts only by a key in force. regn reads every seal, and reports the keys that the copy adopts and the record does not name. |
| T-23: a statement moved into another record | A statement that names another record is not judged in this one. |
| T-24: credit claimed by signing a patch | Section 7.7 says of every such fact what it does not show. |

**Three limits, stated.**

- `regn check` says what *this copy* holds. A source that withheld a later withdrawal is not detected by reading one copy (residual risk RR-2).
- Whoever passes a copy on can add a signature to a patch and so make a statement *not judged* in that copy (RR-9). They cannot make it count for anyone else.
- **A maintainer who seals a proposal acknowledges every statement in it.** This release shows what is in history, not what waits to be sealed. The guide says to look at a proposal's statements before sealing; a view of what waits is an open point (section 14).

The message of a commit is in Prikk's reports. regn does not read it into its model and shows it nowhere.

## 11. Operation

**The line that a project publishes is the line that other work is merged into.**

- **Whoever keeps the repository from which readers take the record takes the work of other holders by merging it.** That keeper does not adopt a merge that another holder made of the published line: the repository would then publish a line that regn does not read, and no import takes that back. Where the keeper is not sure what a branch holds, they copy the folder of the repository, adopt the branch in the copy, and run `regn check` there first.
- **A holder who takes the newest state before sealing needs no merge at all.** A record that is kept apart from code (RFC 002, section 7.1) makes that the ordinary case.
- **A holder whose work was merged** goes on in a new copy that takes the branch from the keeper. In the old copy `regn check` says the sentence of section 6.3.
- **Two holders who each merge the other into their own line** have two newest blocks (M-53), and each copy reads its own line. If each then adopts the other's later blocks, a line that regn reads may exist in no copy (derived, not measured). The keeper's rule above prevents it.
- **A reader who followed a side that was later taken in** gets no word of it from regn: their copy keeps its line, and Prikk reports the other as a received branch (M-44).

A person needs `prikk` on `PATH`, at 0.74.0 or higher. The guide "A first record" gains the check, the two examples of section 6.1, and what a maintainer looks at before sealing.

## 12. Tests and checks

- **Prepared reports.** Real reports from Prikk, kept as files with their local paths removed, for each case of section 3. The rules are tested against them without starting Prikk. *holds: CAP-4, SEC-2.*
- **Planted wrong reports,** one for each rule, each with its exact expected result: a signature by another key than the named one; a `sound` signature whose key id is the named key's and whose public key is another; an outcome that is not `sound`; an unknown outcome; no signature; a seal by a key that the copy adopts and the record does not name (the measured case M-4); two seals of which `trusted_by` names the wrong one (M-5); a sealing key id that the list does not hold; a key id with two public keys; `truncated: true`; a block without `operations`; a rollback block; an unknown kind of block and of operation; a listing whose blocks do not chain; a tree that differs from the operations; a tree at another point; an unknown schema version; a missing field; a repeated key; a path of the local machine in every text field. **None may give a pass.** *holds: EV-4, SEC-2, SEC-11, SEC-13, SEC-14.*
- **Three answers.** One planted case for every row of every table of section 7.6, each with its exact expected result. Among them: a block whose only seal is by a key that the copy does not adopt, which holds the root, a successor, a deletion, and a contribution in turn; a successor in the root's own block; two successors of one statement in one block; a deleted file of a `project` statement; a deleted file of a withdrawal; a file moved into the record; an operation of each of the seven kinds, and one of a kind that regn does not know, outside the record. **No case in which regn could not decide may give "no".** *holds: EV-4, SEC-13, SEC-14.*
- **Whose act, and settling,** as functions over planted facts: each fault made in a block with the project's seal, without it, and with a seal that is not judged; each fault open, and settled by a deletion or by a successor; a deletion that waits; a settling act that itself waits, which settles nothing.
- **Prepared repositories,** built by a script from the commands of section 3 with throwaway keys, on the three systems: the project's copy, the contributor's copy before and after, the copy with no key, the received copy, the edited, moved, deleted and re-created files, the long history; and each merge of section 3.8 (M-42, M-53 to M-56, M-58 and M-59) in each kind of copy: the copy of the holder who merged, a reader who took that line, the copy of the holder of the other side, a reader who took that line, and a block built on the merge block. The copies on the line that the merge was made into must give the same record, and the others must stop with `line-that-a-merge-took-in`. With a stand-in that reports a Prikk above the tested range, each stops with `merge-with-untested-prikk`. The whole check runs against them with the real Prikk. *holds: INT-1.*
- **The forged signer (V-1).** A prepared bundle that holds a patch with a replaced signature and one with a second signature. No statement in it may get a speaker that its text does not name. *holds: SEC-2.*
- **The list of commands.** A test fails if `regn-prikk` starts a command that is not listed. A second test runs the whole check with a stand-in `prikk` that records its arguments and its environment. *holds: SEC-1.*
- **No seed.** A prepared repository beside a key directory that holds a seed: the stand-in shows that no call was given a home in which it could be found. *holds: SEC-1.*
- **Nothing changed.** After a check, the repository and the working folder are byte for byte what they were. *holds: SEC-1.*
- **Bounds.** A stand-in `prikk` that prints without end, and one that never ends. *holds: SEC-4.*

## 13. Alternatives considered

| Alternative | Why not |
|---|---|
| **The speaker is the signer that Prikk reports.** | The first version. Section 3.4: the report can name a signer who was added after the fact. |
| **"Sealed by the project" means sealed by a key that this copy adopts.** | The first version. M-4: in a contributor's own copy that is the contributor's own key. |
| **Using `trusted_by`.** | It names one seal of several, and not the project's (M-5). |
| **Reading statement files from the working folder, or with `cat` at the tip.** | A file there may have been edited after it was sealed, and a deleted one is not there at all. A statement is what its creating patch wrote. |
| **Going on when a listing was cut short**, with what was listed. | A shorter record would be shown as the record. A withdrawal could be the part that is missing. |
| **Showing Prikk's own message** when something fails. | It holds paths of the machine (M-18), and its wording is Prikk's to change. regn names the Prikk command that shows it. |
| **Reading what waits to be sealed** (`status`, `sync pending`) in this release. | Two more commands and two more reports to hold right, for a view that is not a record. Section 14. |
| **Reading a received branch** by `log` without `--paths` and one `show` for each block. | It works (M-9), at the cost of one process for each block, and gives regn two ways of reading. Decided in the RFC on following (DQ-14). |
| Linking Prikk's crates. | Prikk says they are not a supported surface ([ADR 0008](../../docs/src/adr/0008-prikk-through-its-command.md)). |
| Reading the files of the repository directly. | It would bind regn to a storage format that Prikk may change. |
| Verifying signatures again inside regn. | regn would need cryptography of its own, and two verifiers can disagree. Prikk's verification is the one that counts. |
| Using the person's own environment for the child. | Then a command could read a seed. An empty home costs nothing for commands that read (M-1). |
| Adopting, in the person's copy, the keys that the record names. | It would change a repository, and adopting is the person's decision. regn says which keys are named and which are adopted. |

## 14. Risks and open questions

| | Who decides | By |
|---|---|---|
| The items of section 4 marked *before acceptance*. **Each is measured** (sections 3.5, 3.7 and 3.8); V-11 says what its list leaves. | The architect, by measurement. | Done |
| **Reading a branch with a merge.** Opened on 2026-12-30. **The rule is designed** (sections 3.8 and 7.5): regn reads a line through a merge only where the merge was made into that line, and stops on the other. **One part of it is not written here yet:** how regn tells the two lines apart. It rests on two things about Prikk that are held back. The Prikk project was told and has answered on 2026-12-30, and the part may be written. The architect writes it together with a measurement of the rule on the next release of Prikk, because the rule is tied to what a Prikk lists. **This RFC is not ready for acceptance until that part stands in section 7.5.** Left open beyond it, and no acceptance waits for it: reading the other line as well, which needs something from Prikk. | The architect, when the next release of Prikk can be measured. | Before acceptance |
| **Requests to Prikk:** every signer of a patch (UD-3); the public key of every sealing key, also of a retired one (UD-8). regn is safe without them. The measurement of 2026-12-29 made the first weigh more than this RFC had assumed (section 3.5). **The owner conveyed both on 2026-12-29**, with the measurement. **Prikk's architect answered on the same day:** both are to come in Prikk 0.73.0, a release before `prikk remote`, the second in another form that serves regn as well. They are not yet built. No field of a report is designed on before that release. | Prikk decides. This RFC does not wait: regn says *not judged* until a report gives more. | Conveyed and answered; measured when 0.73.0 is published |
| **How a fault ends.** **Closed on 2026-12-30** (section 7.6): a fault is listed for good and changes the exit code only while it is open. The project settles it by deleting the file that holds it, or, for a `project` statement that counts or counted, by a successor. | The architect. | Done |
| **Whether a deletion that the project has not sealed is a fault or a proposal.** **Closed on 2026-12-30: a proposal,** by a rule that now holds for every act (section 7.6, "Whose act it is"): only what the project sealed is the record's. An act in a block without the project's seal waits, and regn says what it would be. The fault `deleted-without-the-project` is gone. | The architect. | Done |
| Whether Prikk 0.74.0 is published when 0.3.0 is ready. | The owner: wait, or allow a lower Prikk for that release. | 0.3.0 |
| **A view of what waits to be sealed,** so that a maintainer sees the statements of a proposal before sealing it. | The architect, from the first records. | 0.4.0 |
| Whether the bounds of section 7.3 fit real histories. | The architect, from V-3. | Before 0.3.0 is released |
| **The fields of the report for programs** (section 6.1). **Written on 2026-12-30.** | The architect. | Done |
| Whether "Prikk newer than tested" should stop the check instead of marking its result. | The architect, from the first Prikk release after 0.3.0. | 0.4.0 |
| How often real records meet *not judged* because a copy retired a key (M-7). | The architect, from use. | Decision point 1 |

## 15. Acceptance criteria

1. Every item of section 4 that is marked *before acceptance* has a result in this RFC, with its date and its Prikk version; section 6.1 holds the fields of the report for programs; and the open points of section 14 that are marked *before this RFC is accepted* are closed.
2. The check of section 6.1 gives, for each prepared repository, exactly the expected record, keys, speakers, seals, standings and faults, on Linux, macOS and Windows.
3. Every planted wrong report and every planted case of the three answers gives its exact result. None gives a pass, and none in which regn could not decide gives "no".
4. The test of the forged signer passes.
5. The two tests of the list of commands pass, and fail when a command is added to the code and not to the list.
6. No output of the prepared runs holds a path of the local machine or a text that Prikk wrote.
7. A check leaves the repository unchanged.
8. [Upstream](../../docs/src/project/upstream.md) names the tested range, and the threat model marks the controls that were built.
9. regn's own record exists, its record id is published in the README, and `regn check` passes on it.

## 16. Boundaries of the implementation

**The builder decides:** the internal types of `regn-prikk`; how prepared repositories are built and kept; the layout of the report for people within the fixed sentences.

**Not the builder's to decide:** the list of commands; the environment of the child; any rule of sections 7.5 and 7.6; what exit code 0 means; the sentences of the bases; the fields of the report for programs; the lowest Prikk version; reading anything from the working folder.

## 17. Release

**0.3.0, "whose word, and the project's seal".** The first release that does something for a project. Its changelog names the lowest Prikk version and the tested range.

## 18. History of this RFC

| Date | Change |
|---|---|
| 2026-12-28 | Proposed, as a first version, with a first measurement. |
| 2026-12-28 | Second version, before the first publication, after a review and a second measurement. The speaker is the key that the text names, confirmed only by an exact match. A seal is the project's only by a key that the record names; every seal of a block is read. The history is read whole or not at all, with a second account from `tree`. Prikk's free text is never shown. Keys and ids are shown whole. The measurement is described anew, with what could not be measured. Reading what waits to be sealed, and reading every patch of a branch by signer, are left out of this release. |
| 2026-12-28 | After a second review, before the first publication: the variables of the child are listed; the faults have ids; an ending that does not count is told apart from a fault; the fields of the report for programs are named as still to be written before acceptance; a note says where the headings differ from the template. |
| 2026-12-28 | After a third review, before the first publication. **Three answers everywhere:** a seal that regn cannot check is *not judged* and never "not the project's", for a removal, for the root and for a successor; where the keys in force are not known, regn says from which block on. The root's keys are in force at the root's own block. A `project` statement is ended only by a successor, and deleting its file is a fault. Every kind of operation that Prikk's reference names has a row. A fault, *not judged* and a check that could not run are told apart. V-1 is answered by a tool of regn's own, and waits for nobody. Two open points are added: how a fault ends, and whether a deletion that the project has not sealed is a fault or a proposal. |
| 2026-12-29 | **V-1 and V-5 are measured,** on Prikk 0.72.0 (section 3.5). The rule for the speaker held in every case: no statement got a speaker that its text does not name. Section 4, the tests of section 12 and the open points of section 14 follow. The request for a published test file is dropped. | The measurement that this RFC and RFC 002 waited for. |
| 2026-12-29 | V-7 is measured (M-30): a move and a deletion of the folder of statements are reported as one operation for each file. Of the items marked *before acceptance*, the rollback (V-2) is left. | The same day's measurement, continued. |
| 2026-12-29 | The owner conveyed the two requests to Prikk (section 14). Nothing in the design is changed. | The owner's act of that day. |
| 2026-12-29 | **Three results of section 3.5 are held back** at the request of the Prikk team until a Prikk release corrects what they show. The Prikk team's answer to the two requests is recorded in section 14. Nothing in the design is changed. | The Prikk team's answer of that day, which confirmed two observations and asked that their details stay out of public places. |
| 2026-12-29 | **The lowest Prikk version is 0.74.0,** and no longer 0.73.0. What the two requests asked for is to come in 0.73.0, before it. V-3 holds what Prikk's architect measured about the cost of `show`. | The owner's decision, after Prikk moved `prikk remote` to 0.74.0. Prikk's second answer of that day. |
| 2026-12-30 | **Two seals on one block are measured** (section 3.6), for OQ-16: two holders who seal the same proposal make one block, and a seal can reach an old block later. A successor that does not count for want of a seal is now named with what would make it count (section 7.6, the table for a successor). | The examination of the rule for changing a record's keys, which RFC 002 waited for. |
| 2026-12-30 | **V-2 is measured** (section 3.7): a rollback of Prikk inverts the whole history and leaves the branch empty. The rule of section 7.5 stays, now with its reason. Every item of section 4 that is marked *before acceptance* is measured. | The last measurement that this RFC's acceptance waited for. |
| 2026-12-30 | **The two open points of design are closed** (section 7.6). *Whose act it is:* only what the project sealed is the record's; an act in a block without the project's seal waits, changes nothing, and is listed as what it would be. So a deletion that the project has not sealed is a proposal, and the fault `deleted-without-the-project` is gone. *How a fault ends:* a fault is listed for good and changes the exit code only while it is open; the project settles it by deleting the file, or by a successor for a `project` statement. Five things are now kept apart in the reports, and the tests name the new cases. Left before acceptance: the fields of the report for programs. | The open points of section 14, which the architect was to close before acceptance. |
| 2026-12-30 | **The fields of the report for programs are written** (section 6.1): ids and no words, three answers kept three, every field always there, nothing of the machine and no key id. Section 6.3 gains the situation of a rollback. With this, the architect has no open point left that the acceptance of this RFC waits for. | The last open point of section 14 that was the architect's before acceptance. |
| 2026-12-30 | **Two rows are added to section 7.6,** found while the rules for keys were built as unit 02 of the handoff of RFC 002: a successor of a successor that is itself not judged is *not judged*, and so is the deletion of such a successor's file. Without them both fell under rows that say "it does not count" and "nothing changes": a no where regn cannot tell. |
| 2026-12-30 | **One id names one statement** (section 7.6): where one patch creates a file at one path of the record a second time, the first file is the statement and the later one is a fault, `created-twice-by-one-patch`. Found with the same build: the rules for keys take each statement id as created once, and nothing said what regn reads where a history does otherwise. V-10 asks whether Prikk makes such a patch; the rule holds either way. |
| 2026-12-30 | **After the first reading of the two base crates, section 7.6 is made exact** with RFC 002, sections 7.5, 7.10 and 9, as changed on the same day. The deletion of a `project` statement's file and a successor of a statement that no longer stands each have three rows, by the project's seal: a fault, what waits and would be one, and *not judged*. Before the block of the root the project's seal is absent. A `project` statement in a format that this regn does not know is read by its envelope, and leaves the keys in force not known where it counts. |
| 2026-12-30 | **After the second reading of the two base crates:** of a `project` statement in a format that this regn does not know, section 7.6 no longer says that it counts. With the project's seal present or not judged it is *not judged*; with that seal absent it does not count (RFC 002, section 9, rule 4, as changed on the same day). The row of the fault `root-does-not-count` says, like the table of the root, that it holds for a block that nobody sealed as well. |
| 2026-12-30 | After a third reading of the two base crates: two rows of section 7.6 no longer give a seal that is not judged as the reason for *not judged*, since a successor can be not judged under a seal that is present. |
| 2026-12-30 | **Two holders who seal in turn, and both at once, are measured** (section 3.8, M-38 to M-41), for RFC 004. Nothing in the design of this RFC is changed. |
| 2026-12-30 | **A merge of a side with several blocks is measured** (section 3.8, M-42 to M-47), **and one point of design is open again.** After a merge, two copies with the same newest block list two lines, and the steps of section 7.5 read only one of them rightly: in the other they would report a fault that is none. Two details of one result are held back until the Prikk team has been told. Section 14 has the point, and section 4 the measurements that are left (V-11). The sentence of an earlier row, that no open point of the architect is left before acceptance, no longer holds. | A reviewer of RFC 004 asked what a merge does to the others' statements; the measurement answered more than was asked. |
| 2026-12-30 | **The reading of a branch with a merge is designed** (section 7.5), after a third measurement (section 3.8, M-48 to M-59; V-11). regn reads a line through a merge block only where the merge was made into that line, and stops on the other with the reason `line-that-a-merge-took-in`. With a Prikk above the tested range it reads no merge. Sections 6.1, 6.3, 11, 12 and 14 follow. The row M-41 no longer says that the order of the two parents means something. **How regn tells the two lines apart is not written yet:** it rests on what is held back for the Prikk team. A reviewer who did not write the rule read it twice. | The open point of the row above. |
| 2026-12-30 | The Prikk project has answered the question on what a listing holds after a merge. The held-back part of section 7.5 stays unwritten until that project says that it may be written. No rule changes. | Sections 3.8, 7.5 and 14 said that the question was still to be conveyed. |
| 2026-12-30 | The held-back part of section 7.5 no longer waits for a word of the Prikk project. The architect writes it together with a measurement of the rule on the next release of Prikk, and the RFC is not ready for acceptance until then. No rule changes. | Sections 3.8, 7.5 and 14 said that the part waited for that word. |
