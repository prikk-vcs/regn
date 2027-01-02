# The record format

**This release checks the form of files. It checks nothing about who signed or sealed them.**

This page says what regn does with a statement file, from 0.2.0 on: where regn looks, what it accepts, why it refuses, and what it prints. It is written from the program and from the set of files that the tests read. The design, with its reasons, is RFC 002, "Statements and the record format", and the section of it that a part of this page describes is named there.

- [The format `regn-statement-v0`](#the-format-regn-statement-v0)
- [Where a record is](#where-a-record-is)
- [The name of a file](#the-name-of-a-file)
- [The strict form](#the-strict-form)
- [The envelope](#the-envelope)
- [The kinds of statement](#the-kinds-of-statement)
- [Identifiers](#identifiers)
- [How a statement ends](#how-a-statement-ends)
- [A format that regn does not know](#a-format-that-regn-does-not-know)
- [Every refusal id](#every-refusal-id)
- [Which refusal a file gets](#which-refusal-a-file-gets)
- [What the check prints](#what-the-check-prints)

The words on this page are those of the [glossary](glossary.md). The [kinds of work](kinds-of-work.md) have a page of their own.

## The format `regn-statement-v0`

A statement file names its format in the key `format`. `regn-statement-v0` is the first format, **and it is a trial: a later format, `regn-statement-v1`, is to take its place** with what the first records teach. When it does is a decision of the regn project, and it is not made yet. Like every format it is never added to after its release: a new key, a new kind of statement or a changed meaning is a new format. A statement that was signed is never rewritten. regn reads `v0` for as long as any record that the regn project knows of holds it. **How long beyond that is not promised yet.**

## Where a record is

**The statements of a record are kept in the folder `.regn/statements/` at the root of one branch of a Prikk repository.** A statement file is a plain file directly under that folder. The rule is the same for a project that keeps its source in that repository and for one that keeps its source elsewhere, which has a repository that holds `.regn/` and nothing more.

**Keep the history of a record apart from the history of code.** A record that shares a branch with source shares its fate: a rollback of Prikk empties the whole branch, a long history of code is read in full for every check, and a repository that adopts keys for the sake of its source can come to hold a change of keys that no key of the record sealed. **A repository that adopts the keys of its record, and no others, never holds a change of keys that the project did not seal.** This matters because a seal can come later: a change of keys that no key in force sealed is a proposal, and it counts from the next block on if a key that was in force at its block seals that block afterwards (RFC 002, section 7.5). The format does not ask for a repository of its own. It is the project's choice.

**regn takes the folder in which it is run as the root of the working copy, and this release cannot check that it is:** it reads no history, and it looks in no folder above.

Under `.regn/` there is one folder, `statements/`, and under it only statement files. Anything else there is refused: the rest of `.regn/` is kept for later formats.

| The entry | Refusal id |
|---|---|
| Anywhere at or under `.regn`: a link, a named pipe, a device, a socket, or anything else that is neither a plain file nor a plain folder. regn does not open it and does not follow it. | `not-a-plain-file` |
| `.regn` or `.regn/statements` is a plain file. Directly under `.regn/`: any plain file or plain folder other than `statements`. Under `statements/`: a plain folder. regn reads nothing inside a folder that it refuses. | `stray-file` |
| Under `statements/`: a plain file whose name may not stand there (below). regn does not open it. | `bad-file-name` |

**regn finds `.regn`, `statements` and every file by listing the folder that holds them, and compares names byte for byte.** `.regn/Statements` is a stray entry on every system, and a folder `.REGN` is no record on any.

**What regn cannot read is neither refused nor passed.** A folder that cannot be listed in full, a file that cannot be opened or read, an entry that cannot be looked at or that is gone when regn looks: regn says that it could not read it. Where regn could not read something, it never says how many statement files there are, and never that there is none.

The number of statement files has no bound. The size of each file has one.

**A statement belongs to the record that it names, not to the folder that holds it.** A branch may hold statements of more than one record.

## The name of a file

`regn write` makes the name `<kind>-<16 hexadecimal digits>.json`, with random digits. A name written by hand is accepted when it is **1 to 64 lower-case letters, digits and `-`, then `.json`**. The name means nothing to regn, but it is part of the id of the statement.

**A file's name is as permanent and as public as its text.** A name that describes its content invites a person's name into a path, and a path in sealed history stays there.

## The strict form

A statement file is a JSON text with these further rules. A file that breaks one is refused: regn repairs and guesses nothing. **Every length is counted in bytes of UTF-8.**

| Rule | Refusal id |
|---|---|
| UTF-8, with no byte order mark. | `not-utf-8`, `byte-order-mark` |
| At most 16,384 bytes. | `too-large` |
| The text is a JSON text (RFC 8259). | `not-json` |
| The whole text is one object, and nothing follows it but white space. White space is the space, the tab, the line feed and the carriage return, between values only. | `not-an-object`, `text-after-the-end` |
| The only values are objects, arrays and strings. **There are no numbers, no `true`, no `false` and no `null`.** What is not stated is left out. | `not-a-text-value` |
| No object has the same key twice. | `duplicate-key` |
| A key is lower-case ASCII letters, digits and `_`, and begins with a letter. | `bad-key` |
| **A string has one spelling.** The only escapes are `\"` and `` \\ ``. Every other character stands for itself. There is no `\uXXXX`, no `\n` and no `\/`. | `bad-escape` |
| No string holds a character of the list below. | `hidden-character` |
| At most 8 levels of nesting, 64 members in an array, and 1,024 bytes in a string. | `too-deep`, `too-many`, `too-long` |

`not-json` is the id of last resort. Where the syntax breaks at a place that another row names, the file gets that row's id:

| At the place where the syntax breaks | Refusal id |
|---|---|
| The first character that is not white space is not `{`. | `not-an-object` |
| Where a value must stand there begins a digit, a `-`, or `t`, `f` or `n`. | `not-a-text-value` |
| Inside a string, a `` \ `` is followed by anything but `"` or `` \ ``. | `bad-escape` |
| Inside a string stands a character of the list below. | `hidden-character` |
| After the closing brace of the object stands anything but white space. | `text-after-the-end` |
| Anything else: a text that is empty, white space only or cut off, a comma or a colon missing or misplaced, a key that is not a string. | `not-json` |

The object that is the whole text is level 1, and each object or array inside another is one level more. A key is a string, and is bound like any other.

### Characters that no string may hold

| Characters | What they are |
|---|---|
| U+0000 to U+001F, U+007F, U+0080 to U+009F | Control characters, a line feed and a tab among them: every text is one line. |
| U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069 | Characters that change the direction in which text is shown. |
| U+2028, U+2029 | Separators of lines and of paragraphs. |
| U+FEFF, U+FFF9 to U+FFFB, U+E0000 to U+E007F | The byte order mark inside a text, annotation marks, and tag characters. |

The joiners U+200C and U+200D are accepted: several languages cannot be written correctly without them. No text of a statement is ever compared to decide who somebody is.

### Characters that show nothing

Some characters show nothing and are still ordinary text, such as a zero width space, which parts the words of Khmer. The format accepts them. **But nobody is to sign or to seal what they cannot see,** so `regn write` says, before you commit, how many of them a name or an `about` holds and which, by their code points. The text is never changed. The list is the program's and no part of the format: U+00AD, U+115F, U+1160, U+200B, U+2060 to U+2064, U+206A to U+206F, U+3164 and U+FFA0.

## The envelope

Six keys are set apart, because every format has them with these meanings, so that an older regn can read who says a later statement, and of what (below).

| Key | Value | |
|---|---|---|
| `format` | The name of the format: `regn-statement-v` and digits. | required |
| `kind` | The kind of statement: `project`, `contribution` or `withdrawal`. | required |
| `record` | The record id (see [Identifiers](#identifiers)). | required, except in a root |
| `speaker` | The public AUTHOR key of whoever says this: 64 lower-case hexadecimal digits. | required |
| `replaces` | The statement id of the statement whose place this one takes. | optional; not in a `withdrawal` |
| `of` | The statement id of the statement that a withdrawal ends. | required in a `withdrawal`; in no other kind |

**`speaker` is what the text says, and regn treats it as that and no more.** It counts only when Prikk reports a signature by exactly this key on the patch that created the file, and this release does not check that.

**The statement puts that public key into a public record beside a kind of work, whether or not the key's holder agrees. A key is not a name. The record is readable by anyone who fetches it.**

A file holds no signature, no identifier of itself and no time of signing: Prikk holds the first, the patch is the second, and nothing knows the third. A file with a key named `signature`, `signed_at` or `id`, at any depth, is refused (`names-what-prikk-knows`).

## The kinds of statement

The layout of the examples is the one `regn write` makes. The reader does not ask for it: white space carries no meaning. The keys and ids are made for this page and stand for nothing; the ids of patches are made up.

### `project`

"This is the record of a project with this name, and these maintainer keys speak for it."

| Key | Value | |
|---|---|---|
| `name` | The project's name: 1 to 128 bytes. A label. | required |
| `maintainers` | 1 to 8 public MAINTAINER keys, each 64 lower-case hexadecimal digits, none twice. | required |
| `about` | One line, at most 512 bytes. | optional |
| `links` | 1 to 4 links. | optional |

A link begins with `https://` and at least one character more, is at most 512 bytes, and holds only printable ASCII without a space (U+0021 to U+007E).

A `project` statement has one of two shapes, and a file with neither is refused (`neither-root-nor-successor`). **A root** has neither `record` nor `replaces`: it begins a record, and its statement id is the record id. **A successor** has both: the record id, and the statement id of the `project` statement that it takes the place of.

A root:

```json
{
  "format": "regn-statement-v0",
  "kind": "project",
  "speaker": "743ef3c2b7fd2c6c2228b5d9cd51994af39381ab92ee2a1aa1135b54ada83adc",
  "name": "Example project",
  "maintainers": [
    "5c177f2aa13da4a6ea0a4ac366298b8f6cee9749cce0c0260ccd0243413a1ada"
  ],
  "about": "An example.",
  "links": [
    "https://example.org/project"
  ]
}
```

**The rules for the keys of a record** are checked from 0.3.0 on, and are part of what the format means. In short: a root counts when a key that it names sealed the block that holds it; a later `project` statement counts when a key in force sealed its block and it replaces the one that stands; its keys are in force from the next block on; and a seal is the project's when a key in force made it. RFC 002, section 7.5, states them in full.

**Any one key in force can change the keys. Whoever steals one can name keys of their own, and a reader cannot tell that from an honest change. The way out is a new record, and telling readers.**

### `contribution`

"The subject did work of this kind for the project of this record."

| Key | Value | |
|---|---|---|
| `subject` | Who did the work (below). | required |
| `work` | A [kind of work](kinds-of-work.md): 1 to 32 lower-case letters, digits and `-`. | required |
| `about` | What the work was about: one line, at most 512 bytes. | optional |
| `period` | When, as the speaker says it: `YYYY`, `YYYY-MM` or `YYYY-MM/YYYY-MM`. A month is from 01 to 12, and the last is not before the first. There is no day. | optional |
| `evidence` | 1 to 16 pointers. | optional |

`subject` is one of:

| `subject` | Meaning |
|---|---|
| `{ "is": "speaker" }` | The holder of the key that the statement names as its speaker says it about their own work. |
| `{ "is": "key", "public_key": "<64 hex digits>" }` | The holder of that AUTHOR key. |
| `{ "is": "unnamed" }` | Somebody whom this record does not identify. The speaker can replace the statement later, when that person has an identifier and wishes to be identified. |

**The speaker's own key is never given as a key:** `is` `key` with the key that the statement names as its speaker is refused (`bad-subject`). The rule compares two keys and nothing more: regn cannot tell whether two keys have one holder, so such a subject is the holder of another key, and regn does not say that the speaker and the subject are two people.

**Where the subject is a key, the statement puts that public key into a public record beside a kind of work, whether or not the key's holder agrees.** A key is not a name. The record is readable by anyone who fetches it.

A pointer in `evidence` is `{ "is": "patch", "patch_id": "<64 hex digits>" }` or `{ "is": "link", "to": "<a link>" }`. regn follows no link. A pointer is something that the speaker points to, and this release does not look for the patch.

A contribution with a subject that is a key, and every optional key:

```json
{
  "format": "regn-statement-v0",
  "kind": "contribution",
  "record": "9c90a36c81a15c4aa64627922901d24bc0f6c580c41dc10f959e046ab13a5208/project-fef1f34bfdafea18",
  "speaker": "743ef3c2b7fd2c6c2228b5d9cd51994af39381ab92ee2a1aa1135b54ada83adc",
  "replaces": "4e81759c70610f6bf32ccdbea843f3ec21ae6f6545a040b432c326edb9091ec7/contribution-0baf3d0c9346a62e",
  "subject": {
    "is": "key",
    "public_key": "3675fd1322c0a487a9e2ccd370c580cb80554e3b22a63afb4e26f6e3a7399ce1"
  },
  "work": "translation",
  "about": "The pages, into Norwegian.",
  "period": "2026-11/2027-01",
  "evidence": [
    {
      "is": "patch",
      "patch_id": "87ed6d3a904f8f348159b8554a7250c6566231d3f951e967380490536e2ccaa8"
    },
    {
      "is": "link",
      "to": "https://example.org/translation"
    }
  ]
}
```

### `withdrawal`

"The statement that I name no longer stands." It has the envelope and `of`, and no other key.

```json
{
  "format": "regn-statement-v0",
  "kind": "withdrawal",
  "record": "9c90a36c81a15c4aa64627922901d24bc0f6c580c41dc10f959e046ab13a5208/project-fef1f34bfdafea18",
  "speaker": "743ef3c2b7fd2c6c2228b5d9cd51994af39381ab92ee2a1aa1135b54ada83adc",
  "of": "4e81759c70610f6bf32ccdbea843f3ec21ae6f6545a040b432c326edb9091ec7/contribution-0baf3d0c9346a62e"
}
```

**In a project's record, readers see a withdrawal when a maintainer has sealed it.** Through the project's own source it reaches readers no sooner, and a copy that somebody already holds does not change.

## Identifiers

**A statement id is the id of the patch that created the file, a `/`, and the file's name without `.json`.** The patch id is 64 lower-case hexadecimal digits. **A record id is the statement id of the record's root.** An id is written the same way in a file, on the command line, in a report and on a page, and regn never shortens one: a reader compares a record id with what a project published, and a shortened id can be imitated.

A patch id is a hash over what the patch holds, the text that it wrote included, so a record id fixes the root's text, and with it the keys that the root names. The same text written again is another patch with another id, and so another record. A file that is not committed has no id yet.

## How a statement ends

A statement is written once. It ends by another act, and which act counts is decided from history, from 0.3.0 on. This release writes a withdrawal and a replacement, and judges none.

| End | Whose act | How |
|---|---|---|
| **withdrawn** | The speaker's, or that of the key that the earlier statement names as its subject. | A `withdrawal` that names it in `of`, signed by that key. It needs no seal of the project to count: it is the person's own word about their own statement. It ends a contribution and nothing else. |
| **replaced** | The speaker's. For a `project` statement, the project's. | A statement of the same kind with `replaces`. For a contribution it is signed by the same key. |
| **removed** | The project's. | No statement: a patch deletes the file of a contribution, in a block that a key in force sealed. |

**A deletion that no key in force sealed is no removal and no fault:** it waits, as a proposal, and the statement keeps its standing. Only what the project sealed is the record's. A `project` statement is ended only by a successor: it cannot be withdrawn, and a deletion of its file that the project sealed is a fault of the record. A withdrawal cannot be withdrawn: write the contribution again. **An ending is final.**

## A format that regn does not know

A file whose `format` has the shape of a format's name and is not `regn-statement-v0` is **in a format that this regn does not know**. It breaks no rule by that. regn holds it to the strict form, reads the envelope, and reads nothing more:

- `record`, `replaces` and `of`, where present, must be statement ids, and `speaker`, where present, a public key;
- `kind` must be a text, whatever it says;
- a key of the envelope that is absent is no refusal, and so is a key that regn does not know.

The check names the format and says that only the strict form and the envelope were checked. Such a file is not accepted as in order: the exit code is 1.

## Every refusal id

Each id, in the order that decides between two rules that one file breaks (the next section), with the sentence that regn prints for it. **A program compares the id: the wording of a sentence may change between versions.** The middle column says what the id is about: the entry itself, every file whatever its format is, or only a file of `v0`, the format that regn knows.

| Refusal id | Holds for | What regn says |
|---|---|---|
| `not-a-plain-file` | the entry | `It is neither a plain file nor a plain folder; it may be a link. It was not opened.` |
| `stray-file` | the entry | `".regn" is a folder that may hold nothing but the folder "statements", which may hold nothing but plain files.` |
| `bad-file-name` | the entry | `A statement file's name is 1 to 64 lower-case letters, digits and "-", then ".json".` |
| `too-large` | every file | `The file has more than 16,384 bytes.` |
| `not-utf-8` | every file | `The file is not UTF-8.` |
| `byte-order-mark` | every file | `The file begins with a byte order mark.` |
| `not-json` | every file | `The text is not JSON.` |
| `not-an-object` | every file | `The text is not one object.` |
| `text-after-the-end` | every file | `Something other than white space follows the object.` |
| `not-a-text-value` | every file | `A value is a number, true, false or null.` |
| `duplicate-key` | every file | `An object holds a key twice.` |
| `bad-key` | every file | `A key is not made of lower-case letters, digits and "_" with a letter first.` |
| `bad-escape` | every file | `A string holds an escape other than \" and \\.` |
| `hidden-character` | every file | `A string holds a character that no string may hold.` |
| `too-deep` | every file | `Objects and lists are nested more than 8 levels deep.` |
| `too-many` | every file | `A list has more than 64 members.` |
| `too-long` | every file | `A string is longer than 1,024 bytes.` |
| `bad-format` | every file | `"format" is absent, or is not "regn-statement-v" followed by digits.` |
| `unknown-kind` | every file | `"kind" is absent, is no text, or names no kind of statement of the format.` |
| `bad-statement-id` | every file | `"record", "replaces" or "of" does not have the form of a statement id.` |
| `bad-public-key` | every file, for `speaker`; `v0` for the rest | `A public key is not 64 lower-case hexadecimal digits.` |
| `names-what-prikk-knows` | `v0` | `A key is named "signature", "signed_at" or "id": that is for Prikk to know, and no statement says it.` |
| `neither-root-nor-successor` | `v0` | `A project statement has one of "record" and "replaces" without the other.` |
| `missing-key` | `v0` | `A key that is required here is absent.` |
| `unknown-key` | `v0` | `A key stands where the format defines no such key.` |
| `bad-maintainers` | `v0` | `"maintainers" is not a list of 1 to 8 keys, each once.` |
| `bad-text` | `v0` | `"name" or "about" is no text, is empty, or is longer than its bound.` |
| `bad-link` | `v0` | `A link is not "https://" and more, at most 512 bytes, in printable ASCII without a space.` |
| `bad-links` | `v0` | `"links" is not a list of 1 to 4 links.` |
| `bad-subject` | `v0` | `"subject" has none of its forms, or names the speaker's own key.` |
| `bad-work` | `v0` | `"work" is not 1 to 32 lower-case letters, digits and "-".` |
| `bad-period` | `v0` | `"period" is not YYYY, YYYY-MM or YYYY-MM/YYYY-MM with the last month not before the first.` |
| `bad-patch-id` | `v0` | `A patch id is not 64 lower-case hexadecimal digits.` |
| `bad-evidence` | `v0` | `"evidence" is not a list of 1 to 16 pointers of its two forms.` |

For an entry that regn could not read, there is no id, and the sentence is `regn could not read it.` For a file in a format that regn does not know, the sentence names the format: `It is written in a format that this regn does not know, "regn-statement-v1". Only its strict form and its envelope were checked.`

The fields have two habits that help to find the fault:

- **The narrower id wins.** A public key inside a subject is `bad-public-key` and not `bad-subject`, and a link inside a pointer is `bad-link` and not `bad-evidence`. `bad-subject` and `bad-evidence` are for an object of the wrong form: an `is` that the format does not define, or an object without the key that its form needs.
- **A key is unknown only in an object that the format defines:** the file itself, and a subject or a pointer of a form of the format. A subject or a pointer defines `is` and the key of its form; any other key in it is `unknown-key`, and so is a `patch_id` in a link. Where the format defines a text or a list and another value stands there, the value has the wrong type and gets the id of its field.

`regn write` refuses a value that breaks a rule with the id that a file holding it would get.

## Which refusal a file gets

**A file gets one refusal: the first that arises in this order.**

1. **The entry and its bytes:** `not-a-plain-file`, `stray-file`, `bad-file-name`, then `too-large`, `not-utf-8`, `byte-order-mark`. The size comes first, so regn reads at most 16,385 bytes of a file.
2. **The strict form,** read from the start of the text: the first byte at which a reader can know that a rule is broken. Where two rules are broken at the same byte, the row that stands higher in the table of the strict form wins.
3. **The fields,** in the order of the table of refusal ids. Where one row concerns the members of a list, the first member that breaks it; where a row is broken at several places, the first of them in the text.

**The place** of a refusal is a line and a column, counted from 1. **A column is counted in bytes, and a line ends at a line feed, and at nothing else.** A refusal of the entry or of its bytes as a whole (step 1) has no place. In the strict form the place is the byte at which the rule is known to be broken. For the fields:

| What breaks the row | The place |
|---|---|
| A key that may not stand there (`unknown-key`, `names-what-prikk-knows`), and for `neither-root-nor-successor` the one of `record` and `replaces` that is there. | The key. |
| A key that is absent: `missing-key`; `bad-format` and `unknown-kind` where the key is not there; a subject or a pointer without `is` or without the key of its form. | The opening brace of the object that lacks it. |
| A value of the wrong form or type, an `is` that names no form among them. | The value. |
| A list that is empty. | The list. |
| A list with too many members. | The first member too many. |
| A list that holds a member twice. | The second of the two. |
| A subject that is the speaker's own key. | The value of `public_key`. |

## What the check prints

```sh
regn check --files-only [--format json]
```

Run it at the root of the working copy. It reads at most 16,385 bytes of any file, opens nothing that is not a plain file, writes nothing and starts no program. Without `--files-only`, this release checks nothing and says so, with the command that it does have, and ends with exit code 1.

| Result | Exit code |
|---|---|
| There is at least one statement file, every one follows the form, and nothing else is listed. | 0 |
| An entry is refused, or a file is in a format that regn does not know. | 1 |
| regn could not read at least one entry. | 1 |
| There is nothing to check: no `.regn`, an empty one, or nothing under it but an empty `statements/`. | 1 |
| The command was not understood. | 2 |

**A check that found nothing to check is not a pass, and neither is one that could not read what it found.**

### For people

Here is what regn prints for a folder with two statement files, of which one was copied by hand with the speaker's key in upper case:

```text
Checked: the form of 2 statement files in this folder.
  1 follows the form.
  ".regn/statements/by-hand.json"
    bad-public-key, line 5, column 14: A public key is not 64 lower-case hexadecimal digits.
Not checked: who signed them, who sealed them, which keys the record names,
  and whether any was changed after it was written.
  That needs the repository's history. It comes with regn 0.3.0.
```

The first line counts the statement files whose form regn checked; a file that is refused for its name is among them, although regn does not open it. Then come the files that do not follow the form, each with its path, and the id, the place and the sentence. An entry that is no statement file is listed after them, under a line that counts such entries. What regn could not read stands under the line "regn could not read all of this folder." **What was not checked is the end of the output, every time.** Where regn checked the form of no statement file, the output ends with "No statement file was checked."

A path is shown whole and in ASCII: every other character is written as an escape, such as `\u{200b}`.

### For programs

With `--format json` regn prints one object, in ASCII. **Every field is always there, and one that has no value is `null`.** Within one version of the report, changes only add. The same folder:

```json
{
  "schema_version": "regn-check-files-v0",
  "result": "not-in-order",
  "checked": [
    "form"
  ],
  "not_checked": [
    "signatures",
    "seals",
    "keys-of-the-record",
    "history"
  ],
  "files": [
    {
      "path": ".regn/statements/by-hand.json",
      "result": "refused",
      "format": "regn-statement-v0",
      "kind": null,
      "refusal": "bad-public-key",
      "line": 5,
      "column": 14,
      "sentence": "A public key is not 64 lower-case hexadecimal digits."
    },
    {
      "path": ".regn/statements/contribution-0baf3d0c9346a62e.json",
      "result": "follows-the-form",
      "format": "regn-statement-v0",
      "kind": "contribution",
      "refusal": null,
      "line": null,
      "column": null,
      "sentence": null
    }
  ],
  "counts": {
    "follows_the_form": 1,
    "refused": 1,
    "unknown_format": 0,
    "not_read": 0
  }
}
```

| Field | Value |
|---|---|
| `schema_version` | `regn-check-files-v0`. |
| `result` | Said of the objects in `files`. `in-order`: there is at least one, and each is a statement file that follows the form. `not-in-order`: one is refused or is in a format that regn does not know. `not-read`: none is refused or in such a format, and regn could not read at least one. `nothing-checked`: there is none. The exit code is 0 exactly for `in-order`. |
| `checked` | The list with the one word `form`. |
| `not_checked` | The list `signatures`, `seals`, `keys-of-the-record`, `history`. |
| `files` | One object for each statement file, and one for every other entry at or under `.regn` that is refused or could not be read, in the order of their paths, compared as bytes. It is empty exactly where `result` is `nothing-checked`. |
| `files[].path` | The path from the root of the working copy, with `/` between its parts, whole. Never a path of the machine. Where regn could not list the folder in which it was run: `.`. |
| `files[].result` | `follows-the-form`, `refused`, `unknown-format` or `not-read`. `not-read` says nothing about the entry, not even whether it is a statement file: it is no refusal and has no id. Where a folder is `not-read`, `files` holds nothing of what is in it. |
| `files[].format` | The file's `format`, where the file is not refused in step 1 or 2 above and the value has the shape of a format's name; else `null`. |
| `files[].kind` | The kind of statement, where the file follows the form; else `null`. |
| `files[].refusal` | The refusal id, where `result` is `refused`; else `null`. A program compares this field. |
| `files[].line`, `files[].column` | The place of the refusal, counted from 1, the column in bytes; `null` where the file is not refused or the refusal concerns the entry or its bytes as a whole. |
| `files[].sentence` | The sentence that a person would read, where `result` is not `follows-the-form`; else `null`. Its wording may change between versions. |
| `counts` | `follows_the_form`, `refused`, `unknown_format`, `not_read`: four numbers that add up to the number of objects in `files`. |

The report holds no text of a statement. A program that wants the text reads the file.
