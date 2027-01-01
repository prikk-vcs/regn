# Unit 002/05 — Checking the form: `regn check --files-only`, the report, the help

| | |
|---|---|
| **RFC** | [RFC 002](../../accepted/002-statements-and-the-record-format.md), sections 6.3, 6.4 and 6.5; section 12, "The words", "No process" and the message of section 6.4. |
| **Requirements** | CAP-4, EV-4, INT-6, SEC-1, SEC-4, UX-1, UX-5. |
| **Depends on** | 002/03. |

## Purpose

The command `regn check --files-only`, for people and for programs; the help text of 0.2.0; and the message for an unknown argument as section 6.4 changes it.

## Background

- **This command must never be taken for more than it is.** It checks the form of files. It says in every output what it did not check, and a program is told the same in the report itself.
- **Nothing to check is no pass.** A run in the wrong folder must not end with exit code 0.
- **The report for programs is read by code that regn's authors never see.** Its fields, their names and their ids are fixed by the RFC. Every field is always there.
- RFC 001 fixed the help text and the two forms of "not understood", and tests hold them. This unit replaces the help text by that of section 6.5, and keeps the two forms.

## Change scope

Changed: `crates/regn/` gains the command, with its modules and their `tests.rs`, and tests under `crates/regn/tests/`. `cli.rs` and its tests: the help text, and the commands that are understood. `text.rs` and its tests: the function that shows an argument.

## Not in scope

Anything that reads history. `regn check` without `--files-only` does one thing in this release: it says that it cannot, with exit code 1.

## What to build

**The arguments.** `regn check --files-only`, and `regn check --files-only --format json`, with the two options in any order. `--format` takes the one value `json`. `regn check` without `--files-only`, with `--format json` or without it, gives the sentence of section 6.3 on standard error, word for word, nothing on standard output, and exit code 1. Anything else after `check` is *not understood*: exit code 2.

**The check** is the first function of unit 03, on the folder in which regn is run.

**For people**, on standard output, in the layout of the example in section 6.3:

- what was checked, with the number of statement files whose form was checked: the plain files directly under `.regn/statements/`, whatever their names, except those that regn could not read. A file that is refused for its name is in that number, although it is not opened: the name is part of the form;
- how many of them follow the form. For one file and for none, the lines are those that section 6.3 gives word for word;
- each file that is refused: its path, and under it the refusal id, the line and the column where the refusal has a place (`bad-public-key, line 5, column 14: …`), and one sentence for that id;
- under a line of its own that counts them, each entry that is no statement file and is refused;
- under the line "regn could not read all of this folder.", each entry that regn could not read: its path and one sentence. Such an entry is counted in no other line. **Where the form of no statement file was checked, that line is the first, and no line counts statement files or says that there is none;**
- "There is no statement file in this folder." as the first line, alone, only where the reading function of unit 03 says that it knows every statement file, there is none, and a refused entry is listed;
- each file in a format that this regn does not know: its path, the format's name, and that only its strict form and its envelope were checked;
- what was not checked, at the end, every time: the three lines of the RFC where the form of at least one statement file was checked, also when everything follows the form; and the one line "No statement file was checked." where none was;
- where there is no entry at all: "There is no statement file in this folder. Nothing was checked."

The path of an entry, and the name of a format that is not known, are shown through the function that shows text, and both whole. Both come from outside. **A path is shown whole:** the function gets a second form that does not cut, because a file's name is part of a statement id. The cut after 80 characters stays for an argument. **Every sentence of this command is ASCII,** so that both of its outputs are.

**One sentence for each refusal id.** The builder words them, each from the row of the RFC that defines the id, and the review request lists them all. A sentence says what was found, not what to do, and holds no piece of the file's text.

**For programs**, with `--format json`: one JSON object on standard output, written by the writer of unit 01 in its spelling for a report (`write_in_ascii`), with the fields of the table in section 6.3, in the order of that table, every field always there, and `null` where the table says so. `checked` is a list of one word. The counts and the places are numbers. `files` is in the order of the paths. A name that is no text is given with the replacement character in place of what cannot be read.

**The exit code** is 0 exactly where `result` is `in-order`. It is 1 for `not-in-order`, for `not-read` and for `nothing-checked`.

**The sentence of `regn check` without `--files-only`** takes its version from where the help takes it. It is not typed. It ends with a colon, and the command that it names stands on the next line, after two spaces, with no mark around it (RFC 002, sections 6.2 and 6.3).

**The help** is the text of section 6.5, with the version, the description and the address from the manifests, as RFC 001 has it. `--help` after a command is an argument that regn does not know there.

**The message for an unknown argument** (section 6.4): the function that shows an argument writes every character outside U+0020 to U+007E as an escape of the form `\u{200b}`. The quotes, the two characters with a `\` before them, the cut after 80 characters and the `…` stay as RFC 001 has them.

## Boundaries

`crates/regn` reads the record through `regn-record` and writes the report through `regn-json`. It starts no process and reads no environment. It reads below the folder in which it is run, and nowhere else.

## Tests

| Where | What | Holds | Shown to fail by |
|---|---|---|---|
| the built program | A folder whose files all follow the form: the text of section 6.3, with the right numbers; exit code 0. | CAP-4, EV-4 | |
| the built program | One refused file among good ones; one file of a format that is not known among good ones; each alone: the lines for it, and exit code 1. | UX-5 | the exit code taken from the count of refusals alone |
| the built program | No `.regn`, an empty `.regn`, an empty `statements`: the sentence, and exit code 1. For programs: `nothing-checked`, an empty `files`, four zeros. | UX-5 | exit code 0 for no file |
| the built program | **A refused entry and no statement file:** `.regn` is a link; an empty `statements` beside `.regn/notes`. For people: no statement file, and the entry with its id; not the sentence that nothing was checked. For programs: `not-in-order`, the entry in `files`, and 1 in `counts.refused`. | UX-5 | `nothing-checked` given |
| the built program | **What cannot be read:** a statement file without the right to read it, among two good ones. Exit code 1; for people "Checked: the form of 2 statement files in this folder.", and the file under the line that regn could not read all; for programs `not-read` for the file and for the whole, `null` for its refusal, and 1 in `counts.not_read`. With a refused file beside it: `not-in-order`. | UX-5, SEC-4 | the file counted as following the form |
| the built program | **regn never says "none" where it cannot tell.** A `statements` without the right to list it, with good files in it; the same without the right to enter it; and a `.regn` without the right to list it. In each, the first line is "regn could not read all of this folder.", and no output holds "There is no statement file" or a count of statement files. For programs: `not-read`. | UX-5, EV-4 | the sentence of no statement file printed where a folder was not listed |
| the built program | One statement file, and none that follows the form: the lines of section 6.3 for one and for none, word for word. A file with a name that is not permitted, alone: "Checked: the form of 1 statement file in this folder.", "0 follow the form.", and never the sentence that there is no statement file. | UX-5 | the file left out of the number |
| the built program | A statement file with a name of 64 characters that is refused: its path stands whole in the output for people. | UX-5 | the path cut |
| the built program | **The place, for people.** A file that is refused at a place: the line has the id, the line and the column of the report. A file that is refused for its name: the id and the sentence alone. | UX-5 | the place left out |
| the built program | **Where no statement file was checked,** in each case of the two rows on a refused entry and on what cannot be read first: the last line is "No statement file was checked.", and no output holds "who signed them". | EV-4 | the three lines printed there |
| the built program | **A long name of a format:** a file whose `format` is `regn-statement-v` and a hundred digits. The name stands whole in the output for people, and both outputs are ASCII. | SEC-4 | the name cut as an argument is |
| the built program | `regn check`, and `regn check --format json`: the sentence of the RFC word for word on standard error, nothing on standard output, exit code 1. | EV-4 | |
| the built program | **The report**, read by the reader of unit 01 as ordinary JSON: every field of the table is there in each of the cases above; `null` exactly where the table says; the four counts add up to the number of objects in `files`; `format` is `null` for a file that is `bad-format`; `not_checked` is the fixed list; a refused file has its id, and its line and column where its refusal has a place; no field holds text of a statement or a path of the machine. | INT-6 | one field left out where it has no value |
| the built program | **Both outputs are ASCII.** Entries whose names hold U+001B, U+007F, U+009B, U+202E, U+2028 and a letter outside ASCII, each where the system allows such a name, and one whose name is no text where it allows that: every byte of both outputs is a line feed or lies within 0x20 to 0x7E, and the report, read as ordinary JSON, gives each name back. | SEC-4 | the report written with the writer's other spelling |
| the built program | **The words.** Over every output of this release that these tests and those of unit 04 produce, on both streams: none holds *sound*, *valid* or *verified*, in any case of letters. | EV-4, UX-1 | one such word put into a sentence |
| the built program | **No process**, as in unit 04 and on Unix, for both forms of the command. | SEC-1 | |
| the built program | The help: the text of section 6.5, word for word, for `--help` and for no argument. `regn write --help` and `regn check --help`: exit code 2. | UX-5 | |
| `text/tests.rs` | An argument with a zero width space, with a letter of another script, and with a control character: each with its exact output. The joiners are now written as escapes. Printable ASCII stands as it is. | SEC-4 | the old list kept |
| `cli/tests.rs` | A writer that fails: exit code 1 and the sentence, for both forms. | UX-5 | |

## Documentation

A doc line at the top of every file and on every item. The changelog gains its lines: the command under *Added*, and under *Output changes* the help text and the message for an unknown argument.

## Compatibility

- `regn --version` is unchanged.
- The help text and the showing of an unknown argument change. Both are named under *Output changes*.
- The report's `schema_version` is `regn-check-files-v0`. From this release on, a change within that version only adds.

## Security and privacy

- T-16: the check reads through unit 03 and adds no reading of its own. A name from the working copy never reaches a terminal as it came.
- T-15: the report holds no path of the machine and no text of a statement.
- EV-4: no output calls a check of the form anything else.

## Not allowed

- Exit code 0 where an entry is refused, is in a format that is not known or could not be read, or where there is no file.
- A refusal id for what could not be read, or a text of the system in a sentence.
- A boolean in the report for anything that has three answers.
- Leaving out *what was not checked* when everything follows the form.
- A field in the report that the RFC does not name, or a field left out because it has no value.
- A sentence for a refusal that quotes the file.

## Known risks

- The test of the words can only read the outputs that tests produce. A sentence that no test prints is not read. The review of each sentence is the other half.
- A name that is no text cannot be made on every system. The review request names where that test ran.

## Acceptance criteria

1. The gates `fmt`, `lint`, `test`, `msrv`, `doc`, `deps` and `layers` pass.
2. Acceptance criterion 4 of the RFC is met.
3. The texts that the RFC fixes stand in the output character for character: the example of section 6.3, its lines for one file and for none, the line for what could not be read, the two sentences of its table, and the help.
4. Every refusal id has its one sentence, and the review request lists them.
5. Each test of the table was seen to fail where the table names how.

## Evidence to bring back

The gates that were run, with the commit and their results; the output for people and the report for programs of one run of each case; the list of sentences; where the tests of names ran; the runs in which each named fault made its test fail.
