# Unit 002/03 — Reading a record: the strict form, the fields, and the set of prepared files

| | |
|---|---|
| **RFC** | [RFC 002](../../accepted/002-statements-and-the-record-format.md), sections 7.1 to 7.4, 7.11, 7.12 and 9; section 12, "The set of prepared files", "The envelope", "No panic" and "Not a plain file". |
| **Requirements** | CAP-4, SEC-4, OPS-5, PRV-7. |
| **Depends on** | 002/01, 002/02. |

## Purpose

The reading half of the crate `regn-record`: it reads the entries under `.regn/` of a working copy and gives, for each, a statement, an envelope, exactly one refusal, or the word that it could not be read. With it comes the set of prepared files that defines the format.

## Background

- **A file gets one refusal: the first in the RFC's order** (section 7.11). The order has three steps, and this unit is built along them: the entry and its bytes; the strict form; the fields.
- **The strict form is a set of options, not a second reader.** Unit 01's reader is told what the strict form allows; this unit holds those options and turns the reader's kinds of error into refusal ids.
- **The set of prepared files is half of the definition.** Where the set and the RFC differ, that is a finding, and neither is bent to the other without a question.
- **The gate `repo` reads the prepared files as it reads any file.** It refuses a tracked file that is not UTF-8, that begins with a byte order mark, or that holds a NUL. And a file with a character that changes the direction of text shows a reviewer something other than it holds. So those prepared files are kept in a written form, and a test turns them into bytes.

## Change scope

Created: `crates/regn-record/` with its manifest, `src/lib.rs`, the modules that the builder chooses with their `tests.rs`, tests under `crates/regn-record/tests/`, and the set of prepared files in a folder of that crate. Changed: the root manifest, in two places: the workspace's `members`, and entries under `[workspace.dependencies]` for `regn-json` and `regn-model`, each by its path. This crate takes both with `workspace = true`.

## Not in scope

Writing a file: unit 04. The commands and every sentence that a person reads on a screen: units 04 and 05. The rules R-3 to R-5, and anything that needs history: RFC 003.

## What to build

**Step 1: the entry and its bytes.** A function takes the root of a working copy and reads what is at and under `.regn`.

- **It finds `.regn`, `statements` and the entries under `statements/` by listing the folder that holds them, and compares names byte for byte** (section 7.1). It never asks the file system whether a path exists: on a file system that does not tell upper case from lower case, that finds `.regn/Statements`. Unit 04 looks at the folder through the same code.
- It asks what each entry is without following a link, and opens only a plain file. The table of section 7.1 gives the refusal of every other entry. It reads no entry of a folder that it refuses.
- **What it cannot read, it gives as *not read*:** a folder that cannot be listed in full, of which it then gives no entry; a file that cannot be opened or read; an entry that cannot be looked at, or that is gone when the function looks. An entry that cannot be looked at is *not read* whatever the listing said of its kind. **The function also says whether it knows every statement file:** it does exactly where no entry is *not read*. One plain file that could not be read is enough for it not to know. Unit 05 needs that to say "none" only where it is true. That is no refusal and has no refusal id (section 7.1). It carries no text of the system: such a text differs between machines, and came from outside.
- It reads at most 16,385 bytes of a file. More than 16,384 is `too-large`. Then `not-utf-8`. Then `byte-order-mark`.
- It gives the entries in the order of their paths, compared as bytes. A path is given from the root of the working copy, with `/` between its parts.
- **Where it has no entry to give, it says so in a way that the caller cannot take for an empty success:** no `.regn`, an empty `.regn`, or nothing under it but an empty `statements/`. A refused entry is an entry. Where `.regn` is a link, the function gives that one refusal, and not "nothing" (section 6.3).

A second function takes a file's name and its bytes and does steps 1 to 3 for that one file. The prepared set is tested through it.

**Step 2: the strict form.** The reader of unit 01, with: the whole text an object; only text values; only the two escapes; keys of regn's shape; the function of unit 02 for the characters that no string may hold; 8 levels, 64 members, 1,024 bytes.

| The reader's kind of error | Refusal id |
|---|---|
| the whole text is not an object | `not-an-object` |
| text after the end | `text-after-the-end` |
| a value that is not allowed | `not-a-text-value` |
| a key twice | `duplicate-key` |
| a key of another shape | `bad-key` |
| an escape that is not allowed | `bad-escape` |
| a character that no string may hold | `hidden-character` |
| too deep, too many, too long | `too-deep`, `too-many`, `too-long` |
| a fault of the syntax | `not-json` |

A refusal of this step carries the line and the column of the reader's error.

**Step 3: the fields,** in the order of the table of refusals in section 7.11, with its rule that the narrower id wins.

- The rows marked *every file* are checked whatever the format is: `bad-format`, `unknown-kind` for a `kind` that is absent or no text, `bad-statement-id`, and `bad-public-key` for `speaker`.
- A file in a format that this regn does not know, whose envelope is in order, is no refusal. It is given as an envelope, with the format's name (section 9).
- A file in `regn-statement-v0` is held to every other row, and is given as a statement of unit 02.
- A refusal of this step carries the place that the table of places in section 7.11 gives it. Where one row is broken at several places, it is the first of them in the text.
- Inside a subject or a pointer, the keys are those that section 7.11 says the object defines. An object whose `is` names no form defines none.
- **A key is unknown only in an object that the format defines** (section 7.11): the file, and a subject or a pointer of a known form. A value of the wrong type has the id of its field, at the value, and no key inside it is noted as unknown. `names-what-prikk-knows` is still looked for at any depth.
- A contribution whose subject is the speaker's own key is `bad-subject` (section 7.6), also where a later row is broken too: `bad-subject` stands before `bad-work`. `Subject::is_given_as_the_key_of` of unit 02 says whether it is, from the subject and the speaker alone, so that the rule stands in one place.
- A file in a format that this regn does not know may lack any key of the envelope but `format` and `kind` (section 7.11).

**The refusal ids** are one closed type of this crate: those of sections 7.1 and 7.2, of the table of section 7.3, and of the table of section 7.11. Each gives its id as the RFC spells it. No other text of a refusal is built here.

**The set of prepared files.** One folder for each format. In it: files that must be accepted, with the kind of statement that each must be read as; and files that must be refused, each with the one refusal id that it must get. How the set is laid out on disk is the builder's choice, within this:

- the id that a file must get is written beside it, with its line and its column, or with the word that its refusal has no place; none of the three is taken from the code under test;
- a file whose bytes the gate `repo` does not hold, and a file with a character of the list of section 7.3, is kept in a written form that names its bytes, and a test makes the bytes;
- an entry that is no file at all (a link, a socket, a folder) is made by a test, in a temporary folder;
- the two files of section 6.1 of the RFC are in the set, as they stand there;
- the set holds, for a made-up format `regn-statement-v999`, files with keys that this regn does not know: a withdrawal, a statement that replaces another, one whose envelope is out of order, and one that has `format` and `kind` and no other key, which is read as an envelope.

## Boundaries

`regn-record` depends on `regn-json` and `regn-model`, and on nothing else. It starts no process and reads no environment. It reads below the root that it is given, and nowhere else.

## Tests

| What | Holds | Shown to fail by |
|---|---|---|
| Every file of the set that must be accepted is accepted, as the kind that is written beside it; every file that must be refused gets exactly its id. | CAP-4 | one file's id changed to its neighbour |
| **Every refusal id has at least one file or made entry that must get it.** The test fails for an id without one, and for a file of the set that no test reads. | CAP-4, SEC-4 | one file taken out of the set |
| **The order decides.** For each pair of rows that one file can break together, a file that breaks both and must get the earlier. At least: too large and not UTF-8; a number in a field, which is `not-a-text-value` and never that field's refusal; a text of 2,000 bytes in `about`, which is `too-long`; a public key of the wrong form inside a subject, and a link of the wrong form inside a pointer, each with the narrower id; a bad `speaker` in a file that also lacks a key; a key that nothing defines in a file that also has a bad period; a `public_key` in a subject of the form `speaker`, which is `unknown-key` whatever its value; a subject with an `is` that names no form and with a further key, which is `bad-subject`; `evidence` written as one pointer without its brackets, which is `bad-evidence` at the value; an object at the place of `name`, of a link and of a `patch_id`, each with the id of its field; and an object at the place of `name` that holds a key `id`, which is `names-what-prikk-knows`. | SEC-4 | two rows of the order swapped |
| **The places.** For each row of the table of places in section 7.11, a file whose refusal must carry the line and the column that are written beside it; and a file that breaks one row at two places, which is named at the first. | INT-6 | a place moved from a key to its value |
| **The speaker's own key as a subject** is `bad-subject`, at the value of `public_key`; another key there is accepted. | CAP-4 | the comparison left out |
| **Too long through an escape.** A string whose 1,025th byte comes from an escape is refused as `too-long` at the last character of that escape: until there it could still be `bad-escape` (RFC 002, section 7.11, step 2). | SEC-4 | the place moved to the `\` |
| **An empty list.** `"links": []` is `bad-links`, and `"evidence": []` is `bad-evidence`: a statement without links or without evidence has no such key. | CAP-4 | an empty list accepted |
| The envelope: the files of `regn-statement-v999` are given as envelopes; the withdrawal names the statement that it ends, and the replacement the statement that it replaces. One with a bad `speaker` is refused. | OPS-5, PRV-7 | the envelope read only for a known format |
| The reader does not ask for the writer's layout: an accepted file with other white space, and with its keys in another order, is accepted and means the same. | CAP-4 | |
| A link, a socket and a folder at the place of a statement file; a link at the place of `.regn` and of `statements`; a plain file at each of those two places; a folder and a file directly under `.regn/`. Each gets the refusal of section 7.1, and nothing behind a link is read: the link leads to a file that a test would see opened. | SEC-4 | the link followed |
| A file of exactly 16,384 bytes is read; one of 16,385 is `too-large`; one far larger is refused after 16,385 bytes were read. | SEC-4 | the whole file read first |
| **Nothing to give:** no `.regn`, an empty `.regn`, an empty `statements`. Each is told apart from a record whose files all follow the form. | CAP-4 | |
| **A refused entry and no statement file** is not "nothing": `.regn` is a link; `statements` is a plain file; an empty `statements` beside `.regn/notes`; a `statements` that holds only a link. Each gives its one refusal. | CAP-4, SEC-4 | the refusals dropped where no file is there |
| **What cannot be read.** A statement file without the right to read it; a `statements` without the right to list it, of which no entry is given; a `statements` that may be listed and not entered, which gives one *not read* for each entry. Each is *not read*, never a refusal, never "nothing", and the function says that it does not know every statement file. | SEC-4 | the error taken for an empty folder |
| **Upper and lower case.** `.regn/Statements`, made under that name: a stray entry, and there is no `statements`. | SEC-4 | |
| **No panic.** The second function, over the accepted files cut off at every length and changed at random places: a statement, an envelope or a refusal, and never a panic. | SEC-4 | |

The tests of links and sockets run where the system can make them; where it cannot, the test says that it did not run, and the review request names it. That holds for every test that is built for some systems only: on each other system a test of the same file says that it did not run. So does the test of what cannot be read, where it runs with rights that read everything.

**A socket stands for every entry that is neither a file, a folder nor a link.** The standard library makes one without a dependency and without starting a program (`UnixListener::bind`); it makes no named pipe in the lowest Rust version. A reader that opened before it asked would get an error from a socket and a refusal from this function, so the test tells the two apart. The path of a socket has a short bound, about a hundred bytes: bind it under a short path and move it to its place.

**The test of upper and lower case can fail only on a file system that ignores case.** On Linux a reader that asks for the path passes it too. CI runs it on macOS and on Windows; the review reads the code for it, and the review request says on which systems the test ran.

## Documentation

A doc line at the top of every file and on every public item. A note in the folder of the set says how to add a file to it. `docs/src/project/development.md` names the crate and the set.

## Compatibility

The set of `regn-statement-v0` is kept for as long as that format is read (section 9, rule 6). A later format gets a folder of its own beside it.

## Security and privacy

- T-16: bounded reading; nothing but a plain file is opened; the strict reader refuses and never repairs.
- T-23: `record` is read from the envelope of every file, whatever its format.
- A refusal never holds a piece of the file's text: its id, the path and a place.
- Between asking what an entry is and opening it, the entry can be exchanged by whoever can write to the working copy. The working copy is the person's own; the security review of the release states this limit.

## Not allowed

- Following a link, or opening an entry to find out what it is.
- Reading a whole file before its size is known to be within the bound.
- A refusal id that the RFC does not name, or one id for two of its rows.
- Repairing: trimming white space inside a value, accepting upper case in a key or an id, skipping a key that is not known.
- Taking the expected id of a prepared file from the reader that is under test.

## Known risks

- What a link is differs between systems, and Windows has kinds of its own. The tests on Windows show what is refused there; what cannot be made in CI is named in the review request, not assumed.
- The order of the fields is long, and two readers of it can differ in a case that no file pins. Such a case is a question, and its answer becomes a file of the set.
- The number of entries under `statements/` has no bound (section 7.1). The function keeps little of each, and the security review of the release names it.

## Acceptance criteria

1. The gates `fmt`, `lint`, `test`, `msrv`, `doc`, `deps`, `layers` and `repo` pass, with the set tracked.
2. Acceptance criteria 1, 2 and 6 of the RFC are met.
3. Every refusal id of the RFC is in the closed type, with its exact spelling, and has a file or a made entry.
4. Each test of the table was seen to fail where the table names how.
5. The crate has no dependency beyond the two crates of regn, and no `allow` outside its test files.

## Evidence to bring back

The gates that were run, with the commit and their results; the list of refusal ids with the number of files for each; the list of pairs of the order that a file pins; which tests of links, of sockets, of rights and of case ran on which system; the runs in which each named fault made its test fail.
