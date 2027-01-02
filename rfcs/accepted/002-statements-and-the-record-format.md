# RFC 002 — Statements and the record format

**Status.** Accepted, by the owner, on 2026-12-30. Not yet built.
**Tracks.** Roadmap release 0.2.0. Requirements CAP-1, CAP-2, CAP-3, CAP-4 (its part without history), EV-4, EV-5, EV-11, PRV-1, PRV-5, PRV-7, SEC-1, SEC-2, SEC-4, SEC-12, SEC-13, INT-6, OPS-5, UX-1, UX-5. Decision records 0003, 0005, 0006, 0007, 0016.
**Touches.** New crates `regn-json`, `regn-model`, `regn-record`. `crates/regn`. New reference pages `docs/src/reference/record-format.md` and `docs/src/reference/kinds-of-work.md`. [Concepts](../../docs/src/design/concepts.md).

| | |
|---|---|
| **Author** | The architect |
| **Date** | 2026-12-28 |
| **Depends on** | [RFC 001](../done/001-the-ground.md), built. The owner's answers to OQ-1, OQ-2, OQ-14 and OQ-16, given on 2026-12-30 (section 14). The measurements of [RFC 003](../proposed/003-reading-prikk.md). |
| **Decision records** | It builds on [ADR 0003](../../docs/src/adr/0003-a-speaker-and-bases-for-every-statement.md) and [ADR 0016](../../docs/src/adr/0016-a-record-names-its-own-keys.md). It settles design questions DQ-1, DQ-2, DQ-3 and DQ-5 of the [architecture](../../docs/src/design/architecture.md), and gives the first rule for DQ-13. |

**This is a second version, written on the day of the first.** The first gave a statement no field for its speaker, and took the speaker from Prikk's report of who signed. A review showed that Prikk's report cannot carry that (section 3). The format now says in its own text whose a statement is and to which record it belongs. Section 18 lists the changes. The open points are in section 14.

## 1. In brief

- **A record** is the statements under `.regn/statements/`, at the root of one branch of a Prikk repository, that name one **root**. The repository may hold a project's source as well, or nothing else.
- **A statement** is one file, created by one patch and never changed afterwards.
- **A statement names the public key of its speaker, and its record.** A file that names neither is refused.
- **The root** is the first statement of a record: a *project* statement that names the maintainer keys of the project. The id of the root is the **record id**.
- **The file is JSON in a strict form** that leaves no room for two readers to understand it differently, and gives every text exactly one spelling.
- This RFC defines the first kinds, **project** and **contribution**; the two ways in which a speaker ends or corrects a statement, **withdrawal** and **replacement**; and the project's own way to end one, **removal**. The kinds *actor*, *binding* and *acceptance* come with the RFC on actors and keys.
- It adds two commands. **`regn write`** writes a statement file and tells the person what will become permanent. **`regn check --files-only`** checks the form of the files. Neither needs Prikk, and neither commits, seals or signs.

## 2. Problem and motivation

The [concepts](../../docs/src/design/concepts.md) say what a statement means. Nothing yet says what one looks like on disk. That form will sit in signed history, where it cannot be changed, so it must be right in the ways that are hard to repair: what can be said, what cannot, whose word a file is, and how a reader many years later tells one version of the form from another.

## 3. What is true today

*Measured* means: run by the architect on 2026-12-28, on Prikk 0.71.0 on Linux, with throwaway keys. RFC 003 holds the commands.

| Fact | Known |
|---|---|
| A file committed at `.regn/statements/NAME` and sealed is reported by `prikk show <patch id>` with the file's full text and with one signature: its outcome, its key id and its full public key. | measured |
| **Prikk keeps a signature beside the patch.** It is not part of the patch's id, and the seal does not cover it. A patch signed again by another key, delivered with that key, "verifies perfectly". Where a patch has several signers, a report names one. | read: Prikk's data model, its trust and threat model, its JSON reference. Not measured: Prikk's own commands do not make such a patch. |
| **A repository has no identity, and each copy chooses the maintainer keys that it adopts.** A contributor's own copy adopts, and seals with, the contributor's own key. | read: the same pages. The second sentence is measured. |
| The same file text and message, committed by another person, gives another patch id. | measured |
| A commit takes every change of the working folder into one patch. Two statement files committed together are one patch with two `create-file` operations. | measured |
| A later edit of a statement file is reported as `edit-text` on its path; a move as `rename-path` with both paths; a deletion as `delete-node`; each with its patch. A file deleted and created again is a second `create-file`, in another patch. | measured |
| A Prikk patch id, a block id and a public key are each 64 lower-case hexadecimal digits. | measured |
| The message of a commit is part of the history: `prikk log` reports it. | measured |
| `prikk key public --role author` prints a person's public key. It derives the key from the seed file. | measured; the second sentence is read in its help |
| A symbolic link in the working folder makes `prikk commit` refuse, for every change, until the link is gone. | measured |
| A patch id is the same in every repository that holds the patch, and is what to cite. | read: Prikk's RFC 115 |
| Prikk accepts a path that is not ASCII from its repository format 8 on. | read: Prikk's compatibility reference |

## 4. Goals

1. A form that two independent readers cannot understand differently.
2. A form in which a statement says, in its own signed text, whose it is and to which record it belongs.
3. A form in which the things regn must never say cannot be written.
4. A rule of versions that, from decision point 1 on, keeps every statement readable for as long as its record exists, and that from the first format on lets an older reader still honour a withdrawal written by a newer one.
5. A set of prepared files, right ones and wrong ones, that defines the form as well as this text does.
6. A person who writes a statement knows, before anything is published, exactly what will be permanent.

## 5. Non-goals

- Reading who signed and who sealed. That is RFC 003, and release 0.3.0. This RFC defines what those readings are compared with.
- Actors, bindings and acceptance. That is the RFC on actors and keys.
- Personal records. They need actors.
- Pages. That is the RFC on pages.
- Dispute, endorsement, need and offer.
- More than one key to change the keys of a record, and a way to end a record. Section 14.

## 6. What people and programs see

### 6.1 Statement files

A root, at `.regn/statements/project-0000000000000001.json`:

```json
{
  "format": "regn-statement-v0",
  "kind": "project",
  "speaker": "34ec1bb63e9d0ed4a8e7e681f123483135b668ed1580fbdb7d8068db3749bf50",
  "name": "Example project",
  "maintainers": [
    "b3956dae8776aad8e85a71277100f7f41b4eed897f6c3660c15c240948387574"
  ]
}
```

A contribution, at `.regn/statements/contribution-0000000000000003.json`:

```json
{
  "format": "regn-statement-v0",
  "kind": "contribution",
  "record": "ddf4de42ed8b7580fcd35717aae6f128bcf399357a3784d3a889c8045dcd66c4/project-0000000000000001",
  "speaker": "a411b88bbd62168e82cc066dd459d47b531c7d6482be2fed45e3f6d7c8f24321",
  "subject": { "is": "speaker" },
  "work": "review",
  "about": "The storage design.",
  "period": "2027-02"
}
```

These are the files of the measurement, with its throwaway keys. The names of the files were typed by hand there; `regn write` makes random ones.

### 6.2 `regn write`

Run at the root of the working copy.

```text
regn write project      --speaker KEY --name NAME --maintainer KEY [--maintainer KEY]...
                        [--about TEXT] [--link URL]...
                        [--record RECORD_ID --replaces STATEMENT_ID]
regn write contribution --record RECORD_ID --speaker KEY --work WORK
                        --subject speaker|unnamed|key:PUBLIC_KEY
                        [--about TEXT] [--period PERIOD] [--patch PATCH_ID]... [--link URL]...
                        [--replaces STATEMENT_ID]
regn write withdrawal   --record RECORD_ID --speaker KEY --of STATEMENT_ID
```

**An option and its value are two arguments,** and the options stand in any order. An option that may be given several times keeps its values in the order in which they were given: the keys of `maintainers`, the links, and the pointers of `evidence`, a patch or a link each at its place.

**The argument after an option is its value, whatever it holds, with one exception: the name of an option of regn is never a value.** So a text may begin with `--`, and `--about --link` is an `--about` without its value, not a statement about "--link". The names are those of every command of this release: `--speaker`, `--name`, `--maintainer`, `--about`, `--link`, `--record`, `--replaces`, `--work`, `--subject`, `--period`, `--patch`, `--of`, `--files-only`, `--format`, `--help` and `--version`. An option is without its value where no argument follows it, or where one of these names follows it.

**Four things are not understood, with exit code 2** (section 6.5): an option that this form of the command does not have; an option without its value; a required option that is missing; and an option given twice that may be given once.

**In this release regn takes the folder in which it is run as the root of the working copy, and cannot check that it is:** it reads no history, and it looks in no folder above. The guide says so.

**`--speaker KEY` is your own public AUTHOR key:** the 64 digits that `prikk key public --role author` prints. regn does not run that command for you: it reads your seed, and regn starts no command that does ([ADR 0007](../../docs/src/adr/0007-regn-holds-no-key-and-signs-nothing.md)). `--maintainer KEY` is a public MAINTAINER key: `prikk key public --role maintainer`. `--record RECORD_ID` is what the project publishes. `--work WORK` is a kind of work (section 7.7). `--subject speaker` means the holder of the speaker's key: you.

`regn write` makes one file and prints five things, in this order:

1. the path of the file, and its full text;
2. **whose word it will be:** "This statement names the key … as its speaker. It will count only if that is the key that your Prikk signs with. Compare it with the key that this prints:"; then, on a line of its own, the command `prikk key public --role author`;
3. **what is not published yet:** "Nothing has left this machine. The file is not signed.";
4. **what will be permanent:** "When you commit this file and it is sealed, and anyone else has fetched it, everything above is public and cannot be taken back: the text, the file's name, and the message of your commit." Where the statement holds words that the person typed (a name of a project, an `about`, a link, or a kind of work that is not of the core list of section 7.7), one sentence more: "The words that you typed are part of it. If they hold a person's name, that name stays for good.";
5. **what comes next, with Prikk:** the line "Next, with Prikk:"; on a line of its own, the command `prikk commit -m "regn: a contribution statement"`; then "That commits what has changed in this working copy, and not this file alone. The message holds no word of yours."; and "The guide \"A first record\" shows the steps after it:" with the address of the documentation, as the help has it. The message names the kind of statement and nothing else: `regn: a project statement`, `regn: a contribution statement` or `regn: a withdrawal statement`.

**A command line that regn gives a person to run stands on a line of its own, after two spaces, and regn prints no mark around it.** Where this RFC sets a command in code marks, the marks are the RFC's. A shell takes such a mark for a part of the command, so a line that a person copies must hold the command and nothing else. The line `Try: regn --help` of RFC 001 stays as it is: it holds no mark, and whoever copies the whole of it runs nothing. A sentence that names a command in running text gives no command line.

**What counts as words that the person typed.** A name, an `about` and a link are free text. So is a kind of work outside the core list: it is 1 to 32 letters, digits and hyphens of the person's choosing, and can spell a name. A word of the core list, a key, a period and an id are not: an id names what a history holds already.

**regn names no other command of Prikk** than these two. Which command seals a statement depends on whose copy holds it, and regn 0.2.0 reads nothing that tells it. The guide shows those steps, for the version of Prikk that it names.

Two sayings have a fixed place. Where a text of the statement holds a character that shows nothing (section 7.3), part 1 says so directly after the file's text. Where `--record` was given, the sentence of this section that regn has not checked the record follows part 2.

Three statements get one more sentence, before part 5:

| When | The sentence |
|---|---|
| a root | "This begins a new record. It counts only if one of the maintainer keys above seals it: compare each with the public MAINTAINER key of whoever will seal, before you commit. After you commit and seal, the id of this statement is the id of the record. Publish it where people look for your project: it is how they tell your record from another with the same name." |
| a *project* statement that replaces another | "This changes the keys of the record. From the block after the one that holds it, only the keys above speak for the project. It counts only if a key that the record names today seals it." |
| a withdrawal | "In a project's record, readers see a withdrawal when a maintainer has sealed it." |

It refuses, with exit code 1 and with nothing written, when a value breaks a rule of section 7; when the file would be larger than the bound of section 7.3; when the file would replace an existing one; when `.regn` or `.regn/statements` exists and is not a plain folder; when regn cannot read what it must look at, or cannot make what it must make; and when there is no record here and the command is not the writing of a root. The folders `.regn/` and `.regn/statements/` are made only by `regn write project` without `--record`.

**A value gets the refusal id that a file would get which held it,** by the order of section 7.11. A value that is not UTF-8 is `not-utf-8`. A value that holds a character of the list of section 7.3 is `hidden-character`. A value longer than 1,024 bytes is `too-long`, and more than 64 members of one list are `too-many`: maintainer keys, links, or the pointers of `evidence`. Every other fault has the id of its field: an `--about` of 600 bytes is `bad-text`, a fifth link is `bad-links`, and `--record` without `--replaces` on a `project` statement, or the reverse, is `neither-root-nor-successor`. `--subject key:` with the speaker's own key is `bad-subject` (section 7.6). So one id means one thing, whichever command says it. Where several values break a rule, the command names one of them, and which one is not fixed: the person corrects it and is told the next.

**The far end of the bounds.** The bounds of the fields do not keep every file within 16,384 bytes: sixteen links of 512 bytes, each byte a `"` or a `\`, are written with twice their bytes. `regn write` refuses such a statement as `too-large`, before it makes anything. So whatever it writes, the reader accepts (section 12).

**How regn looks at the folder.** It lists the folder in which it is run, and then the folder `.regn`, and takes an entry for `.regn` or for `statements` only where its name is that, byte for byte (section 7.1). It writes into no folder that it did not find that way.

**What this run made, it takes away again where it fails.** Where the file cannot be written in full, or the output cannot be written, regn takes away the file that it had just made, then each folder that this run made, and exits with 1: no file stays whose notice was not printed, and no folder stays that a later run would take for a record. **So exit code 1 means that this command left nothing behind, with one exception, which regn names.** Where it cannot take away what it made, its last sentence on standard error says so and gives the path of what stays. The exit code cannot say it: regn has three exit codes (RFC 001), and this is 1 as well. A program that must be certain looks at the folder.

**What "no record here" means in this release.** regn 0.2.0 reads no history. To `regn write`, there is a record here when the folder `.regn/statements/` exists in the working copy, and none when it does not. It checks that `RECORD_ID` has the shape of a record id, and it cannot tell whether that record's root is in this repository: `regn check` tells, from 0.3.0. The printed text says so: "regn has not checked that this repository holds the record that you named."

**It starts no other program.** In this release regn does not need Prikk to be installed.

### 6.3 `regn check --files-only`

```text
regn check --files-only [--format json]
```

Run at the root of the working copy. It reads every file under `.regn/` and reports, for people or with `--format json` for programs. It reads at most 16,385 bytes of any file, and it opens nothing that is not a plain file.

```text
$ regn check --files-only
Checked: the form of 3 statement files in this folder.
  3 follow the form.
Not checked: who signed them, who sealed them, which keys the record names,
  and whether any was changed after it was written.
  That needs the repository's history. It comes with regn 0.3.0.
```

**A statement file is a plain file directly under `.regn/statements/`, whatever its name.** **The first line counts the statement files whose form regn checked: every one but those that it could not read.** A file that is refused for its name is among them, although regn does not open it: the name is part of the form (section 7.2). So the number is that of the files which follow the form, are refused, or are in a format that this regn does not know. The second line counts those that follow the form. For one: "Checked: the form of 1 statement file in this folder." and "1 follows the form." Where none follows: "0 follow the form." An entry that is no statement file and is refused is listed after the files, under a line of its own that counts such entries: a link, a folder under `statements/`, anything else under `.regn/`, or `.regn` itself.

**Where a refusal has a place in the text, the output for people gives it:** the id, then the line and the column, then the sentence, as in `bad-public-key, line 5, column 14: A public key is not …`. The numbers are those of the report. A sentence says what is wrong and cannot say where, and whoever wrote the file by hand must find the place. A refusal of the entry or of its bytes as a whole has no place, and its line has the id and the sentence.

**The name of a format that this regn does not know is shown whole.** It is ASCII by its shape, `regn-statement-v` and digits, and at most 1,024 bytes long. The cut of section 6.4 is for an argument, and its mark is no ASCII.

**What was not checked is the end of the output, every time.** Where the form of at least one statement file was checked, it is the three lines of the example. Where none was, it is the one line "No statement file was checked.": the lines of the example speak of files, and there is none that they could mean. A folder with nothing at all has its one sentence, which says it already (the table below).

**What regn could not read.** Where it could not read an entry, the output has the line "regn could not read all of this folder.", and under it each such entry with its path and a sentence. Such an entry is counted in no other line: regn does not know what it is, a statement file or not. **Where regn checked the form of no statement file, that line is the first, and no line says how many statement files there are, or that there is none.** regn does not know: a folder that it could not list may hold any number.

**"There is no statement file in this folder." is said only where regn knows it:** it listed every folder that could hold one, could read every entry there, and found none. One entry that it could not read is enough for it not to know: that entry may be a statement file. Where an entry is listed then, which can only be a refused one, that sentence is the first line, alone. Where nothing is listed, "Nothing was checked." follows it (the table below).

**A path is shown whole,** through the function that shows text (section 6.4), and is never cut: a file's name is part of a statement id (section 7.9). **Both outputs of this command are ASCII:** the sentences are, and a path is shown with every other character as an escape.

| Result | Exit code |
|---|---|
| There is at least one statement file, every one follows the form, and nothing else is listed. | 0 |
| At least one entry is refused: a statement file that does not follow the form, or an entry that may not be there (section 7.1). Each is listed with its path, the id of the refusal, and a sentence. | 1 |
| regn could not read at least one entry (section 7.1). Each is listed with its path and a sentence, under "regn could not read all of this folder." The output says nothing more of the folder as a whole. | 1 |
| At least one file is in a format that this regn does not know. Only its strict form and its envelope were checked, and the output says so and names the format. | 1 |
| There is nothing to check: no `.regn`, an empty `.regn`, or nothing under it but an empty `statements/`. | 1, with: "There is no statement file in this folder. Nothing was checked." |
| `regn check` without `--files-only`, in this release | 1, with: "regn 0.2.0 cannot check who signed and who sealed. Nothing was checked. This checks the form of the files:", and on a line of its own, after two spaces, the command `regn check --files-only` (section 6.2). |
| A command that was not understood | 2 |

The version in the sentence of `regn check` without `--files-only` is that of the program, taken from where the help takes it.

The words *sound*, *valid* and *verified* do not appear in any output of this release. A check of the form is called a check of the form (requirement EV-4).

**The exit code is 0 exactly when at least one statement file follows the form and no entry is refused, is in a format that this regn does not know, or could not be read.** A check that found nothing to check is not a pass, and neither is one that could not read what it found.

**The report for programs** is one JSON object. Within one version, changes only add (requirement INT-6). **Every field is always there, and one that has no value is `null`:** a program never has to ask whether a key exists. `files` is empty exactly where the result is `nothing-checked`. The four counts add up to the number of objects in `files`. `--format` takes the one value `json`.

**The report is written in ASCII.** Every character outside U+0020 to U+007E is written as a `\uXXXX` escape of JSON, and a character above U+FFFF as two of them. A path comes from the working copy and can hold anything, and the report goes to standard output, which can be a terminal. A reader of JSON gets the same text from it.

| Field | Value |
|---|---|
| `schema_version` | `regn-check-files-v0` |
| `result` | Said of the objects in `files`. `in-order`: there is at least one, and each is a statement file that follows the form. `not-in-order`: one is refused or is in a format that this regn does not know. `not-read`: none is refused or in such a format, and regn could not read at least one. `nothing-checked`: there is none. The exit code is 0 exactly for `in-order`. |
| `checked` | A list that holds the one word `form`: the one thing that this command checks. It is a list, as `not_checked` is, so that the two fields are read in one way. |
| `not_checked` | The fixed list `signatures`, `seals`, `keys-of-the-record`, `history`. A program that reads this report is told in the report itself what it does not say. |
| `files` | One object for each statement file, and one for every other entry at or under `.regn` that is refused or that regn could not read. In the order of their paths, compared as bytes. |
| `files[].path` | The path from the root of the working copy, with `/` between its parts, whole. Never a path of the machine. Where regn could not list the folder in which it is run: `.`. |
| `files[].result` | `follows-the-form`; `refused`; `unknown-format`, for a file whose strict form and envelope are in order and whose format this regn does not know; or `not-read`, for an entry that regn could not look at, list, open or read. `not-read` says nothing about the entry, not even whether it is a statement file: it is no refusal, and it has no refusal id. Where a folder is `not-read`, `files` holds nothing of what is in it, and a program must not take the other objects for all that is there. |
| `files[].format` | The file's `format`, where the file is not refused in step 1 or step 2 of section 7.11 and the value has the shape of a format's name, `regn-statement-v` and digits; else `null`. So a file that is `bad-format` has `null` here. |
| `files[].kind` | The kind of statement, where the file follows the form; else `null`. |
| `files[].refusal` | The refusal id, where the result is `refused`; else `null`. A program compares this field. |
| `files[].line`, `files[].column` | Where in the text the refusal arose, counted from 1, the column in bytes. A line ends at a line feed, and at nothing else. `null` where the file is not refused, and where the refusal concerns the entry or its bytes as a whole (step 1 of section 7.11). For a refusal of the strict form: the byte at which the rule is known to be broken. For a refusal of a field: the place that section 7.11 gives it. |
| `files[].sentence` | The sentence that a person would read, where the result is not `follows-the-form`; else `null`. Its wording may change between versions. |
| `counts` | `follows_the_form`, `refused`, `unknown_format`, `not_read`: four numbers. |

The report holds no text of a statement. A program that wants the text reads the file.

### 6.4 The message for an unknown argument

RFC 001 shows an argument that regn does not know between quotes, with the characters of this RFC's list written as escapes. **From 0.2.0, every character outside U+0020 to U+007E is written as an escape there,** of the same form, `\u{200b}`. No argument of regn holds such a character, so nothing is lost, and an argument can no longer look like one that regn knows. The rest of RFC 001, section 6.1, stays, and with it the cut after 80 characters: that is for an argument. A path of the working copy is shown by the same rules and whole (section 6.3). A message is not a statement: the list of section 7.3 is for what people write, and it stays as it is.

### 6.5 The help

`regn --help`, and `regn` with no argument, print this text. As in RFC 001, its first line holds the version, its second line is the description in the crate's manifest, and its last line holds the address of the documentation. There is one help text: `--help` after a command is an argument that regn does not know there.

```text
regn 0.2.0
A contribution network for people and projects, built beside the Prikk version-control system.

This version writes statement files and checks their form.
It cannot check who signed a statement or who sealed it.

Usage:
  regn write project      --speaker KEY --name NAME --maintainer KEY [--maintainer KEY]...
                          [--about TEXT] [--link URL]...
                          [--record RECORD_ID --replaces STATEMENT_ID]
  regn write contribution --record RECORD_ID --speaker KEY --work WORK
                          --subject speaker|unnamed|key:PUBLIC_KEY
                          [--about TEXT] [--period PERIOD] [--patch PATCH_ID]... [--link URL]...
                          [--replaces STATEMENT_ID]
  regn write withdrawal   --record RECORD_ID --speaker KEY --of STATEMENT_ID
  regn check --files-only [--format json]
  regn --version          print the version
  regn --help             print this text

Documentation: https://prikk-vcs.github.io/regn/docs/
```

A command that was not understood gets exit code 2, a sentence on standard error that names what was not understood, and `Try: regn --help`, as in RFC 001. A value that breaks a rule of section 7 is understood and refused: exit code 1 (section 6.2).

## 7. Design

### 7.1 Where a record is

**The folder `.regn/statements/` at the root of one branch of a Prikk repository.** The same rule holds for a project that keeps its source in that repository and for one that keeps its source elsewhere: the second has a repository that holds `.regn/` and nothing more.

**The history of a record is kept apart from the history of code.** A record that shares a branch with source shares its fate: a rollback of Prikk empties the whole branch (RFC 003, M-36), a long history of code is read in full for every check, and a repository that adopts keys for the sake of its source can come to hold a change of keys that no key of the record sealed (section 7.5). The format does not require it, and the guide is to say why. For a project whose source is in Prikk, a branch of its own in the same repository would keep the patches that statements point to within reach; whether that or a repository of its own serves better is measured when such a project exists.

Under `.regn/` there is one folder, `statements/`, and under it only statement files. Any other entry directly under `.regn/`, and a folder under `statements/`, is refused (`stray-file`). An entry that is neither a plain file nor, for `.regn` and `statements`, a plain folder is refused (`not-a-plain-file`); regn does not open it and does not follow it. A plain file under `statements/` whose name section 7.2 does not permit is refused as `bad-file-name`, and not as a stray file. The format keeps the rest of `.regn/` for later versions.

| The entry | Refusal id |
|---|---|
| Anywhere at or under `.regn`: a link, a named pipe, a device, a socket, or anything else that is neither a plain file nor a plain folder. | `not-a-plain-file` |
| `.regn` or `.regn/statements` is a plain file. Directly under `.regn/`: any plain file or plain folder other than `statements`. Under `statements/`: a plain folder. | `stray-file` |
| Under `statements/`: a plain file whose name section 7.2 does not permit. | `bad-file-name` |

regn reads no entry of a folder that it refuses.

**regn finds `.regn`, `statements` and every statement file by listing the folder that holds them, and compares names byte for byte.** It never asks the file system whether a path exists. On a file system that does not tell upper case from lower case, that question finds `.regn/Statements` under the name `.regn/statements`. History holds a name as it was written, and a check must say the same on every system. So `.regn/Statements` is a stray entry everywhere, and a folder `.REGN` is no record anywhere.

**What regn cannot read is neither refused nor passed.** A folder that cannot be listed in full, a file that cannot be opened or read, an entry that cannot be looked at or that is gone when regn looks: regn says that it could not read it (`not-read`, section 6.3). It gives no entry of a folder that it could not list in full, and it calls the folder as a whole neither in order nor out of order. An entry that it could not look at is `not-read` whatever the listing said of its kind: a folder that may be listed and not entered gives one `not-read` for each of its entries. **Where regn could not read something, it never says how many statement files there are, and never that there is none.** This is no refusal: a refusal says what an entry is, and here regn does not know.

**The number of statement files has no bound.** A record grows for as long as its project lives. Each file is bounded, and what regn keeps of each is small; the folder is not bounded.

**A statement belongs to the record that it names, not to the folder that holds it.** A branch may hold statements of more than one record: a fork that began a record of its own still holds the statements of the original. A reader reads one record at a time, and lists the others only as "names another record".

### 7.2 The name of a statement file

`<kind>-<16 hexadecimal digits>.json`, all in lower case. The digits are random, and the name means nothing. `regn write` makes it.

A name written by hand is accepted when it matches `[a-z0-9-]{1,64}\.json`. Any other name is refused (`bad-file-name`). The reference warns that a file's name is as permanent and as public as its text.

*Why random:* two people who write statements on two machines at the same time must not choose the same name. *Why meaningless:* a name that describes its content invites a person's name into a path (requirement PRV-1).

### 7.3 The strict form

A statement file is a JSON text with these further rules. A file that breaks one is refused; nothing is repaired or guessed. **Every length is counted in bytes of UTF-8.**

| Rule | Refusal id |
|---|---|
| UTF-8, with no byte order mark. | `not-utf-8`, `byte-order-mark` |
| At most 16,384 bytes. | `too-large` |
| The text is JSON: what RFC 8259 calls a JSON text. | `not-json`, where no other row names the fault more exactly (below) |
| The whole text is one object, and nothing follows it but white space. White space is the space, the tab, the line feed and the carriage return, between values only. | `not-an-object`, `text-after-the-end` |
| The only values are objects, arrays and strings. There are **no numbers, no `true`, no `false` and no `null`**. What is not stated is left out. | `not-a-text-value` |
| No object has the same key twice. | `duplicate-key` |
| A key is made of lower-case ASCII letters, digits and `_`, and begins with a letter. | `bad-key` |
| **A string has one spelling.** The only escapes are `\"` and `\\`. Every other character stands for itself, in UTF-8. There is no `\uXXXX`, no `\n` and no `\/`. | `bad-escape` |
| No string holds a character of the list below. | `hidden-character` |
| At most 8 levels of nesting, 64 members in an array, and 1,024 bytes in a string. | `too-deep`, `too-many`, `too-long` |

**`not-json` is the id of last resort.** Where a text breaks the syntax at a place that another row names, it gets that row's id:

| At the place where the syntax breaks | Refusal id |
|---|---|
| The first character that is not white space is not `{`. | `not-an-object` |
| Where a value must stand, there begins a digit, a `-`, or `t`, `f` or `n`. | `not-a-text-value` |
| Inside a string, a `\` is followed by anything but `"` or `\`. | `bad-escape` |
| Inside a string stands a character of the list below. | `hidden-character` |
| After the closing brace of the first object stands anything but white space. | `text-after-the-end` |
| Anything else: a text that is empty or cut off, a missing or misplaced comma or colon, a key that is not a string. | `not-json` |

**The characters that no string may hold:**

| Characters | What they are |
|---|---|
| U+0000 to U+001F, U+007F, U+0080 to U+009F | Control characters. A line feed and a tab are among them: every text is one line. |
| U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069 | Characters that change the direction in which text is shown. |
| U+2028, U+2029 | Separators of lines and of paragraphs. |
| U+FEFF, U+FFF9 to U+FFFB, U+E0000 to U+E007F | The byte order mark inside a text, annotation marks, and tag characters. |

The joiners U+200C and U+200D are **not** refused: several languages cannot be written correctly without them. No text in a statement is ever compared to decide who somebody is, so two texts that look alike can mislead nobody about a key or a record.

**Characters that show nothing.** Some characters show nothing and are still ordinary text: a zero width space parts the words of Khmer, and a soft hyphen comes along with text that is copied from a page. The format does not refuse them: it would refuse ordinary text, and a list of this kind is never finished, while a format is never added to. **But nobody is to sign or to seal what they cannot see.** So regn says it. `regn write`, before the person commits, and every command that shows a statement say for each text that holds such a character how many it holds, and which, by their code points. The text itself is never changed. The list for this saying is no part of the format, and any release can correct it. Its first value: U+00AD, U+115F, U+1160, U+200B, U+2060 to U+2064, U+206A to U+206F, U+3164 and U+FFA0. The joiners U+200C and U+200D and the variation selectors are not on it, because words and signs need them.

**How the bounds are counted.** The object that is the whole text is level 1, and each object or array inside another is one level more: the opening of a ninth level is refused. An array is refused at the first byte of its 65th member. A string is refused at the character that makes the text that it stands for longer than 1,024 bytes; a key is a string, and is bound alike. A text that is empty, or holds white space only, is `not-json`.

**A character is one place.** A file is known to be UTF-8 before its form is read (section 7.11, step 1), so a reader of the form reads characters. Every fault of a character is named at the byte at which the character begins, and is known there. So a character of several bytes that crosses the bound of 1,024 is refused where it begins; and where that character is one of the list above, the file is `hidden-character`, because that row stands higher. **Of the three bounds, the one that the row names first wins at one place:** a member that is the 65th of its array and opens a ninth level is `too-deep`.

*Why no numbers:* no field needs one, and numbers are where JSON readers differ. *Why one spelling:* a text that can be written in two ways can be shown to a person in one and to a program in the other. **In a format that the reader knows, every key is one that the format defines.** That rule needs the fields, so its refusal, `unknown-key`, stands with them in section 7.11. *Why unknown keys are refused:* a reader that skips what it does not know can be made to show the opposite of what was written. A new field is a new version of the format (section 9).

regn does not change text in any way. It compares only fields that are ASCII, and shows the others as written, escaped for where they are shown.

### 7.4 What every statement has

| Key | Value | |
|---|---|---|
| `format` | `regn-statement-v0` | required |
| `kind` | `project`, `contribution` or `withdrawal` | required |
| `record` | The record id (section 7.9): the record that this statement belongs to. | required, except in a root |
| `speaker` | The public AUTHOR key of whoever says this: 64 lower-case hexadecimal digits. | required |
| `replaces` | A statement id (section 7.9): the statement whose place this one takes. | optional; not in a `withdrawal` |
| `of` | A statement id (section 7.9): the statement that a withdrawal ends (section 7.10). | required in a `withdrawal`; in no other kind of statement |

These six keys are **the envelope**. Section 9 says why they are set apart.

**`speaker` is what the text says, and regn treats it as that and no more.** It counts only when Prikk reports a signature by exactly this key on the patch that created the file. That check needs history and comes with RFC 003. The name alone makes no speaker, and neither does a signature by another key ([ADR 0003](../../docs/src/adr/0003-a-speaker-and-bases-for-every-statement.md)).

**`record` ties the statement to one record.** A statement counts in the record that it names and in no other, wherever its patch is copied.

**There is no key for a signature, for an identifier of the statement, or for the time of signing.** Prikk holds the first, the patch is the second, and nothing knows the third. A file that holds one of the keys `signature`, `signed_at` or `id`, at any depth, is refused with a refusal of its own, `names-what-prikk-knows`, whose sentence says so. No key of this format has one of these names.

### 7.5 Kind `project`, and the keys of a record

"This is the record of a project with this name, and these maintainer keys speak for it."

| Key | Value | |
|---|---|---|
| `name` | The project's name: 1 to 128 bytes. A label. | required |
| `maintainers` | 1 to 8 public MAINTAINER keys, each 64 lower-case hexadecimal digits, none twice. | required |
| `about` | One line, at most 512 bytes. | optional |
| `links` | From 1 to 4 links (section 7.8). A statement without links has no such key. | optional |

A `project` statement comes in two shapes, and a file that is neither is refused (`neither-root-nor-successor`):

| Shape | `record` | `replaces` | Meaning |
|---|---|---|---|
| **A root** | absent | absent | It begins a record. Its statement id is the record id. |
| **A successor** | the record id | the `project` statement that stands | It takes that statement's place: a new name, or new keys. |

**The rules for the keys of a record.** They are checked from 0.3.0 on (RFC 003), and they are part of what this format means.

| Rule | |
|---|---|
| K-1 | **A root counts** when one of the maintainer keys that it names sealed the block that holds it. |
| K-2 | **A successor counts** when it names this record, it replaces the `project` statement that stands, and a key in force sealed the block that holds it. |
| K-3 | **The keys in force.** At the block that holds the root: the keys that the root names. At every later block: the keys named by the `project` statement that stood when that block began. So a successor's keys are in force from the block after its own, and a successor cannot seal itself into the record. **Within a block, patches are taken in their order:** which `project` statement stands changes at the patch of a successor that counts, and the keys in force change at the next block. So of two successors of one statement in one block that the project sealed, the first counts, and the second replaces what no longer stands. |
| K-4 | **A seal is the project's** when a key in force at that block made it. A seal by any other key says nothing about the project, whatever keys a copy adopts. |
| K-5 | **A successor that does not count changes nothing.** Where the project sealed it and it names a `project` statement that no longer stands, the record has a fault (`replaces-what-does-not-stand`): the project sealed a change of its keys that has no effect. Where the project did not seal it, it is no fault, and it waits: a successor of the statement that stands is a proposal, and a successor of a statement that no longer stands is what would be that fault if the project sealed its block. |
| K-6 | **A `project` statement is ended only by a successor.** It cannot be withdrawn. Deleting the file of a `project` statement that counts or counted ends nothing, whoever sealed the deletion. **Where the project sealed it, it is a fault of the record** (`project-statement-deleted`): a record keeps the statements that name its keys. Where the project did not seal it, it waits, as every act does that the project did not seal (section 7.10), and the record has no fault by it. |

**The speaker of a `project` statement** is shown and judged like any speaker (section 7.4). It does not decide whether the statement counts. What gives a root and a successor their authority is the seal: a seal covers its block, and the block fixes the text.

**Where regn cannot tell** whether a key in force sealed a block, the answer is *not judged*, and never "no". That holds for whether a statement counts, and for whether the record has a fault: a fault that exists exactly where the project sealed a block is *not judged* where that seal is not judged. RFC 003, section 7.6, says what regn then does.

**What these rules accept as a risk.** Any one key in force can change the keys. Whoever steals one can name keys of their own, and a reader cannot tell that from an honest change. The way out is a new record and telling readers. Requiring more than one key, and a waiting time, are design question DQ-13.

**A second risk, found on 2026-12-30: a seal can come later.** Nothing in a history fixes which seals a block has, and whoever holds a key can seal an old block at any time (RFC 003, M-31 and M-32). A successor that replaces the statement that stands, and that no key in force sealed, is a proposal. It stays in the history. **If a key that was in force at its block seals that block later, it counts from the next block on:** the record changes backwards, and every later change of keys falls with it, because it then replaces a statement that no longer stood. A key that the record has since given up can do this, also in the hands of a thief. What limits it:

- Such a proposal gets into a project's history only inside a block that no key in force sealed. **A project's repository that adopts the keys of its record, and no others, never holds one.** The guide for maintainers is to say so.
- `regn check` names every successor that does not count, with what would make it count (RFC 003, section 7.6).
- No rule of this format takes such a proposal away again: what it would do was fixed when its block was made. Where one lies in a history and a key of that time is lost, the way out is a new record.

### 7.6 Kind `contribution`

"The subject did work of this kind for the project of this record."

| Key | Value | |
|---|---|---|
| `subject` | Who did the work (below). | required |
| `work` | The kind of work (section 7.7). | required |
| `about` | What the work was about: one line, at most 512 bytes. | optional |
| `period` | When, as the speaker says it: `YYYY`, `YYYY-MM`, or `YYYY-MM/YYYY-MM`. | optional |
| `evidence` | From 1 to 16 pointers (below). A statement without evidence has no such key. | optional |

`subject` is one of:

| `subject` | Meaning |
|---|---|
| `{ "is": "speaker" }` | The holder of the key that the statement names as its speaker says it about their own work. |
| `{ "is": "key", "public_key": "<64 hex digits>" }` | The holder of that AUTHOR key. |
| `{ "is": "unnamed" }` | Somebody whom this record does not identify. The speaker can replace the statement later, when that person has an identifier and wishes to be identified. |

**The speaker's own key is never given as a key.** `{ "is": "key" }` with the key that the statement names as its speaker would say what `{ "is": "speaker" }` says, in a form that reads as one person's word about another. It is refused (`bad-subject`). The owner accepted this rule on 2027-01-01.

*Why it is refused, and not read as the same:* a person who reads the file, and a program that is not regn, sees a key beside the work and takes the statement for a second person's word. The harm is that one form can be taken for the other. That a thing can be written in two ways is no harm by itself: a period of one month may be written `2026-03` or `2026-03/2026-03`, and neither misleads.

**The rule compares two keys, and nothing more.** regn cannot tell whether two keys have one holder. So a subject that is a key says which key the work is ascribed to, and never that its speaker is somebody else. People use the form for somebody else's work, and the pages may say so. No output of regn, and no page, says that regn knows the speaker and the subject of such a statement to be two people.

A fourth form, for an actor, comes with the RFC on actors and keys. Whether that form has a rule of this kind, for a speaker who names their own actor, is that RFC's to say: this rule decides nothing of it.

A pointer in `evidence` is one of `{ "is": "patch", "patch_id": "<64 hex digits>" }` and `{ "is": "link", "to": "<a link>" }`. regn follows no link. It shows a pointer as something that the speaker points to, and from 0.3.0 it says whether the repository holds a named patch.

**`period` has no day.** A month is enough to place work, and less to tell about a person.

### 7.7 Kinds of work

`work` is a word of lower-case ASCII letters, digits and `-`, at most 32 bytes. The list is **open**: regn keeps a word that it does not know and shows it as written, marked as not one of the core list. **The core list is part of this format** (section 9, rule 2): a statement that was signed with a word must go on meaning what it meant, and a word that entered the list later would give a meaning to statements that were signed before it had one. So nothing is added to the list of a format, taken from it, or changed in it. A later format may have another list. **The project keeps the list, by RFC, with each format:** the owner decided so on 2026-12-30 (OQ-14).

The core list of this format:

`code` · `review` · `design` · `documentation` · `translation` · `testing` · `triage` · `support` · `security` · `operations` · `community` · `mentoring` · `research` · `accessibility`

The reference page `kinds-of-work.md` gives one sentence for each and, where an established list has the same kind of work, names it there (requirement STD-1).

### 7.8 Links

A link begins with `https://` and at least one character more, is at most 512 bytes, and holds only the characters U+0021 to U+007E: printable ASCII, and no space. Anything else is refused (`bad-link`).

### 7.9 The identifier of a statement, and of a record

**A statement id is the id of the patch that created the file, a `/`, and the file's name without `.json`:**

```text
5057ef3ebf4c4654b8482faee0dd5a9dcd8c9efee2e53a1f1779afd23335fe6a/contribution-0000000000000003
```

**A record id is the statement id of the record's root:**

```text
ddf4de42ed8b7580fcd35717aae6f128bcf399357a3784d3a889c8045dcd66c4/project-0000000000000001
```

An id is written the same way in a statement file, on the command line, in a report and on a page. **regn never shortens one.** A reader compares a record id with what a project published, and a shortened id can be imitated.

A patch id is a hash over what the patch holds, the text that it wrote included (read: Prikk's data model). **So a record id fixes the root's text, and with it the keys that the root names: no other text can stand behind the same id.** The reverse does not hold. The same text, written again, is another patch with another id (measured), and so another record. The file's name is part of the id because one patch can create several statements.

A statement has an identifier only once its patch exists. A file that is not committed yet has none, and `regn write` says so.

### 7.10 Ending a statement: `withdrawal`, `replaces`, and removal

| End | Whose act | In the format |
|---|---|---|
| **withdrawn** | The speaker's; or the act of the key that the earlier statement names as its subject. | A statement of kind `withdrawal`: the envelope, and `of`, the id of the earlier statement. "The statement that I name no longer stands." |
| **replaced** | The speaker's. For a `project` statement, the project's (section 7.5). | A statement of the same kind as the earlier one, with `replaces` naming it. "This takes the place of the earlier statement that I name." |
| **removed** | The project's. | No statement. A patch deletes the file of a contribution, in a block that a key in force sealed. |

Which of these *counts* is decided from history, by the rules of RFC 003. They are stated here because they are part of what the format means:

- **A withdrawal counts** when the statement that it names is a contribution of the same record, and the key that it names as its speaker is the speaker of that contribution, or the key that the contribution names as its subject, and that key signed the withdrawal. **It needs no seal of the project to count.** It is the person's own word about their own statement, and it can only make regn show less.
- **What a withdrawal cannot end.** In this format it ends a contribution and nothing else. A `project` statement is ended only by a successor (K-6). A withdrawal cannot be withdrawn: whoever withdrew by mistake writes the contribution again.
- **A replacement of a contribution counts** when it names the same record and the same speaker as the earlier statement, and that key signed it. The new statement is then judged like any other: it is acknowledged only when the project seals it.
- **A removal** ends the project's acknowledgement of a contribution. It says nothing in the speaker's name, and regn shows it as the project's act.
- **An ending is final.** Nothing brings an ended statement back: not the removal of the withdrawal that ended it, and not the removal of the statement that replaced it. Whoever wants it said again writes it again.

A deletion of a contribution's file in a block on which a copy holds no seal by a key in force is not a removal, and it is no fault: it waits, as a proposal, and the statement keeps its standing. **Only what the project sealed is the record's**, for a deletion as for an edit and a move. Where regn cannot tell whether a key in force sealed the block, the statement is *not judged* (RFC 003, section 7.6, which also says how the project settles a fault).

### 7.11 The rules of a record

| Rule | Checked in |
|---|---|
| R-1. Under `.regn/` there is `statements/` and nothing else. Every entry in it is a plain file with a permitted name. | 0.2.0 |
| R-2. Every file follows the strict form and has an envelope of the right shape. A file in a format that this regn knows has the keys of its kind of statement, and no other. | 0.2.0 |
| R-3. A statement file was created by one patch and never edited or moved. A deletion is a removal, a proposal that waits, or, for a `project` statement whose deletion the project sealed, a fault (sections 7.5 and 7.10). | 0.3.0, RFC 003 |
| R-4. The root counts (K-1), and from its block on exactly one `project` statement stands at every block (K-2 to K-6). | 0.3.0, RFC 003 |
| R-5. Every statement id that a file names leads to a statement of the same record that history created before it, and of the right kind: `of` names a contribution, and `replaces` names a statement of the same kind as the file itself. | 0.3.0, RFC 003 |

A file in a format that this regn does not know breaks no rule by that. It is reported as "written in a format that this regn does not know", with the format's name. regn holds it to the strict form, reads its envelope, and reads nothing more (section 9). **A key of the envelope that such a file does not have is no refusal:** `missing-key` is for a format that this regn knows, and this regn does not know what a later format requires. `{ "format": "regn-statement-v999", "kind": "withdrawal" }` is read as an envelope that names no speaker and no statement, and it ends nothing.

**The refusals of the fields.** A file that follows the strict form of section 7.3 is refused when one of these holds. The rows marked *every file* hold whatever the format is: they are the shape of the envelope. The others hold for a file in a format that this regn knows.

| What is wrong | Refusal id | Holds for |
|---|---|---|
| `format` is absent, or is not a text of the shape `regn-statement-v` and digits. | `bad-format` | every file |
| `kind` is absent or is not a text. In a format that this regn knows: it is not a kind of statement that the format defines. | `unknown-kind` | every file |
| `record`, `replaces` or `of` is present and is not a statement id: 64 lower-case hexadecimal digits, a `/`, and a file's name without `.json`. | `bad-statement-id` | every file |
| A public key is not 64 lower-case hexadecimal digits: `speaker`, where it is present, in every file; a member of `maintainers` and the `public_key` of a subject, in a format that this regn knows. | `bad-public-key` | every file, for `speaker` |
| An object holds a key named `signature`, `signed_at` or `id`, at any depth (section 7.4). | `names-what-prikk-knows` | a known format |
| A `project` statement is neither a root nor a successor: it has one of `record` and `replaces` without the other (section 7.5). | `neither-root-nor-successor` | a known format |
| A key that the format requires of this kind of statement, at the top of the file, is absent. Inside a subject or a pointer, a missing key is the refusal of that object's form. | `missing-key` | a known format |
| A key is present, in the file itself or in a subject or a pointer, that the format does not define at that place for this kind of statement: a key that nothing defines, or one that belongs to another kind of statement, such as `replaces` in a withdrawal or `of` in a contribution. | `unknown-key` | a known format |
| `maintainers` is not an array, is empty, holds more than 8 keys, or holds one twice. | `bad-maintainers` | a known format |
| `name` or `about` is not a text, is empty, or is longer than its bound. | `bad-text` | a known format |
| A link breaks section 7.8, in `links` or in a pointer of `evidence`. | `bad-link` | a known format |
| `links` is not an array, is empty, or holds more than 4 links. | `bad-links` | a known format |
| `subject` is not an object of one of the three forms, or has the form `key` with the key that the statement names as its speaker (section 7.6). | `bad-subject` | a known format |
| `work` is not a word of the permitted characters and length. | `bad-work` | a known format |
| `period` has none of the three shapes, names a month outside 01 to 12, or ends before it begins. | `bad-period` | a known format |
| The `patch_id` of a pointer of `evidence` is not 64 lower-case hexadecimal digits. | `bad-patch-id` | a known format |
| `evidence` is not an array, is empty, holds more than 16 pointers, or holds a pointer that is not an object of one of the two forms. | `bad-evidence` | a known format |

**The narrower id wins.** A value that has a form of its own gets the id of that form wherever it stands: a public key inside a subject is `bad-public-key` and not `bad-subject`; a link inside a pointer is `bad-link` and not `bad-evidence`. `bad-subject` and `bad-evidence` are for an object of the wrong form: an `is` that the format does not define, or an object that lacks the key which its form needs.

**Which keys a subject or a pointer defines.** `is`, and the key of the form that `is` names: `public_key` for `key`, `patch_id` for `patch`, `to` for `link`, and none for `speaker` and `unnamed`. Any other key in it is an unknown key: `{ "is": "speaker", "public_key": … }` is `unknown-key` whatever the value is, and so is a `patch_id` in a link. **A row on the form of a value holds for a key where the format defines that key.** Where `is` is absent, is not a text, or names no form of the format, the object has no form and defines no key: it is `bad-subject` or `bad-evidence`, and no key in it is an unknown key. `names-what-prikk-knows` holds at any depth, there too.

**A key is unknown only in an object that the format defines:** the file itself, and a subject or a pointer of a form of the format. Where the format defines a text or a list and another value stands there, an object among them, that value has the wrong type: it gets the id of its field, at the value, and no key inside it is an unknown key. So `"evidence": { "is": "patch", … }`, written without its brackets, is `bad-evidence`, and not an unknown key `is`; `"name": { "x": "y" }` is `bad-text`; an object among `links` is `bad-link`; and a `patch_id` that is an object is `bad-patch-id`. The file is refused either way. The id is for the person who wrote it, and it names what they got wrong. `names-what-prikk-knows` holds inside such a value as well.

**The order.** A file gets one refusal: the first that arises in this order.

1. The entry and its bytes: `not-a-plain-file`, `stray-file`, `bad-file-name`; then `too-large`, `not-utf-8`, `byte-order-mark`. The size comes first, so that a reader never reads more than 16,385 bytes of a file to refuse it: a file that is too large and is not UTF-8 either is `too-large`.
2. The strict form, read from the start of the text: the first byte at which a reader can know that a rule of section 7.3 is broken. Where two rules are broken at the same byte, the row that stands higher in the table of section 7.3 wins. So a number in any field is `not-a-text-value`, and never a refusal of that field.
3. The fields, in the order of the table above. Where a row concerns the members of a list, the first member that breaks it. Where one row is broken at several places, the first of them in the text.

**The place of a refusal of the fields.** A report gives it as a line and a column (section 6.3), so every reader must name the same one.

| What breaks the row | The place |
|---|---|
| A key that may not stand there: `unknown-key`, `names-what-prikk-knows`; and for `neither-root-nor-successor`, the one of `record` and `replaces` that is there. | The key. |
| A key that is absent: `missing-key`; `bad-format` and `unknown-kind` where the key is not there; a subject or a pointer without `is`, or without the key of its form. | The opening brace of the object that lacks it. |
| A value of the wrong form or of the wrong type, an `is` that names no form among them. | The value. |
| A list that is empty. | The list. |
| A list with too many members. | The first member too many. |
| A list that holds a member twice. | The second of the two. |
| A subject that is the speaker's own key. | The value of `public_key`. |

A value is named at its first byte, and a key at its opening quote.

The bounds of section 7.3 are wider than the bound of any field of this format. A reader holds to them before it knows the fields, and for a file in a format that it does not know. A file that goes beyond one of them is refused in step 2: a text of 2,000 bytes in `about` is `too-long`, and not `bad-text`.

One refusal is enough to refuse a file. In the set of prepared files, every file that must be refused names the one id that it must get, and every id has at least one file.

### 7.12 The crates

| Crate | Holds | Depends on |
|---|---|---|
| `regn-json` | A reader and a writer for JSON: values with their place in the text, a duplicate key refused, bounds on size and depth. It serves statement files here and Prikk's reports in RFC 003. | nothing |
| `regn-model` | The vocabulary as types: a statement, its kinds, a subject, a kind of work, a period, a public key, a patch id, a statement id, a record id. The rules K-1 to K-6 as functions with no input and no output of their own. | nothing of regn |
| `regn-record` | The strict form on top of `regn-json`; the envelope; the fields of each kind; the rules R-1 and R-2; the refusal ids; the writer; the look at a working copy's `.regn`, for reading and for putting a file into it. | `regn-json`, `regn-model` |
| `regn` | The commands. | all of them |

`regn-json` stands in the [architecture](../../docs/src/design/architecture.md), section 5, and in the table of layers of RFC 001.

**Two readers, kept apart.** Prikk's reports are ordinary JSON, with numbers and with every escape. The strict form is for statement files only. `regn-json` reads JSON; `regn-record` puts the strict form on top.

**The writer has one layout:** two spaces of indentation, the keys in the order of this RFC, a line feed at the end of each line and of the file. Every object and every array is written with one member on each line; the examples of section 6.1 were typed by hand, and are laid out more tightly. **The reader does not ask for that layout.** A person may edit a file before committing it, and white space carries no meaning.

**The writer has two spellings of a string, and its caller chooses.** For a statement file: `\"`, `\\`, and every other character as itself, which is the one spelling of section 7.3. For a report: the same, with every character outside U+0020 to U+007E as an escape of JSON, so that what regn prints for programs is ASCII (section 6.3). A character below U+0020 cannot stand in JSON as itself and is an escape in both; no statement holds one.

**One crate knows where a record is.** `regn-record` reads the folder `.regn` and puts a file into it, so that `regn check` and `regn write` look at it in one way (section 7.1).

**The random part of a file's name** comes from the standard library's randomly keyed hasher. It needs to be unlikely to repeat, not secret.

**A public key is one type** everywhere in the program, compared as 32 bytes. No code compares a key id.

## 8. Data, state and lifecycle

| Moment | What exists | Who can still change it |
|---|---|---|
| `regn write` has run. | A file in the working copy. | The person: edit it, delete it. |
| The person has committed. | A patch on their machine, with the signature of their AUTHOR key beside it. | The person, with Prikk, while nobody else holds it. |
| A maintainer has sealed it. | A block in the record. | Nobody. A correction is a replacement; an ending is a withdrawal or a removal. |
| Someone has fetched the record. | A copy that the person does not control. | Nobody, ever. |

For a record itself:

| Moment | What exists |
|---|---|
| A maintainer has written, committed and sealed the root. | A record id. Nobody else knows it yet. |
| The project has published the record id. | A way for readers to tell this record from any other. |
| A successor was sealed by a key in force. | The same record id, with other keys from the next block on. |

## 9. Compatibility and migration

1. **A statement names its format, and a reader judges exactly the formats it lists.**
2. **A new field, a new kind or a changed meaning is a new format:** `regn-statement-v1`, and so on. Nothing is added to a format after its release.
3. **Old statements are never rewritten.** They are signed. The way forward for an existing record is that newer versions of regn go on reading the old format.
4. **The envelope outlives every format.** Every later format is a JSON object in the syntax of section 7.3 that carries the keys `format`, `kind`, `record`, `speaker`, `replaces` and `of` with the meanings of this RFC. A reader that meets a format it does not know still reads the envelope. So an older regn honours a withdrawal that a newer one wrote, says of a statement that it was replaced "by a statement in a format that this regn does not know", and never goes on showing what its speaker ended. **For the keys of a record, an older regn says less.** A `project` statement in a format that this regn does not know is read by its envelope: with `record` and `replaces` it has the shape of a successor. **regn cannot tell whether it counts.** It reads nothing of the file beyond its envelope, so it cannot tell whether a regn that knows that format refuses the file; and it does not know what that format asks of a successor. So where such a statement names this record, and the project's seal on its block is present or *not judged*, whether it counts is *not judged*, whatever it replaces. From its own patch on, regn does not know which `project` statement stands, and it judges no act that hangs on that; from the next block to the end, the keys in force are *not known*. regn says so: it never goes on taking the old keys as the project's, and it never takes the new statement for one that counts. Where the project's seal on its block is absent, the statement does not count. **What an older regn says here rests on two promises about every later format,** and a later format is checked against both. *The first:* no format lets a `project` statement count without a seal, on its own block, by a key that was in force when that block began. K-3 and K-4 say in every format what the project's seal is, and that a successor cannot seal itself into the record. It is section 7.10 again: only what the project sealed is the record's. Without this promise a file alone, which anyone can add to a copy, would make the keys of a record not known. *The second:* in every format, the keys in force of a record change, and a record ends, only through a statement of the kind `project` that names the record in `record` and the statement whose place it takes in `replaces`. So after a statement of another kind, or a `project` statement of another shape, in a format that it does not know, an older regn goes on judging by the keys that it knows, and is right to. Both promises were written on 2026-12-30, after this RFC was accepted. They limit every later format, and the owner decides on them (section 14).
5. **`regn-statement-v0` is the first format, and it is a trial.** Like every format it is never added to after its release: what phase 1 teaches is to become `regn-statement-v1`. **That step is the owner's to decide, by name:** no format takes the place of another because a number or a plan says so ([ADR 0021](../../docs/src/adr/0021-every-release-is-named-and-no-number-decides.md)). What is not yet promised is how long `v0` is read. regn keeps reading it for as long as any record that the project knows of holds it. From decision point 1 on, every released format is read for good (requirement OPS-5).
6. **A set of prepared files defines each format** (section 12) and is kept for every format, so that an old statement is always tested against a new reader.

## 10. Security and privacy

| Threat | What this RFC does |
|---|---|
| T-2: a false speaker | The statement names its speaker's key (section 7.4), and the name counts only with that key's signature. A name without the signature, and a signature without the name, make no speaker. |
| T-22: the keys of a copy taken for the project's | The root names the project's keys, and the rules K-1 to K-6 say which seal is the project's. |
| T-23: a statement moved into another record | `record` (section 7.4). The record id fixes the root's text. |
| T-25: a key of a record stolen or lost | The keys change only by a successor that a key in force sealed (K-2). The risk that remains is stated in section 7.5. |
| T-6: a statement changed after the fact | The rule R-3 is defined here and checked in RFC 003. |
| T-11, T-14: a person shown without agreeing; regret | `subject` holds no name. Free text is two short lines. The file's name means nothing. `regn write` shows everything and says what will be permanent, before anything is committed. |
| T-12: harm by text | Text fields are short, one line, and without the characters of the list of section 7.3. A character that shows nothing is accepted, and `regn write` says that it is there. What remains is answered by acceptance and moderation, in later RFCs. |
| T-16: hostile input | Bounds on size, depth and length; a strict reader that refuses instead of repairing; no number to overflow; an entry that is not a plain file is never opened; every file of the set of wrong files must be refused without a panic. |
| T-17: a key exposed through regn | `regn write` and `regn check --files-only` start no process. A test holds that. The person gives their public key; regn does not ask Prikk for it. |

**Two limits, stated.**

- A statement puts a public key into a public record beside a kind of work: its speaker's always, and its subject's where the subject is a key, whether or not that key's holder agrees. A key is not a name, and pages do not show a statement with its subject until the subject accepts. The record itself is readable by anyone who fetches it. The reference says so where it describes `speaker` and `subject`.
- A person depends on the project for a withdrawal to reach the readers of the project's record: a maintainer must seal it. `regn write withdrawal` says so.

The [threat model](../../docs/src/design/threat-model.md) carries these controls under T-2, T-11, T-16, T-22, T-23 and T-25.

## 11. Operation

Nothing for an operator. For a person: a new guide, "A first record", with the commands of both regn and Prikk, each run. It shows where a project publishes its record id.

## 12. Tests and checks

- **The set of prepared files.** Under `regn-record`, one folder for each format: files that must be accepted, and files that must be refused, each with the refusal id that it must get. **Every refusal id has at least one file that must get it:** those of sections 7.1 and 7.2, of the table of section 7.3, and of the table of refusals in section 7.11. The rules that need history cannot be broken by a file alone. K-1 to K-6 are tested as functions here. R-3 to R-5, and what counts in section 7.10, are built and tested in RFC 003. *holds: CAP-4, SEC-4.*
- **One spelling.** For every text that the writer can write, exactly one sequence of bytes is accepted as that text. A property test over generated inputs. *holds: SEC-4.*
- **Written, then read.** Whatever `regn write` writes is accepted by the reader and means what was asked. A property test over generated inputs. At the far end of the bounds it refuses what would be too large (section 6.2): a test holds one statement that is refused so, and one just below the bound that is written and read. *holds: CAP-3.*
- **The envelope.** Files in a made-up later format, `regn-statement-v999`, with keys that this regn does not know: a withdrawal among them is read as a withdrawal of the statement that it names, and a statement that replaces another is read as replacing it. *holds: OPS-5, PRV-7.*
- **Characters that show nothing.** For each character of the list of section 7.3 for saying, a text that holds it is accepted, written unchanged, and said to hold it; a joiner and a variation selector are not said. For the message of section 6.4: an argument with a zero width space, with a letter of another script, and with a control character, each with its exact output.
- **The rules for keys.** K-1 to K-6 are tested as functions, over prepared sequences of blocks: a root that no named key sealed; a contribution in the root's own block; a successor sealed by a key that is not in force; a successor sealed by the key that it introduces; two successors of one statement, in two blocks and in one; a seal by a key that was in force earlier and is no more; a deleted file of the `project` statement that stands, in a block that the project sealed and in one that it did not; a block whose seal is *not judged*; a successor in a format that this regn does not know, under each of the three seals, and after it in the same block a successor that this regn can read. *holds: SEC-13.*
- **No panic.** The reader is run over mutated and truncated files; it must refuse or accept, and never stop the program. *holds: SEC-4.*
- **No process.** The lint of RFC 001 holds that no code of these crates starts a process. Beside it, a test of the built program runs `regn write` and `regn check --files-only` with a search path that holds one program, a stand-in named `prikk` that leaves a mark when it is started; the test fails if the mark is there. That test runs on Unix: a stand-in that Windows starts must be a built program. The lint holds on every system. *holds: SEC-1.*
- **Not a plain file.** A link, a socket and a folder at the place of a statement file are each reported and never opened. A named pipe is refused by the same row; the standard library of the lowest Rust version makes none, and a test starts no program of the system to make one. `regn write` refuses where `.regn` is a link. *holds: SEC-4.*
- **What cannot be read.** A file and a folder that the system does not let regn read are each `not-read`: never a refusal, and never a pass. Where the test runs with rights that read everything, it says that it did not run. *holds: SEC-4, UX-5.*
- **Upper and lower case.** `.regn/Statements` is a stray entry on every system, and `regn write` writes nothing into it. *holds: SEC-4.*
- **The outputs of the check are ASCII.** With entries whose names hold U+001B, U+007F, U+009B, U+202E, U+2028 and a letter outside ASCII: every byte of both outputs of `regn check --files-only` is a line feed or lies within 0x20 to 0x7E, and the report, read as JSON, gives each name back. *holds: SEC-4.*
- **The words.** A test fails if the output of this release holds *sound*, *valid* or *verified*. *holds: EV-4, UX-1.*
- **The permanence notice.** A test holds that `regn write` prints its five parts in order, the sentence about typed words wherever a statement holds any, and the extra sentence for each of the three statements of section 6.2. *holds: PRV-1, PRV-5, PRV-7.*
- **`missing_docs` in a library.** A public item of `regn-model` without documentation fails the gate `lint`: one more planted fault beside those of RFC 001.

## 13. Alternatives considered

| Alternative | Why not |
|---|---|
| **No field for the speaker:** the speaker is whoever Prikk reports as the signer. | The first version of this RFC. Prikk keeps a signature beside the patch, outside its id and outside the seal, and names one signer of several. Whoever passes a copy on could become the speaker of somebody else's sealed statement, and with `"subject": { "is": "speaker" }` the contributor that a project acknowledged. |
| **The speaker as a key id.** | A key id is a label: anyone can sign under any id. |
| **A change of keys that counts when its block carries the seals of several keys.** | Examined and measured on 2026-12-30 (RFC 003, section 3.6). Prikk can do it: two holders who seal the same proposal make one block, and their seals unite. But the second seal comes after the block exists, and nothing fixes when. The change would wait inside the history while blocks are built on it, and when the last seal came, every block after it would be judged anew. A proposal that the holders gave up would wait for ever, for whoever later holds enough keys of that time. And sealing a proposal is the same act as accepting any work, so a holder could agree to a change of keys without seeing it. With one key, writing a change and giving it authority are one act: the seal that makes the block. A rule with several keys needs an act of agreement that has a place in the history (section 14). |
| **No `record` field:** a statement belongs to the repository that holds it. | A repository has no identity in Prikk. One maintainer who keeps two projects with one key could move a statement from one to the other, and a fork would carry the original's acknowledgements as its own. |
| **The project's keys are the ones a copy adopts.** | They differ in every copy. [ADR 0016](../../docs/src/adr/0016-a-record-names-its-own-keys.md). |
| **A random identifier of the record**, written into the root. | An imitation could carry the same identifier with other keys. The id of the root's patch cannot be imitated. |
| **`\uXXXX` and the other escapes of JSON.** | They give a text two spellings. Every character that needs an escape to be visible is refused anyway. |
| **Refusing the joiners U+200C and U+200D.** | Several languages need them. No text is compared for identity. |
| **TOML** for statement files. | Pleasant to read. But regn must read JSON in any case, since Prikk's reports are JSON; a second syntax doubles the reading code, and TOML's is much the larger. |
| **A general JSON library.** | It is well tested. It would be the program's first dependencies, and its usual way of reading lets a repeated key pass in silence, which is exactly what must be refused. The strict form is small enough to read with code of regn's own, proven by the set of prepared files. Entered in the ledger of what was turned down, with this reason. |
| **Tolerating unknown keys.** | Section 7.3. |
| **One file that holds all statements.** | Every new statement would edit that file. A statement would no longer be "what one patch wrote", and two people would collide on every change. |
| **Names that describe the content.** | Section 7.2. |
| **A replacement as a kind of its own**, wrapping the new content. | One more level for no gain. |
| **Days in `period`.** | Section 7.6. |
| **A statement id made by regn**, written into the file. | It could be copied and could lie. The patch id is Prikk's, and is the same in every copy. |
| **A withdrawal that counts only when the project seals it.** | The person's own word about their own statement would depend on somebody else wherever regn can read it. A withdrawal can only make regn show less, so it needs no second party. |
| **regn remembers the person's key**, in a file or a variable, so that `--speaker` need not be typed. | Convenient, and a remembered key is wrong after a change of machine or of key. Left out of the first format; section 14. |

## 14. Risks and open questions

| | Who decides | By |
|---|---|---|
| **A patch with a replaced or an added signature must be refused by the rule of section 7.4.** **Measured on 2026-12-29** with a test tool of regn's own, on Prikk 0.72.0 (RFC 003, section 3.5): the rule held in every case. This no longer blocks acceptance. | The architect, from RFC 003, item V-1. | Done |
| **Any one key in force can change the keys of a record** (section 7.5, RR-11). Accepting this RFC accepts that risk for the first format. **A seal that comes later can make an old proposal count** (section 7.5, RR-12): that risk comes from Prikk and not from this rule, and it belongs to the choice of Prikk history. **The owner accepted both on 2026-12-30:** the first for this format, the second until Prikk ends it. | The owner (OQ-16, OQ-1). | Done |
| The core list of kinds of work, and who keeps it. **Decided on 2026-12-30:** the project keeps it, by RFC, with each format (section 7.7). | The owner (OQ-14) | Done |
| Whether typing `--speaker` and `--record` each time is acceptable to people, or regn should remember them. | The architect, from the first records. | 0.3.0 |
| Whether `{ "is": "unnamed" }` is the right way to acknowledge someone who has no identifier yet, or whether the RFC on actors and keys finds a better one (design question DQ-6). | The architect | The RFC on actors and keys |
| Whether the bounds of section 7.3, and its list of refused characters, are right. They are first values. | The architect, from use. | Decision point 1 |
| **Characters that hide without being control characters.** **Closed on 2026-12-30.** The list of section 7.3 stays: such a character can be ordinary text, and the format refuses none of them. regn says where a text holds one, so that nobody signs or seals what they cannot see (section 7.3). The message for an unknown argument shows every character outside printable ASCII as an escape (section 6.4), which answers RFC 001's open point: the two lists differ. | The architect | Done |
| **Whether the first format already asks for the seals of more than one key to change the keys.** **Examined on 2026-12-30: no, and not in that shape in any format** (section 13). What is sound is agreement as statements in the history: the successor in one block, and each further holder's agreement as a statement of its own in a later block, which that holder seals. The change counts from the block after the last agreement that it needs, if the statement that it replaces still stands there. Every step then has its place in the history, and every block needs one seal, as today. That is a new kind of statement and a number in the `project` statement, so it is a change of the format. The architect recommends it as the change of format that the development plan asks for before decision point 1, in an RFC of its own, and rule K-2 as it stands for this first format. **The owner decided so on 2026-12-30.** [RFC 004](../proposed/004-agreement-of-several-keys.md) is that RFC, proposed. **It finds that the sketch of this row is less sound than it reads here:** a statement is a key's own only by a seal, and a seal has no place in the history. It designs the best rule on that ground, which differs from the sketch (the seal on the successor's block is no agreement; an agreement names its key and stands alone in its block), and says what that rule cannot give. | The owner (OQ-16). The RFC on agreement is the architect's: RFC 004. | Done for this format. RFC 004: before decision point 1 |
| A waiting time, and a way to end a record (design question DQ-13). By the second promise of section 9, rule 4, a way to end a record is a `project` statement that takes the place of the one that stands. | The architect | The RFC on actors and keys |
| **What an older regn may take as true of every later format** (section 9, rule 4). Two promises carry what regn says of a `project` statement in a format that it does not know. The architect wrote them on 2026-12-30, after the acceptance, and built the rules for keys on them. | The owner ([OQ-18](../../docs/src/project/open-questions.md)) | Before the first release that judges the keys of a record |

Two questions that the first version left open are answered by the measurement of 2026-12-28: one patch can create several statement files, and the statement id carries the file's name for that reason; and a move is reported as `rename-path` with both paths.

## 15. Acceptance criteria

1. Every file of the set that must be accepted is accepted, and every file that must be refused gets exactly its refusal id.
2. Every refusal id of sections 7.1 to 7.3 and of section 7.11 has a file in the set that must get it, and the order of section 7.11 decides between two rules that one value breaks.
3. `regn write` writes each kind of section 6.2, prints the five parts and the extra sentences, refuses what section 6.2 says it refuses, and starts no process.
4. `regn check --files-only` behaves as section 6.3 says, for people and for programs, the message for an unknown argument as section 6.4 says, and the help as section 6.5 says.
5. The rules K-1 to K-6 pass the prepared sequences of section 12.
6. The test of the envelope passes.
7. The reference pages `record-format.md` and `kinds-of-work.md` exist and say what was built, and [Concepts](../../docs/src/design/concepts.md) agrees with them.
8. The guide "A first record" exists, and every command in it was run.
9. `Cargo.lock` still holds only the workspace's own crates.

## 16. Boundaries of the implementation

**The builder decides:** the internal types of the reader; the wording of sentences, within the glossary and with the architect's review of each; how the set of prepared files is laid out on disk.

**Not the builder's to decide:** any rule of section 7; a refusal id; the names of commands and options; the fields of the report for programs (section 6.3); the envelope; adding a dependency.

## 17. Release

**0.2.0, "a statement on paper".** The changelog says plainly that this release checks the form of files and nothing about who signed them, and that the format is `v0`, a trial that a later format is to replace.

## 18. History of this RFC

| Date | Change |
|---|---|
| 2026-12-28 | Proposed, as a first version. |
| 2026-12-28 | Second version, before the first publication, after a review and a second measurement. A statement names its speaker's key and its record. A record has a root that names its maintainer keys, and rules for changing them (K-1 to K-5). The strict form gives a text one spelling, counts in bytes, and lists the refused characters. The envelope is set apart and outlives a format. Removal is added as the project's way to end a statement. A withdrawal counts without the project's seal. An entry that is not a plain file is a fault. `regn write` takes `--speaker`, `--record` and `--maintainer`. Ids are never shortened. The two questions that blocked acceptance were answered by measurement; one new measurement blocks it. |
| 2026-12-28 | After two further reviews, before the first publication. **The rules for keys:** a root and a successor count by their seal alone, and their speaker is judged like any other; the root's keys are in force at the root's own block; a `project` statement is ended only by a successor (K-6); "does not count" and "fault" are told apart (K-5). **The form:** a refusal id for every rule, `not-json` and `bad-patch-id` among them; an order that gives each file one refusal; the envelope is held to its shape in every format; `of` stands in the table of the envelope; a withdrawal ends a contribution and nothing else. **The rest:** the fields of the report for programs (section 6.3); what "no record here" means while regn reads no history; the pointer to a patch is `patch_id`, so that no key is named `id`; `v0` is a trial that is replaced and never added to; `regn write` says that a name in typed words stays; the placeholder of `--work` is `WORK`. |
| 2026-12-29 | One open point is added to section 14, from the building of RFC 001, which uses the list of refused characters for a message of the command: characters that hide without being control characters are not on the list. Nothing else is changed. |
| 2026-12-29 | One open point of section 14 is changed: whether the first format asks for the seals of more than one key to change the keys is now to be designed and measured before this RFC is accepted. The architect had held that such a rule waits for Prikk; measurement M-5 of RFC 003 says that it may not. Nothing else is changed. |
| 2026-12-29 | The open point on a replaced or an added signature is closed by measurement (RFC 003, section 3.5). Nothing in the design is changed. |
| 2026-12-30 | **The rule for changing the keys is examined** (OQ-16), with a measurement (RFC 003, section 3.6). Several seals on one block are refused as an alternative (section 13). A second risk is named in section 7.5: a seal that comes later can make an old proposal count. The open point of section 14 is answered with a recommendation: one key for this format, and agreement as statements in the history as a later change of the format. No rule of this RFC changes. |
| 2026-12-30 | Section 7.10 follows RFC 003: a deletion that the project has not sealed is a proposal and no fault. Nothing else changes. |
| 2026-12-30 | **The open point on characters that show nothing is closed.** The format's list stays; regn says where a text holds such a character (section 7.3); the message for an unknown argument escapes everything outside printable ASCII (new section 6.4); section 12 names the tests. With this, no open point that this RFC's acceptance waits for is the architect's. |
| 2026-12-30 | Two sentences from a review of the owner's open questions. Section 7.1 recommends a repository for the record alone, for every project. Section 7.7: a word of the core list is never given another meaning. No rule of the format changes. |
| 2026-12-30 | A second review of the same day corrects the first. Section 7.1: the history of a record is kept apart from that of code; whether by a repository or by a branch of its own is measured later, because a record in another repository cannot be checked against the patches it points to. Section 7.7: the core list is part of the format, by rule 2 of section 9. Section 14: the risk of a late seal comes from Prikk and belongs to the choice of Prikk history. |
| 2026-12-30 | **Accepted by the owner.** With it the owner answered the four questions that it waited for: statements live in Prikk history (OQ-1); any project may keep a record from the start (OQ-2); the project keeps the core list of kinds of work, with each format (OQ-14); one key is enough to change the keys in this format, with the risk accepted (OQ-16). Section 14 says so in each row. The file moved from `proposed/` to `accepted/`. No rule changes. |
| 2026-12-30 | **After acceptance, while its handoff was written: what could not be built as written is made exact.** New: the form and the order of options, and the folder that regn takes as the root (section 6.2); the result where there is no statement file, which is no pass, and when the exit code is 0 (section 6.3); the help text of 0.2.0 (section 6.5). Changed: `too-large` now comes before `not-utf-8` and `byte-order-mark` in the order of refusals, so that a reader never reads a whole file of any size to refuse it (section 7.11). The report for programs follows the rules of RFC 003's report: a field `result`, and every field always there, with `null` for no value (section 6.3). Made exact: patches within a block are taken in their order (K-3); which entry under `.regn` gets which refusal (section 7.1); how the bounds of the strict form are counted (section 7.3); what a link may hold (section 7.8); the writer's layout (section 7.12); where two sayings of `regn write` stand, and that no file stays when its notice could not be printed (section 6.2); the test of no process (section 12). Section 7.7 no longer calls the core list proposed. No field, no kind and no refusal id changes. |
| 2026-12-30 | **After the first reading of the two base crates by a reviewer who did not build them: seven places are made exact.** *Section 7.5:* K-6 and section 7.10 contradicted each other. K-6 called every deletion of a `project` statement's file a fault of the record; section 7.10 says that only what the project sealed is the record's. Section 7.10 is the rule: the deletion is a fault where the project sealed it, and waits where it did not. And *not judged* holds for whether the record has a fault, as it holds for whether a statement counts. *Section 7.3:* a character is one place, the byte at which it begins; of the three bounds the one named first wins at one place; `not-a-text-value` is for the place where a value must stand. *Section 6.3:* a line ends at a line feed. *Section 9:* a successor in a format that this regn does not know leaves the keys in force not known. *Section 12* follows. No field, no refusal id and no fault id changes. |
| 2026-12-30 | **After the second reading: section 9, rule 4, says less about the keys.** The sentence that the first reading brought in said that a `project` statement in a format that this regn does not know "counts by the same seal as any successor". This regn cannot tell that: it does not read the file beyond its envelope, and it does not know what a later format asks of a successor (section 14 holds one that asks for more). Whether such a statement counts is now *not judged* where the project's seal on its block is present or not judged, and the keys are not known from the next block, without an exception. Where that seal is absent it does not count, **by a promise about every later format that is new in words: no format lets a `project` statement count without the project's seal on its own block.** Two sentences of section 7.5 are made exact: K-5 says what waits, and "where that seal is not judged" is written out. No field, no refusal id and no fault id changes. |
| 2026-12-30 | **After a third reading, which approved the two base crates on conditions.** *Section 9, rule 4:* the promise about later formats names what it means in its own words (a seal, on its own block, by a key that was in force when that block began), and a second promise stands beside it, on which the rules for keys rested without saying so: the keys of a record change, and a record ends, only through a `project` statement with `record` and `replaces`. Both are the owner's to decide (section 14, OQ-18). *Section 7.11:* an empty list of links or of evidence is refused. The RFC did not say; an empty `about` and an empty list of maintainers are refused already, the writer never writes an empty list, and one meaning keeps one spelling. No refusal id is new. |
| 2026-12-30 | Section 14 points to RFC 004, the RFC on agreement by several keys, which is proposed, and says what that RFC found about the sketch of that row. No rule changes. |
| 2026-12-31 | **After the development team's reading before unit 03, which brought 29 questions: what the RFC did not say, or said in two ways, is made exact.** *What regn cannot read* (sections 6.3, 7.1): a fourth result, `not-read`, for an entry and for the whole; it is no refusal and no pass. *A refused entry where there is no statement file* (section 6.3): it is listed, and the result is `not-in-order`; `nothing-checked` is for no entry at all; a statement file is a plain file under `statements/`, whatever its name. *Upper and lower case* (section 7.1): regn lists folders and compares names byte for byte, on every system. *The places of refusals*, *the keys that a subject or a pointer defines*, and *the first of several places* (section 7.11). *An unknown format without keys of the envelope* is read as an envelope (section 7.11). *The speaker's own key as a subject* is refused (sections 7.6, 7.11): it had two spellings. *`regn write`* (section 6.2): what a value is; the four ways of not being understood, an option given twice among them, which the RFC had called refused; a value gets the id that a file would get which held it; a statement that would be too large is refused, which the RFC's own promise needed; the folders of a failed run are taken away, and exit code 1 no longer promises more than regn can keep; part 5 names one command of Prikk, word for word. *The report* (section 6.3) is ASCII, counts four things, and gives `format` only where it has the shape of a format's name; a path is shown whole. *The tests* (section 12): a socket in place of a named pipe; the test of no process on Unix; three new ones. *The crates* (section 7.12): the writer of `regn-json` has a second spelling, and `regn-record` knows where a record is. No rule of the format changes but one: a subject that is the speaker's own key. |
| 2026-12-31 | **After the team's reading of that revision: two lines of the check said more than regn knows.** The revision had "There is no statement file in this folder." printed where a folder could not be listed, and had the first line count a file that was not read. Now the first line counts the files whose form was checked; what could not be read stands under a line of its own, "regn could not read all of this folder.", and is counted nowhere else; and the sentence that there is no statement file is said only where regn listed and looked at everything (sections 6.3, 7.1). No rule of the format changes. A third point of that day, from the same team: a file that is refused for its name is counted among the files whose form was checked, because the name is part of the form. |
| 2026-12-31 | **After the review of unit 03, which is built: two sentences follow what the builder asked.** *Section 7.11:* a key is unknown only in an object that the format defines. Read to the letter, the row on unknown keys gave a list written without its brackets the id `unknown-key` for its first key, which names the wrong thing to the person who wrote it; such a value now has the id of its field. *Section 6.3:* regn knows that there is no statement file only where it could read every entry, not merely look at it. No file that was accepted is refused, and none that was refused is accepted. |
| 2027-01-01 | **After the review of unit 04, which is built: four sentences that a person acts on.** *Section 6.2:* a command that regn shows stands on a line of its own, with no mark around it; so part 2 of what `regn write` prints ends with "Compare it with the key that this prints:" and the command on the next line, and the sentence of `regn check` without `--files-only` (section 6.3) does the same. The builder had asked whether the code marks of the RFC are printed. *Section 6.2:* a kind of work outside the core list counts as words that the person typed; the builder showed that `--work` with a name in it got no warning. *Section 6.2:* the sentence for a root begins "This begins a new record.", because the two forms of `regn write project` differ by two options only, and a person who forgets them begins a record where they meant to change one. No rule of the format changes. |
| 2027-01-01 | After the second round of unit 04: section 6.2 says that the line `Try: regn --help` of RFC 001 stays as it is, and that a sentence which names a command in running text gives no command line. The builder had asked. |
| 2027-01-01 | **After the review of unit 05, which is built: the output of the check, in four places** (section 6.3). *`checked` is a list,* as `not_checked` is; the builder had asked, before the report's first release. *What was not checked:* where the form of no statement file was checked, the output ends with "No statement file was checked.", and not with three lines that speak of files; the builder had asked. *The place of a refusal* stands in the output for people too. *The name of a format that is not known is shown whole:* cut as an argument is, it brought a character outside ASCII into an output that is to be ASCII. No rule of the format changes. |
| 2027-01-01 | **The owner accepted the rule on the speaker's own key** (section 7.6), which was added on 2026-12-31 after the acceptance of this RFC and waited for the owner's word. With it, the section says the reason exactly: the form misleads, and two spellings alone would be no reason. It also says what the rule cannot tell: two keys may have one holder, so a subject that is a key is never called another person. The rule itself is as it was. |
| 2027-01-02 | **After the review of unit 06, the pages: the sentence for a root says what the root depends on** (section 6.2). A root counts only if a key that it names seals it (K-1). The sentence for a successor said the like, and the one for a root did not: a person who gave a wrong key under `--maintainer` learned nothing of it before 0.3.0, and such a root never counts. *Section 10, T-12:* the row names the list of refused characters, and says that a character which shows nothing is accepted. No rule of the format changes. |
| 2027-01-02 | **The step from `v0` to `v1` is the owner's decision** (section 9, rule 5; section 17). The owner said on that day that it is not determined mechanically. The RFC said that a later format "will" replace the first, which read as decided; it says now that one is to, and whose step that is. The pages follow. No rule of the format changes. |
