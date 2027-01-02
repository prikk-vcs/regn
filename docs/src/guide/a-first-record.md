# A first record

**This release checks the form of files. It checks nothing about who signed or sealed them.**

This guide is for a maintainer who has Prikk and regn. At its end your project has a record: in a repository's history, a statement that names the project and its maintainer keys and one contribution statement, with an id that people can compare. [The record format](../reference/record-format.md) says what each statement holds.

**The steps with Prikk are not written out yet.** Each is marked, with what it must do. They are run, and their output is put in, when the release is prepared. regn 0.2.0 starts no Prikk; the steps here were run on [the version of Prikk of the run]; and the lowest Prikk of the project, 0.74.0, is for the releases in which regn starts Prikk itself. A later Prikk may print something else.

**The keys on this page are examples, made for the run and used for nothing else. Put your own in their place.** The names of the files are examples too: regn makes each from random digits.

**The format is a trial.** The files that you write are in `regn-statement-v0`, the first format. A later format, `regn-statement-v1`, is to take its place; when it does is not decided yet. regn reads `v0` for as long as any record that the regn project knows of holds it; how long beyond that is not promised yet. Decide with this whether to begin a record now.

## Before you start

```sh
regn --help
```

```text
regn 0.1.0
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

## 1. A repository for the record

**Give the record a history of its own,** apart from that of your code: a repository that holds `.regn/` and nothing more, or a branch of its own. A record that shares a branch with source shares its fate, as [the record format](../reference/record-format.md#where-a-record-is) explains. **Let the repository adopt the keys of the record and no others:** then it never holds a change of keys that the project did not seal.

> **A step with Prikk, not yet run.** Make a new repository for the record, with a working copy. The only maintainer keys that it adopts are the ones that the root will name.

## 2. The public keys

A statement names public keys, and regn never asks Prikk for them: you give them. You need two of yours: the **AUTHOR** key, which signs what you say, and the **MAINTAINER** key, which seals it into the record. Each is 64 lower-case hexadecimal digits.

> **A step with Prikk, not yet run.** Print your public AUTHOR key with `prikk key public --role author`, and your public MAINTAINER key with `prikk key public --role maintainer`. Put them in the place of the example keys below.

## 3. The root

**regn takes the folder in which you run it as the root of the working copy, and this release cannot check that it is.** Run it at the root.

The root names the project, the key that says it (`--speaker`, your AUTHOR key) and the keys that speak for the project (`--maintainer`, your MAINTAINER key).

```sh
regn write project \
  --speaker b6699d4587a739049ac5433b861e8a6588d74fe4ef2a01b0569d4af89e5933ca \
  --name 'Example project' \
  --maintainer ca9e2e3fc28ac3ea02169385cefe77f5a9c6684ce04315f37dee4e051d83df24
```

```text
regn wrote .regn/statements/project-6eb5e1e450b54036.json:

{
  "format": "regn-statement-v0",
  "kind": "project",
  "speaker": "b6699d4587a739049ac5433b861e8a6588d74fe4ef2a01b0569d4af89e5933ca",
  "name": "Example project",
  "maintainers": [
    "ca9e2e3fc28ac3ea02169385cefe77f5a9c6684ce04315f37dee4e051d83df24"
  ]
}

This statement names the key b6699d4587a739049ac5433b861e8a6588d74fe4ef2a01b0569d4af89e5933ca as its speaker. It will count only if that is the key that your Prikk signs with. Compare it with the key that this prints:
  prikk key public --role author

Nothing has left this machine. The file is not signed.

When you commit this file and it is sealed, and anyone else has fetched it, everything above is public and cannot be taken back: the text, the file's name, and the message of your commit. The words that you typed are part of it. If they hold a person's name, that name stays for good.

This begins a new record. It counts only if one of the maintainer keys above seals it: compare each with the public MAINTAINER key of whoever will seal, before you commit. After you commit and seal, the id of this statement is the id of the record. Publish it where people look for your project: it is how they tell your record from another with the same name.

Next, with Prikk:
  prikk commit -m "regn: a project statement"
That commits what has changed in this working copy, and not this file alone. The message holds no word of yours.
The guide "A first record" shows the steps after it: https://prikk-vcs.github.io/regn/docs/
```

**Read what it printed before you go on.** The file is yours to change or to delete until you commit it. Compare the speaker's key with the one that Prikk prints. **A name that you give is permanent once the record is sealed and fetched.**

**Compare each key under `maintainers` with the public MAINTAINER key of whoever will seal,** which `prikk key public --role maintainer` prints, before you commit. A root counts only if one of the keys that it names seals it. A root that no key of its own seals never counts, and this release cannot find that out. An AUTHOR key that was given there by mistake is one way to such a root.

## 4. Check the form

```sh
regn check --files-only
```

```text
Checked: the form of 1 statement file in this folder.
  1 follows the form.
Not checked: who signed them, who sealed them, which keys the record names,
  and whether any was changed after it was written.
  That needs the repository's history. It comes with regn 0.3.0.
```

## 5. Commit and seal

regn printed the command for the commit. Run it as it stands:

```sh
prikk commit -m "regn: a project statement"
```

> **A step with Prikk, not yet run.** Commit with the command above, then seal the block with the MAINTAINER key that the root names. Both outputs belong here.

## 6. The record id

The id of your record is the id of the root: **the id of the patch that created the file, a `/`, and the file's name without `.json`.**

> **A step with Prikk, not yet run.** Read the id of the patch that created the file, from the repository's history.

**Publish the record id where people look for your project,** such as in the `README` of your source or on your website: it is how they tell your record from another with the same name. Write it whole. Never shorten it.

## 7. A first contribution

A contribution statement says who did which kind of work. Here you say it about your own work (`--subject speaker`). `--record` is the id that you just published, and `--work` is one of [the kinds of work](../reference/kinds-of-work.md). **Until the steps with Prikk are run, the id of the patch in this command is made up.**

```sh
regn write contribution \
  --record fcc666ddee5d650ead10658b5aee5a09e2b570548b6d3e7dad4c91bf37a86a84/project-6eb5e1e450b54036 \
  --speaker b6699d4587a739049ac5433b861e8a6588d74fe4ef2a01b0569d4af89e5933ca \
  --work documentation \
  --subject speaker \
  --about 'The first page of the guide.' \
  --period 2027-01
```

```text
regn wrote .regn/statements/contribution-d7a212f5e283c02e.json:

{
  "format": "regn-statement-v0",
  "kind": "contribution",
  "record": "fcc666ddee5d650ead10658b5aee5a09e2b570548b6d3e7dad4c91bf37a86a84/project-6eb5e1e450b54036",
  "speaker": "b6699d4587a739049ac5433b861e8a6588d74fe4ef2a01b0569d4af89e5933ca",
  "subject": {
    "is": "speaker"
  },
  "work": "documentation",
  "about": "The first page of the guide.",
  "period": "2027-01"
}

This statement names the key b6699d4587a739049ac5433b861e8a6588d74fe4ef2a01b0569d4af89e5933ca as its speaker. It will count only if that is the key that your Prikk signs with. Compare it with the key that this prints:
  prikk key public --role author
regn has not checked that this repository holds the record that you named.

Nothing has left this machine. The file is not signed.

When you commit this file and it is sealed, and anyone else has fetched it, everything above is public and cannot be taken back: the text, the file's name, and the message of your commit. The words that you typed are part of it. If they hold a person's name, that name stays for good.

Next, with Prikk:
  prikk commit -m "regn: a contribution statement"
That commits what has changed in this working copy, and not this file alone. The message holds no word of yours.
The guide "A first record" shows the steps after it: https://prikk-vcs.github.io/regn/docs/
```

**The statement puts your public key into a public record beside a kind of work,** and a file's name is as permanent and as public as its text.

```sh
regn check --files-only
```

```text
Checked: the form of 2 statement files in this folder.
  2 follow the form.
Not checked: who signed them, who sealed them, which keys the record names,
  and whether any was changed after it was written.
  That needs the repository's history. It comes with regn 0.3.0.
```

```sh
prikk commit -m "regn: a contribution statement"
```

> **A step with Prikk, not yet run.** Commit with the command above, then seal the block.

## What this release does not tell you

`regn check --files-only` says that the files have the right form. It does not say who signed them, who sealed them, which keys the record names, or whether any was changed after it was written. That needs the repository's history, and comes with regn 0.3.0.
