# Security policy

## Supported versions

regn has no release yet. Once it has, and until 1.0, only the **latest released 0.x version** receives
fixes. There are no maintenance branches.

## Reporting a vulnerability

Use GitHub's private vulnerability reporting on
[prikk-vcs/regn](https://github.com/prikk-vcs/regn/security/advisories/new). Do not put the details into a
public issue.

If that page offers you no form, open an issue that says only that you have a report, with no detail. The
owner then opens a private way to send it.

Say which version or commit you looked at, how to reproduce what you found, and what you think it allows.
A weakness in a design document is welcome too: the program does nothing yet, and the designs are what
will be built.

Reports are read by the project's owner. Expect a reply, and, when the report is confirmed, a fix in a
correction release. The release notes name a reporter only if the reporter asks to be named.

A problem in **Prikk** itself goes to Prikk's own security policy. A problem in how regn *uses* Prikk is
regn's.

## What a report is measured against

The [threat model](docs/src/design/threat-model.md) is part of the design. These are the properties that
regn promises, and a break of any of them is a vulnerability:

- **regn holds no private key, signs nothing, and starts no Prikk command that reads a seed.**
- **regn concludes nothing that the signed text does not itself say.** The speaker of a statement is the
  key that the statement names, and it counts only when Prikk reports a signature by exactly that key.
  Neither alone makes a speaker.
- **A seal counts as a project's only by a key that the project's record names** at that point of its
  history, whatever keys a copy adopts.
- **A statement counts only in the record that it names.**
- **Nothing is shown as stronger than what was checked.** An unknown, missing or failed check never counts
  as passed.
- **No name is shown with a key or with a statement unless the person concerned attached it.**
- **To someone who may not see a thing, it looks as if it did not exist.**
- **Everything that comes from a repository, a file, a source or a forge is untrusted input.**

## Known limits

They are stated in the threat model as residual risks, and are not vulnerabilities to report:

- Signed history that others have copied cannot be recalled.
- A source can show different histories to different readers, and one reader alone cannot tell.
- Whoever passes a copy on can add a signature to a patch. regn then says *not judged* for that statement
  in that copy. It names no wrong speaker.
- Whoever steals a key that a record names can name new keys, and a reader cannot tell this from an
  honest change.
- An automated agent that does not declare itself is shown as any other actor.
