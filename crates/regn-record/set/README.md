# The prepared files

These files define the statement formats as much as RFC 002 does. Where a file here and the RFC differ, that is a finding: neither is bent to the other without a question to the architect. The set of a format is kept for as long as that format is read (RFC 002, section 9). The tests are in `crates/regn-record/tests/set.rs`.

## Layout

One folder for each format: `regn-statement-v0/`, and `regn-statement-v999/`, a made-up later format. In each:

| | |
|---|---|
| `accepted/` | Files that must be accepted. |
| `refused/` | Files that must be refused, each for one reason. |
| `expected.txt` | One row for each file: what it must be read as. |

## To add a file

1. Put it under `accepted/` or `refused/`. A file is read under its own name, so a name that is not for testing names is one that the format permits: `[a-z0-9-]{1,64}.json`. Two names differ in more than the case of their letters.
2. Add its row to `expected.txt`. **Work out what is expected from the RFC, not from what regn says.**
   - A file that must be accepted: `project`, `contribution` or `withdrawal`; in a format that regn does not know, `envelope` and the kind.
   - A file that must be refused: the one refusal id, then the line and the column, counted from 1, the column in bytes; or `no-place` for a refusal of the entry or its bytes as a whole.

A file that no row names fails the tests, and so does a row without its file, and a refusal id that no file and no made entry gets. An entry that is no file (a link, a socket, a folder) is made by a test in a temporary folder.

## The written form

The repository holds text only, and a reader of a change must see what a file holds. So a file with bytes that the gate `repo` does not hold, or with a character that no string may hold or that shows nothing, is kept in a written form: its name ends in `.written`, which is not a part of the name that is read. In it, `<<e2 80 ae>>` stands for the bytes that it names in hexadecimal, and `<<20*1000>>` for one byte many times. Every other byte stands for itself.
