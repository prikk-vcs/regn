# Unit 002/01 — The reader and the writer of JSON

| | |
|---|---|
| **RFC** | [RFC 002](../../accepted/002-statements-and-the-record-format.md), sections 7.3, 7.11 (the order, step 2) and 7.12. |
| **Requirements** | SEC-4, CAP-4. |
| **Depends on** | Nothing. |

## Purpose

The crate `regn-json`: it reads a JSON text into values that know their place in the text, under options and bounds that the caller gives, and it writes values in one layout.

## Background

- **One reader serves two uses.** Statement files are read in the strict form (unit 03). Prikk's reports are ordinary JSON, with numbers and every escape (RFC 003). The crate knows neither: it knows JSON, and what a caller may narrow.
- **Why the strict form cannot be a second pass.** RFC 002 gives a file the refusal of *the first byte at which a reader can know that a rule is broken*. A reader of ordinary JSON would accept `\n` in a string at byte 10 and fail on a missing comma at byte 50, and the file would get the wrong refusal. So the one reading loop is told what is allowed, and stops at the first byte that breaks the syntax or what the caller allowed.
- **The crate knows no refusal id.** It has kinds of error of its own. Unit 03 maps them.
- **Depth is bounded before it is entered.** A text of ten thousand `[` must end in an error and never in an overflow of the stack.

## Change scope

Created: `crates/regn-json/` with its manifest, `src/lib.rs` and the modules that the builder chooses, each with its `tests.rs`. Changed: the workspace's `members`. The table of layers already names the crate.

## Not in scope

Anything that knows a statement, a refusal id or a file. Turning the spelling of a number into a number. Reading from a file or a stream: the reader takes a text that is already in memory.

## What to build

**The reader** takes a `&str` and options, and gives a value or one error. The caller has already checked the size, UTF-8 and the byte order mark: those belong to step 1 of the RFC's order, and to the caller.

| Option | Meaning |
|---|---|
| The whole text must be an object | Else any value may be the whole text. |
| Only text values | Objects, arrays and strings only: a number, `true`, `false` or `null` is an error at its first byte, also when it is cut off or misspelled. |
| Only the two escapes | In a string, `\"` and `\\` only. Else every escape of JSON, with `\uXXXX` and its pairs; a half of a pair that stands alone is a fault of the syntax. |
| Keys of regn's shape | A key is made of lower-case ASCII letters, digits and `_`, and begins with a letter. |
| A function that says which characters no string may hold | Asked for every character that stands in a string or a key. A raw control character that the function names is this error, and not a fault of the syntax. |
| The deepest level, the most members of an array, the most bytes of a string | Counted as RFC 002, section 7.3, counts them. |

**A value** is an object, an array or a string, and, where the caller allows them, a number, `true`, `false` or `null`. An object keeps its members in the order of the text. **A number is kept as its spelling**, and is turned into nothing here. **Every value and every key carries its place:** the line and the column, each from 1, the column in bytes, and the offset in bytes.

**An error** has a kind and a place. The kinds, which this crate tells apart:

| Kind | When |
|---|---|
| the whole text is not an object | The first character that is not white space is not `{`, where the caller asked for an object. |
| text after the end | After the value that is the whole text stands anything but white space. |
| a value that is not allowed | Under *only text values*. |
| a key twice | **Always**, for every caller. Keys are compared as the texts that they stand for: `"a"` and `"\u0061"` are one key. Known at the closing quote of the second. |
| a key of another shape | Under *keys of regn's shape*. Known at the first character that breaks it, or at the closing quote of an empty key. |
| an escape that is not allowed | Known at the character after the `\`. |
| a character that no string may hold | By the caller's function. |
| too deep, too many, too long | By the caller's bounds. |
| a fault of the syntax | Everything else: a text that is empty or holds white space only, a text that is cut off, a missing or misplaced comma or colon, a key that is not a string, a control character below U+0020 in a string where the caller's function does not name it. |

**One error: the first.** The reader stops at the first byte at which one of these is known. Where two are known at the same byte, the one that stands higher in this table wins, and a fault of the syntax comes last. That is the order of RFC 002, section 7.3.

**White space** is the space, the tab, the line feed and the carriage return, between values only.

**The writer** takes a value and gives a text, in one layout: two spaces of indentation, every object and every array with one member on each line, an empty one as `{}` or `[]`, a line feed at the end of each line and of the text, the keys in the order given. A string is written with `\"` and `\\`; a character below U+0020 is written as `\u00XX`; every other character stands for itself. A number is written as its spelling.

## Boundaries

`regn-json` depends on no crate. It opens no file, starts no process and reads no environment.

## Tests

| What | Holds | Shown to fail by |
|---|---|---|
| Each kind of error, with its exact line, column and offset. Also on the second line, and behind a character of several bytes. | SEC-4 | a place that is off by one |
| Each pair of kinds that can be known at one byte gets the higher one: a number as the 65th member; a forbidden character as the 1,025th byte of a string; a forbidden character in a key. | SEC-4 | the two rows of the order swapped |
| Each bound at its last permitted value and one beyond it: 8 and 9 levels, 64 and 65 members, 1,024 and 1,025 bytes, counted in the text that the string stands for. | SEC-4 | a bound moved by one |
| A key twice: plainly; through an escape, where escapes are allowed; in an inner object. The same key in two different objects is no error. | SEC-4 | the comparison made on the spelling |
| Ten thousand `[`, and ten thousand `{"a":`: an error, with no deeper call than the bound allows. | SEC-4 | the bound checked after the call |
| Ordinary JSON, read in full: every escape, a pair of `\u` escapes, a lone half refused, numbers kept as their spelling in every form that JSON allows, and the forms that it does not allow refused. | CAP-4 | |
| The writer, for each kind of value, text for text. What it wrote is read back as the same value. Over generated values. | CAP-4 | one escape left out |
| The reader, over texts that were cut off and changed at random places: it gives a value or an error, and never panics. | SEC-4 | |

## Documentation

A doc line at the top of every file and on every public item. `docs/src/project/development.md` names the crate. The changelog gains nothing yet: nothing that a person can run has changed.

## Compatibility

Nothing uses the crate yet. The lowest Rust version is 1.85.

## Security and privacy

- T-16: every loop is bounded by the length of the text, and the depth by the caller's bound. No input reaches a panic.
- An error never holds a piece of the text, only its kind and its place.

## Not allowed

- A second reading loop for the strict form, here or in unit 03.
- Turning a number into a float or an integer.
- Skipping or repairing anything: a comment, a comma after the last member, a byte order mark.
- Recursion that is not bounded by the caller's bound.

## Known risks

- The order of two errors at one byte is easy to get wrong in a case that no test names. Unit 03's set of prepared files is the second net; a case found there is added to this unit's tests.

## Acceptance criteria

1. The gates `fmt`, `lint`, `test`, `msrv`, `doc`, `deps` and `layers` pass.
2. Every kind of error has a test that names its place.
3. Each test of the table was seen to fail where the table names how.
4. The crate has no dependency, and `Cargo.lock` holds only the workspace's own crates.
5. The crate holds no `allow` outside its test files.

## Evidence to bring back

The gates that were run, with the commit and their results; the runs in which each named fault made its test fail; the number of generated inputs and the fixed number that they start from.
