//! What `regn write` prints once the file is there (RFC 002, section 6.2): five parts, in
//! their order.
//!
//! **This is where a person learns what is permanent.** The sentences that the RFC fixes are
//! here word for word, and each stands on one line.

use regn_model::{About, Pointer, Shape, Statement};

use crate::unseen;

/// Part 3.
const NOT_PUBLISHED: &str = "Nothing has left this machine. The file is not signed.";

/// Part 4.
const PERMANENT: &str = "When you commit this file and it is sealed, and anyone else has fetched \
                         it, everything above is public and cannot be taken back: the text, the \
                         file's name, and the message of your commit.";

/// The further sentence of part 4, where the statement holds words that the person typed.
const TYPED_WORDS: &str = "The words that you typed are part of it. If they hold a person's name, \
                           that name stays for good.";

/// Where `--record` was given.
const RECORD_NOT_CHECKED: &str =
    "regn has not checked that this repository holds the record that you named.";

/// The sentence of a root.
const ROOT: &str = "This begins a new record. It counts only if one of the maintainer keys above \
                    seals it: compare each with the public MAINTAINER key of whoever will seal, \
                    before you commit. After you commit and seal, the id of this statement is the \
                    id of the record. Publish it where people look for your project: it is how \
                    they tell your record from another with the same name.";

/// The sentence of a `project` statement that replaces another.
const SUCCESSOR: &str = "This changes the keys of the record. From the block after the one that \
                         holds it, only the keys above speak for the project. It counts only if a \
                         key that the record names today seals it.";

/// The sentence of a withdrawal.
const WITHDRAWAL: &str =
    "In a project's record, readers see a withdrawal when a maintainer has sealed it.";

/// The address of the documentation, as the help has it.
const DOCUMENTATION: &str = env!("CARGO_PKG_HOMEPAGE");

/// Returns the five parts for `statement`, which was put at `path` with this `text`.
pub(crate) fn notice(statement: &Statement, path: &str, text: &str) -> String {
    let mut parts = vec![
        first(statement, path, text),
        whose_word(statement),
        NOT_PUBLISHED.to_owned(),
        permanent(statement),
    ];
    parts.extend(of_this_statement(statement).map(str::to_owned));
    parts.push(next(statement));
    let mut notice = parts.join("\n\n");
    notice.push('\n');
    notice
}

/// Part 1: the path, the whole text, and what of it shows nothing.
fn first(statement: &Statement, path: &str, text: &str) -> String {
    // The text ends with a line feed.
    let mut part = format!("regn wrote {path}:\n\n{}", text.trim_end_matches('\n'));
    let (name, about) = match statement {
        Statement::Project(project) => (Some(project.name.to_string()), project.about.as_ref()),
        Statement::Contribution(contribution) => (None, contribution.about.as_ref()),
        Statement::Withdrawal(_) => (None, None),
    };
    let sayings: Vec<String> = [("name", name), ("about", about.map(About::to_string))]
        .into_iter()
        .filter_map(|(key, text)| unseen::saying(key, &text?))
        .collect();
    if !sayings.is_empty() {
        part.push_str("\n\n");
        part.push_str(&sayings.join("\n"));
    }
    part
}

/// Part 2: whose word it will be.
fn whose_word(statement: &Statement) -> String {
    let mut part = format!(
        "This statement names the key {} as its speaker. It will count only if that is the key \
         that your Prikk signs with. Compare it with the key that this prints:\n\
         \x20 prikk key public --role author",
        statement.speaker()
    );
    if statement.record().is_some() {
        part.push('\n');
        part.push_str(RECORD_NOT_CHECKED);
    }
    part
}

/// Part 4: what will be permanent.
fn permanent(statement: &Statement) -> String {
    // A name of a project, an `about`, a link and a kind of work outside the core list are
    // words that the person typed.
    let typed = match statement {
        Statement::Project(_) => true,
        Statement::Contribution(contribution) => {
            let pointers = contribution.evidence.pointers();
            !contribution.work.is_core()
                || contribution.about.is_some()
                || pointers
                    .iter()
                    .any(|pointer| matches!(pointer, Pointer::Link(_)))
        }
        Statement::Withdrawal(_) => false,
    };
    if typed {
        format!("{PERMANENT} {TYPED_WORDS}")
    } else {
        PERMANENT.to_owned()
    }
}

/// The one more sentence that three statements get, before part 5.
fn of_this_statement(statement: &Statement) -> Option<&'static str> {
    match statement {
        Statement::Project(project) => Some(match project.shape {
            Shape::Root => ROOT,
            Shape::Successor { .. } => SUCCESSOR,
        }),
        Statement::Contribution(_) => None,
        Statement::Withdrawal(_) => Some(WITHDRAWAL),
    }
}

/// Part 5: what comes next, with Prikk. regn names no other command of Prikk.
fn next(statement: &Statement) -> String {
    format!(
        "Next, with Prikk:\n\
         \x20 prikk commit -m \"regn: a {} statement\"\n\
         That commits what has changed in this working copy, and not this file alone. The \
         message holds no word of yours.\n\
         The guide \"A first record\" shows the steps after it: {DOCUMENTATION}",
        statement.kind()
    )
}
