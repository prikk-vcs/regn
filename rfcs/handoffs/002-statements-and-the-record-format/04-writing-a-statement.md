# Unit 002/04 — Writing a statement: the writer and `regn write`

| | |
|---|---|
| **RFC** | [RFC 002](../../accepted/002-statements-and-the-record-format.md), sections 6.1, 6.2, 7.2, 7.3 ("Characters that show nothing"), 7.12 and 8; section 12, "One spelling", "Written, then read", "Characters that show nothing", "No process", "Not a plain file" and "The permanence notice". |
| **Requirements** | CAP-3, EV-5, PRV-1, PRV-5, PRV-7, SEC-1, SEC-4, UX-1, UX-5. |
| **Depends on** | 002/03. |

## Purpose

The writing half of `regn-record`, and the command `regn write`: one statement file, made in the working copy, with everything said that the person must know before they commit it.

## Background

- **This command is where a person learns what is permanent.** What it prints is part of the design, as much as the file. The order of its parts is fixed, and several of its sentences are fixed word for word.
- **regn does not ask Prikk for the person's key.** That command reads the seed. The person gives the public key, and regn says how to compare it (ADR 0007).
- **regn 0.2.0 reads no history.** It cannot know whether the record that the person names is in this repository, and it says so.
- **A statement is built as a value of unit 02 before a byte is written.** What the format refuses cannot be built, so it cannot be written.

## Change scope

Changed: `crates/regn-record/` gains the writer, the maker of file names, and the putting of a file into a working copy, with tests under `crates/regn-record/tests/`. `crates/regn/` gains the command, with its modules and their `tests.rs`, and tests under `crates/regn/tests/`. `crates/regn/Cargo.toml` names the three crates. The root manifest gains the entry for `regn-record` under `[workspace.dependencies]`, in whichever of units 04 and 05 is built first.

## Not in scope

`regn check`, the help text and the message for an unknown argument: unit 05. Committing, sealing or signing: regn does none of them, here or later. Remembering the person's key or record (RFC 002, section 14).

## What to build

**The writer**, in `regn-record`: a statement of unit 02 in, a text out, through the writer of unit 01. The keys stand in the order of the RFC: `format`, `kind`, `record`, `speaker`, `replaces` or `of`, and then the keys of the kind in the order of their table. A key that has no value is left out; so is a list that is empty. **The writer gives no text that the reader refuses:** where the text would be longer than 16,384 bytes it gives none, and the command says `too-large` (section 6.2); and it writes no contribution that names its speaker as a key.

**The name of the file**: the kind, a `-`, and 16 lower-case hexadecimal digits from the standard library's randomly keyed hasher.

**The command**, as section 6.2 gives its three forms.

1. **Understand the arguments.** An option and its value are two arguments, in any order. The argument after an option is its value, whatever it holds, unless it is the name of an option of regn, of the list in section 6.2: then the option is without its value. An option that the form does not have, an option without its value, a required option that is missing, and an option given twice that may be given once: each is *not understood*, exit code 2, with a sentence that names it and `Try: regn --help`. Values that may repeat keep the order in which they were given.
2. **Build the statement.** Each value is turned into its type of unit 02. A value that breaks a rule of section 7 is refused: exit code 1, a refusal id, a sentence that names the option, and nothing written. **The id is the one that a file would get which held the value** (section 6.2): `not-utf-8`, `hidden-character`, `too-long` and `too-many` come before the id of a field. Where several values break a rule, the command names one of them; which one is the builder's choice, and no test fixes it. `--record` without `--replaces` on a `project` statement, or the reverse, is `neither-root-nor-successor`. `--subject key:` with the speaker's own key is `bad-subject`, and the sentence names `--subject speaker`. **Where an option is given several times and one of its values is refused, the sentence says which one,** by its place among the options of that name, counted from 1. `regn-record` gives the command one function that reads a value as a string of a file is read, so that `not-utf-8`, `hidden-character` and `too-long` are decided by the code that decides them for a file.
3. **Look at the folder.** The folder in which regn is run is taken as the root. The look is a function of `regn-record`, and it finds `.regn` and `statements` as the reading function of unit 03 does, through the same code: by listing, byte for byte. Refused, with exit code 1 and nothing written: `.regn` or `.regn/statements` exists and is not a plain folder; regn could not read what it must look at; there is no `.regn/statements/` and the command is not the writing of a root. Only the writing of a root makes the two folders.
4. **Write the file.** This too is a function of `regn-record`: it makes the folders where a root needs them, and then the file, in a way that fails if an entry of that name exists, writes all of its bytes, and asks the system to store them before it closes the file. Some systems report only then that they could not keep what was written, and that is a failure like any other: without the question, regn would print its notice for a file that does not hold the text. **Where the system answers that it does not offer the call, regn goes on:** it knows then what it knew without asking. That answer is an error of the kind `Unsupported` or `InvalidInput` of the standard library, and every other error is a failure. On Apple systems the standard library asks with a call that some network volumes do not offer, and without this rule regn would refuse a volume on which its write succeeded. Which answers count is a function of its own, which takes the answer of the call. A failure is a refusal, with exit code 1; the command does not try another name. **Where a step fails, the function takes away what this call made, in the reverse order, and nothing else.** A folder is taken away only by a call that removes an empty folder, so nothing that another program put there is ever removed.
5. **Print**, on standard output, the parts of section 6.2 in their order:

| Part | What |
|---|---|
| 1 | The path of the file, and its full text. Directly after the text, for each text of the statement that holds a character that shows nothing: which text, how many such characters, and which, by their code points. |
| 2 | Whose word it will be: the fixed sentences of the RFC, with the speaker's key in full, and the command on a line of its own, after two spaces. No mark stands around a command. Where `--record` was given: "regn has not checked that this repository holds the record that you named." |
| 3 | What is not published yet: the fixed sentences. |
| 4 | What will be permanent: the fixed sentences. Where the statement holds words that the person typed, the further fixed sentences about them. A kind of work outside the core list is such a word; one of the core list is not. |
| | For a root, a `project` statement that replaces another, and a withdrawal: its fixed sentence of the table in section 6.2. |
| 5 | What comes next, with Prikk: the fixed lines of section 6.2, with the message of the kind of statement and the address of the documentation from the manifest. No other command of Prikk is named. |

**The characters that show nothing** are a list of the program, in `crates/regn`, with the first value of section 7.3. It is no part of the format and no part of `regn-record`. The text of the statement is never changed.

**Where the output cannot be written**, RFC 001 holds: `regn: could not write its output.`, exit code 1. regn then takes away again the file that it had just made, and after it each folder that this run made, through the function of step 4: no file stays whose notice was not printed, and no folder stays that a later run would take for a record. **Where that cannot be done, the last sentence on standard error says so and gives the path of what stays** (section 6.2). The exit code is 1 there as well.

## Boundaries

`crates/regn` uses `regn-record` to look at the folder and to write, and `regn-model` to build. It touches the file system through `regn-record` alone. Nothing here starts a process or reads the environment. One file is written, and for a root the two folders, below the folder in which regn is run, and nowhere else.

## Tests

| Where | What | Holds | Shown to fail by |
|---|---|---|---|
| `regn-record` | **Written, then read.** Over generated statements of every kind and shape: what the writer wrote is accepted by the reader of unit 03 and is the same statement. | CAP-3 | one key written under another name |
| `regn-record` | **One spelling.** For every text that the writer can write: the bytes that it wrote are accepted as that text, and each other spelling of it that JSON has (an escape of another kind for one of its characters) is refused. | SEC-4 | an escape let through |
| `regn-record` | The layout, byte for byte, for one statement of each kind. Sixteen digits in a name, and a thousand names without one twice. | CAP-3 | |
| `regn-record`, beside the code | **The answer of the store call.** The function that takes it: an error of the kind `Unsupported` or `InvalidInput` is no failure, and an error of any other kind is. No test can make a system give these answers, so they are given to the function. | SEC-4 | every failure taken for one |
| the built program | Each form of the command writes its file, and `regn check --files-only` of unit 05 accepts it, once that unit exists. | CAP-3 | |
| the built program | **The permanence notice.** The parts in their order; each fixed sentence word for word; the sentence about typed words where the statement holds any, and not where it holds none, with a contribution whose only free word is a kind of work outside the core list, and one whose kind of work is of the list; the further sentence for each of the three statements; the sentence about the record where `--record` was given. | PRV-1, PRV-5, PRV-7 | two parts swapped; one sentence left out |
| the built program | Every refusal writes nothing: after it, the folder holds what it held before. One case for each option that can be refused, and one for each rule of step 3. | SEC-4, UX-5 | the file written before the check |
| the built program | `.regn` is a link, and `statements` is a link: refused, and nothing is written behind the link. With `.regn/Statements` there and no `statements`: a contribution is refused as where there is no record, and nothing is written into `Statements`. | SEC-4 | the link followed |
| `regn-record`, under `tests/` | **An entry of the same name is not replaced.** The function of step 4, with a name that is taken by a file, and by a link to nothing: it fails, what was there is untouched, and nothing is written through the link. The name of the built program is random, so this cannot be shown there. | SEC-4 | the file made without that condition |
| `regn-record`, under `tests/` | **What a failed call made is taken away.** A root whose file cannot be made: neither folder stays. A folder that was there before the call stays, with what it held. | SEC-4, PRV-5 | the folders left in place |
| `regn-record` | **Too large.** A contribution with sixteen links of 512 bytes, each a `"`: no text is given. With fifteen: the text is given, and the reader of unit 03 accepts it. | CAP-3 | the bound left out |
| the built program | **One id, whichever command says it.** For one value of each kind that can be refused, the id of the command is the id that the second function of unit 03 gives a file which holds that value. Among them: an `--about` of 2,000 bytes (`too-long`), of 600 bytes (`bad-text`), with a control character (`hidden-character`), and one that is not UTF-8 (`not-utf-8`, where the system can pass one); 65 links (`too-many`) and five (`bad-links`); the speaker's own key as a subject (`bad-subject`). | UX-5 | `bad-text` given for 2,000 bytes |
| the built program | **What a value is.** `--about --link` is not understood, with exit code 2; an `--about` that begins with `--` and is no name of an option is written as given. | UX-5 | every argument taken as a value |
| the built program | Each way in which a command is not understood: exit code 2, nothing on standard output, nothing written. | UX-5 | |
| the built program | **Characters that show nothing.** For each character of the list: the text is accepted, the file holds it unchanged, and part 1 names it and counts it. A joiner and a variation selector are written and not named. | PRV-5 | one character taken from the list |
| the built program | **No process,** on Unix. With a search path that holds one program, a stand-in named `prikk` that leaves a mark when it is started: after every form of the command, the mark is not there. | SEC-1 | |
| the built program | Standard output cannot be written: exit code 1, the sentence on standard error, and the file is not there. For a root, neither folder is there. A file that was there before is untouched. | UX-5, PRV-5 | the file left in place |

The test of no process can only see a start of `prikk` by its name, and it runs on Unix: a stand-in that Windows starts must be a built program. The lint of RFC 001 holds the rest, on every system, and the review request says so.

That a taking away fails cannot be provoked in a test without rights that a test should not have. The sentence for it is read in the review.

## Documentation

A doc line at the top of every file and on every item. The changelog gains its line under *Added*. The pages are unit 06.

## Compatibility

`regn --version` and `regn --help` behave as before until unit 05 changes the help.

## Security and privacy

- T-11, T-14: the person sees the whole file and what will be permanent before anything is committed.
- T-17: no process is started, and the person's seed is never read. The public key is given by the person.
- T-16: an argument is shown through the one function for showing text, never as it came.
- The commit message that part 5 proposes holds no word that the person typed.
- No output holds a path of the machine: the path of part 1 begins at `.regn`.

## Not allowed

- Running `prikk`, for the key or for anything else.
- Writing first and checking afterwards.
- Changing a text that the person gave: trimming it, folding its case, replacing a character.
- A sentence that says or suggests that the statement is signed, published or acknowledged.
- An option, a variable of the environment or a file that makes regn remember a key or a record.

## Known risks

- The fixed sentences are long, and a test that holds them word for word is tedious to keep. It is kept anyway: these are the sentences that people act on.
- The command of part 5 is that of the Prikk which the guide of unit 06 is run on. regn starts no Prikk and cannot know which one a person has. The guide's run is where a changed command is found.
- A person may run the command in a folder that is not the root of their working copy. regn cannot know in this release. The guide of unit 06 says it, and RFC 003 closes it.
- A volume that answers the store call with an error of another kind than the two of step 4 is refused, though its write succeeded. Such an answer has been reported from Apple systems, and the standard library has no name for it. regn then writes nothing and says so. The security review of 0.2.0 names it.

## Acceptance criteria

1. The gates `fmt`, `lint`, `test`, `msrv`, `doc`, `deps` and `layers` pass.
2. Acceptance criterion 3 of the RFC is met.
3. Every fixed sentence of section 6.2 stands in the output as the RFC has it, character for character.
4. Each test of the table was seen to fail where the table names how.
5. The review request lists every sentence that the builder worded, with the place where it is printed.

## Evidence to bring back

The gates that were run, with the commit and their results; the whole output of one run of each form of the command, with made-up keys; the list of the builder's sentences; the runs in which each named fault made its test fail.
