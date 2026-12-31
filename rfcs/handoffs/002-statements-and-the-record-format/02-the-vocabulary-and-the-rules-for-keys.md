# Unit 002/02 — The vocabulary, and the rules for keys

| | |
|---|---|
| **RFC** | [RFC 002](../../accepted/002-statements-and-the-record-format.md), sections 7.3 (the characters that no string may hold), 7.4 to 7.10 and 7.12; section 12, "The rules for keys". |
| **Requirements** | CAP-1, CAP-2, EV-5, EV-11, SEC-12, SEC-13. |
| **Depends on** | Nothing. |

## Purpose

The crate `regn-model`: the words of the format as types that cannot hold what the format refuses, and the rules K-1 to K-6 as functions that take what a reader of history will know and say what the rules say.

## Background

- **A type that cannot hold a wrong value is the first check.** A public key that was built is 32 bytes. A period that was built has a month from 01 to 12 and does not end before it begins. Units 03 and 04 then cannot write or accept what the format refuses, whatever else they get wrong.
- **The rules for keys are built before anything can feed them.** 0.2.0 reads no history. The functions are tested here over prepared sequences, and RFC 003 feeds them from Prikk's reports. So their input is described by what a reader will know of a block, and names nothing of Prikk.
- **Three answers stay three.** Where the rules cannot tell, the answer is *not judged*. No function of this unit gives a yes or a no where the RFC gives three answers.
- RFC 003, section 7.6, reads these rules along a history. It is proposed. Its tables are the ones below; if they change before RFC 003 is accepted, this unit follows through a change of this handoff.

## Change scope

Created: `crates/regn-model/` with its manifest, `src/lib.rs` and the modules that the builder chooses, each with its `tests.rs`. Changed: the workspace's `members`; one planted fault under `tools/fixtures/lint/`, and its name in the list of cases of `tools/gate.py`; the planted faults of the gate `layers` that had a crate of their own under the name of this one.

## Not in scope

Reading or writing a file or JSON. Bases, standing and speakers: RFC 003. A block id as a type, an actor, a binding, an acceptance. Any text that a person reads, apart from the documentation of the crate.

## What to build

**The types.** Each is built only through a function that checks it, and each gives back exactly the text that it was built from.

| Type | Holds | Built from |
|---|---|---|
| A public key | 32 bytes. Compared as bytes. | 64 lower-case hexadecimal digits. |
| A patch id | 32 bytes. | 64 lower-case hexadecimal digits. |
| A statement id | A patch id, and a file's name without `.json`. | The patch id, a `/`, and a name of `[a-z0-9-]{1,64}`. |
| A record id | A statement id, as a type of its own: a statement id is never taken for a record id by mistake. | As a statement id. |
| A name, an about | A text of 1 to 128 bytes, and of 1 to 512 bytes, that holds no character of the list of section 7.3. Where a text is refused, the answer says which of three it is: a character of the list, an empty text, or a text beyond its bound. A character of the list is named first, because nobody can see it. | A text. |
| A link | `https://` and at least one character more, at most 512 bytes, characters U+0021 to U+007E only. | A text. |
| A kind of work | A word of lower-case ASCII letters, digits and `-`, 1 to 32 bytes. It says whether it is one of the fourteen of the core list of `regn-statement-v0`. | A text. |
| A period | `YYYY`, `YYYY-MM` or `YYYY-MM/YYYY-MM`, digits only, a month from 01 to 12, the end not before the beginning. | A text. |
| A subject | The speaker; a public key; or unnamed. A subject says whether it is a given speaker's own key given as a key, and a contribution says it of itself; the format refuses that (RFC 002, section 7.6; added on 2026-12-31). The type can hold it, so that a reader can name it; the reader refuses it and the writer does not write it. | |
| A pointer | A patch id, or a link. | |
| The maintainers | 1 to 8 public keys, none twice, in the order given. | |
| The links of a `project` statement, the evidence of a contribution | At most 4 links, and at most 16 pointers, in the order given. There may be none. | |
| The name of a format | `regn-statement-v` and one digit or more. | A text. |
| A statement | One of: a project statement, as a root or as a successor that names its record and the statement that it replaces; a contribution; a withdrawal. Each with the keys of its kind (sections 7.5, 7.6 and 7.10), and no other. | Its parts. |
| An envelope | What is read of a file in a format that this regn does not know: the format's name, the kind as a text, and the record, the speaker, `replaces` and `of`, each where the file has it. The kind holds no character of the list of section 7.3. The four others are set by their names, so that `replaces` and `of` cannot change places. An envelope of the kind `project` says its shape through one function: a root without `record` and `replaces`, a successor with both, and no shape with one of the two. No caller writes that rule a second time. | |

**The characters that no string may hold** are one function of this crate, with the four rows of section 7.3 and nothing else. A name and an about refuse them when they are built. Unit 03 gives the same function to the reader. The list of characters that *show nothing* is not this one, and is not built here (unit 04).

**The rules for keys.** One function, or a few, with no input and no output of their own.

*What goes in:* the record id, and the blocks of one history in their order. For each block:

- the public keys whose seal on the block is in order, and whether the block carries a seal that could not be judged;
- in the order of its patches: each `project` statement that a patch created, with its statement id and its content; each statement of the kind `project` that a patch created in a format that this regn does not know, with its statement id and what its envelope says of its shape, a root or a successor with its record and the statement that it replaces; and each deletion of the file of a `project` statement, by that statement's id.

The blocks are given **from the oldest to the newest**. The function cannot tell another order from a history, and its documentation says which it needs.

A `project` statement that names another record, and a root whose id is not this record id, change nothing. **The root** is the first statement that an act creates under the record id, where that statement has the shape of a root. The rules take each statement id as created once: where an id is given as created a second time, the second act changes nothing.

*What comes out:*

| For | The answer |
|---|---|
| Each block: the keys in force | None, before the block of the root. At the block of the root: the keys that the root names. At every later block: the keys named by the `project` statement that stood when that block began (K-3). **Not known**, from the block after a successor that is not judged, to the end. |
| Each block: the project's seal | **Present**, with the key, where a key whose seal is in order is in force at this block (K-4); of several such keys, the first in the order in which the seals were given. **Not judged**, where none is, a key is in force, and the block carries a seal that could not be judged; and where the keys in force are not known. **Absent** otherwise: so before the block of the root, where no key is in force, the project's seal is absent whatever the block carries. |
| The root | It **counts** where the project's seal on its block is present (K-1). It **does not count** where that seal is absent. **Not judged** where it is not judged. |
| A successor that replaces the `project` statement that stands | It **counts** where the project's seal on its block is present (K-2): it stands from its own patch on, and its keys are in force from the next block. A **proposal**, which does not count and is no fault, where that seal is absent (K-5). **Not judged** where it is not judged. After a successor that is not judged, the statement that stands is the last one that is known to stand. |
| A successor that replaces the last `project` statement that is known to stand, after a successor that is not judged | **Not judged**, whatever the seal: which statement stands is not known. This holds within the block of that successor as well, where the project's seal may be present. |
| A successor that replaces a successor which is not judged | **Not judged.** The earlier one may stand, so this one may count as well. |
| A successor that replaces a `project` statement of this record which no longer stands | It does not count. With the project's seal present: the fault `replaces-what-does-not-stand` (K-5). With that seal absent: no fault, and what **would be** that fault if the project sealed the block. With that seal not judged: whether the record has the fault is **not judged**. |
| A successor that replaces anything else | It does not count, and it is no fault by these rules. |
| A deletion of the file of a `project` statement that counts or counted | Nothing ends (K-6). With the project's seal on the block of the deletion present: the fault `project-statement-deleted`. With that seal absent: no fault, and what **would be** that fault if the project sealed the block. With that seal not judged: whether the record has the fault is **not judged**. |
| A successor of this record in a format that this regn does not know | The rules cannot tell whether it counts (RFC 002, section 9, rule 4). With the project's seal on its block present or not judged: **not judged**, whatever it replaces. It is then a successor that is not judged, with everything that follows from one in this table. With that seal absent: it **does not count**, and the answer says that, and that its format is not known; what it would be with the project's seal, the rules cannot tell. It is never a fault. |
| A root in a format that this regn does not know, under the record id | The answer says so, with the root's block, and holds nothing else: this regn cannot read the keys of that record. |
| A deletion of the file of a successor that is not judged | **Not judged.** |
| A deletion of the file of a `project` statement that never counted | Nothing. |

Where the root does not count, or is not judged, the answer says so, with the root's block, and holds nothing else: nothing of such a record is judged. Where the history holds no root of this record, the answer says that, and holds nothing else.

**Every answer of an act carries the id of its statement,** and the whole answer says which `project` statement stands at the end, or that this is not known and which one was the last that was known to stand. A caller derives nothing a second time.

**No answer that says "a fault" needs a second look.** A fault of the record, what would be a fault, and a fault that is not judged are three answers with three names.

**One case is not looked at further.** Of two successors of the statement that stands, in one block whose seal is not judged, the second can count in no reading. It is *not judged* like the first: the answer errs to the side that says less.

**Two rows were added while the unit was built,** and the sentence above was made exact. As first written, the table sent a successor of a successor that is not judged to the row "anything else", and the deletion of such a successor's file to "never counted". Both would have been a no where the rules cannot tell, which RFC 002, section 7.5, does not allow. RFC 003, section 7.6, has the same two rows since.

**After the first reading by a reviewer who did not build the crate,** the table changed again, this time before the code: the row of a successor of a statement that no longer stands and the row of a deletion each have three answers, by the project's seal (RFC 002, sections 7.5 and 7.10, as made exact on the same day); the project's seal before the root is absent; a `project` statement in a format that this regn does not know has its rows; the answer carries ids and what stands; the order of the blocks is said.

**After the second reading,** the row of a successor in a format that is not known says less, as RFC 002, section 9, rule 4, does since the same day: the rules never say of such a statement that it counts. A row is new for what follows inside its block. The envelope says its shape.

## Boundaries

`regn-model` depends on no crate of regn and on no other crate. It has no input and no output: no file, no process, no environment, no clock.

## Tests

| What | Holds | Shown to fail by |
|---|---|---|
| Each type: a value at each end of each bound, and one beyond it; each shape that the RFC names, and one that it does not. A public key in upper case, of 63 and of 65 digits; two keys are the same exactly when their 32 bytes are (EV-5). A period with month 00 and 13, and one that ends before it begins. A link with a space, and `https://` alone. | CAP-1 | a bound moved by one |
| A name and an about with one character from each row of the list, and with a character next to each end of each range, which is accepted. The joiners U+200C and U+200D are accepted. | SEC-4 | a row left out of the list |
| The fourteen words of the core list are core. Another well-formed word is kept and is not core. | CAP-2 | |
| **The prepared sequences of section 12**, each with every answer of the table above: a root that no named key sealed; a contribution's block that is the root's own; a successor sealed by a key that is not in force; a successor sealed only by the key that it introduces; two successors of one statement, in two blocks and in one block; a seal by a key that was in force earlier and is no more; the file of the `project` statement that stands, deleted; a block whose seal is not judged, with a successor in it, and with none. After the successor that is not judged: a successor of it, a successor of the statement that is known to stand, and the deletion of its file. A successor of a statement that no longer stands, and a deletion, each under each of the three seals. A successor in a format that this regn does not know, under each of the three seals, replacing the statement that stands and replacing another; after it in the same block, a successor that this regn can read, of it and of the old statement, and a fault that holds in every reading, which stays a fault. A root in a format that this regn does not know. The shape that an envelope says. | SEC-13 | each row of the table turned into its neighbour |
| A successor that names another record; a second root; a successor before the block of the root; a history without the root; an id that is created a second time. | SEC-12 | |
| A planted fault for the gate `lint`: a public item of a library without documentation. | | the gate's own proof |

## Documentation

A doc line at the top of every file and on every public item: this crate is where a later builder learns the vocabulary. The documentation of each rule names its rule, `K-1` to `K-6`. `docs/src/project/development.md` names the crate and the new planted fault.

## Compatibility

Nothing uses the crate yet. The types are the vocabulary of `regn-statement-v0`; a later format adds types and does not change these.

## Security and privacy

- T-22, T-25: the rules for keys are in one place, and each row has a test that can fail.
- T-2: nothing here makes a speaker. A speaker is a public key that a text names, and that is all this crate knows of it.
- No type holds a name of a person.

## Not allowed

- A public field or a second way to build a type that goes around its check.
- A yes or a no where the table gives *not judged*.
- A type or a comparison for a key id, or a shortened form of any id.
- Taking the fault ids, or any word of the tables, from anywhere but the RFC.

## Known risks

- The rules read simply, and their cases at the edges do not: two successors in one block, a seal that is not judged in the middle of a history. The table above is the reading; a case that it does not decide is a question (section 4 of the handoff), not a choice.

## Acceptance criteria

1. The gates `fmt`, `lint`, `test`, `msrv`, `doc`, `deps`, `layers` and `proof` pass, with the new planted fault.
2. Every row of the two tables of *What to build* has a test.
3. Every prepared sequence of section 12 of the RFC is a test, with every answer written out.
4. The crate has no dependency and no `allow` outside its test files.
5. Acceptance criterion 5 of the RFC is met.

## Evidence to bring back

The gates that were run, with the commit and their results; for each prepared sequence, the answers that the test expects, as a list that a reader can check against the RFC; the runs in which each named fault made its test fail.
