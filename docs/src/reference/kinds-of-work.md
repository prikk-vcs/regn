# Kinds of work

**This release checks the form of files. It checks nothing about who signed or sealed them.**

A [contribution statement](record-format.md#contribution) names a kind of work in its key `work`. These are the fourteen words of the core list of the format `regn-statement-v0`. The list is the project's, kept by RFC, and its design is RFC 002, "Statements and the record format", section 7.7.

| Word | What it is | The same kind of work in All Contributors |
|---|---|---|
| `code` | Writing or changing the project's software. | `code` |
| `review` | Reading work that somebody proposed, and saying what should change before it is taken. | `review`, which it labels *Code Review* |
| `design` | Working out how something should look, behave or be built. | `design`, which it describes as visual and interface design |
| `documentation` | Writing or improving what explains the project to the people who use or build it. | `doc` |
| `translation` | Putting the project's text into another language. | `translation` |
| `testing` | Finding out whether the software does what it should, by writing tests or by trying it. | `test` and `userTesting` |
| `triage` | Sorting reports and requests: reproducing them, joining duplicates, saying what comes first. | none |
| `support` | Helping people who use the project, by answering their questions. | `question` |
| `security` | Finding and fixing weaknesses, and handling reports of them. | `security` |
| `operations` | Running what the project depends on: builds, releases, hosting, machines. | `infra` |
| `community` | Caring for the people around the project: welcoming, moderating, organizing. | none |
| `mentoring` | Helping somebody learn to contribute. | `mentoring` |
| `research` | Studying a question that the project needs answered, and writing down what was found. | `research`, which it describes as reviews of literature |
| `accessibility` | Making the project usable by people with disabilities. | `a11y` |

**All Contributors** is a list of contribution types that projects keep in a file of their repository: <https://allcontributors.org/docs/en/emoji-key>. It has more types than these, and `none` above means that it has no type for the same kind of work. A word of it is not a word of regn: write the word of the first column.

**CRediT**, the Contributor Role Taxonomy, an ANSI/NISO standard, is a list of roles in research publications: <https://credit.niso.org/>. Of its fourteen roles, *Software* says the same as `code`. Its other roles are parts of doing and publishing research, and this page matches none of them.

Both lists were read on 2027-01-01.

## A word that is not on the list

**The list is open.** `work` is 1 to 32 lower-case letters, digits and `-`, and any such word is accepted. regn keeps a word that it does not know and does not change it: it is its speaker's own word, and not one of the core list. From 0.3.0 on, where regn shows a statement, it shows such a word as written and marks it so.

**A word that you choose is words that you typed.** It can spell a name, and once the statement is sealed and fetched it cannot be taken back. `regn write` says so before you commit.

## The list does not change within the format

**Nothing is added to the list of `regn-statement-v0`, taken from it or changed in it.** A statement that was signed with a word goes on meaning what it meant. A later format may have another list.
