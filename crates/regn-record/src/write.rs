//! The writer of a statement file (RFC 002, sections 6.2, 7.3 and 7.12).
//!
//! It takes a statement of the model, which cannot hold a wrong value, and gives the one text
//! for it: the keys in the order of the RFC, and each string with the one spelling of the
//! strict form.

use regn_json::{Member, Node, Unwritable, Value};
use regn_model::{Contribution, Format, Pointer, Project, Shape, Statement, Subject, Withdrawal};

use crate::RefusalId;
use crate::file::MOST_BYTES;

/// Writes `statement` as the text of a statement file.
///
/// **It gives no text that the reader of this crate refuses.** A key that has no value is left
/// out, and so is a list that is empty.
///
/// # Errors
///
/// Returns the id that the reader would give the text: `bad-subject` for a contribution that
/// names its speaker as a key, and `too-large` where the text would be longer than a
/// statement file may be.
pub fn write_statement(statement: &Statement) -> Result<String, RefusalId> {
    let mut file = Keys::default();
    file.text("format", &Format::v0());
    file.text("kind", &statement.kind());
    match statement {
        Statement::Project(project) => put_project(&mut file, project),
        Statement::Contribution(contribution) => {
            if contribution.names_its_speaker_as_a_key() {
                return Err(RefusalId::BadSubject);
            }
            put_contribution(&mut file, contribution);
        }
        Statement::Withdrawal(withdrawal) => put_withdrawal(&mut file, withdrawal),
    }
    match regn_json::write(&Value::Object(file.0)) {
        Ok(text) if text.len() > MOST_BYTES => Err(RefusalId::TooLarge),
        Ok(text) => Ok(text),
        // No statement of the model has such a value. Each fault has its own id.
        Err(Unwritable::KeyTwice) => Err(RefusalId::DuplicateKey),
        Err(Unwritable::TooDeep) => Err(RefusalId::TooDeep),
    }
}

/// The keys of a `project` statement that follow `format` and `kind`.
fn put_project(file: &mut Keys, project: &Project) {
    let (record, replaces) = match &project.shape {
        Shape::Root => (None, None),
        Shape::Successor { record, replaces } => (Some(record), Some(replaces)),
    };
    file.optional("record", record);
    file.text("speaker", &project.speaker);
    file.optional("replaces", replaces);
    file.text("name", &project.name);
    let maintainers = project.maintainers.keys().iter().map(string).collect();
    file.list("maintainers", maintainers);
    file.optional("about", project.about.as_ref());
    let links = project.links.links().iter().map(string).collect();
    file.list("links", links);
}

/// The keys of a `contribution` that follow `format` and `kind`.
fn put_contribution(file: &mut Keys, contribution: &Contribution) {
    file.text("record", &contribution.record);
    file.text("speaker", &contribution.speaker);
    file.optional("replaces", contribution.replaces.as_ref());
    file.value("subject", subject(contribution.subject));
    file.text("work", &contribution.work);
    file.optional("about", contribution.about.as_ref());
    file.optional("period", contribution.period.as_ref());
    let pointers = contribution.evidence.pointers().iter().map(pointer);
    file.list("evidence", pointers.collect());
}

/// The keys of a `withdrawal` that follow `format` and `kind`.
fn put_withdrawal(file: &mut Keys, withdrawal: &Withdrawal) {
    file.text("record", &withdrawal.record);
    file.text("speaker", &withdrawal.speaker);
    file.text("of", &withdrawal.of);
}

/// The object of a subject.
fn subject(subject: Subject) -> Value {
    let mut object = Keys::default();
    match subject {
        Subject::Speaker => object.text("is", &"speaker"),
        Subject::Unnamed => object.text("is", &"unnamed"),
        Subject::Key(key) => {
            object.text("is", &"key");
            object.text("public_key", &key);
        }
    }
    Value::Object(object.0)
}

/// The object of a pointer of `evidence`.
fn pointer(pointer: &Pointer) -> Value {
    let mut object = Keys::default();
    match pointer {
        Pointer::Patch(patch) => {
            object.text("is", &"patch");
            object.text("patch_id", patch);
        }
        Pointer::Link(link) => {
            object.text("is", &"link");
            object.text("to", link);
        }
    }
    Value::Object(object.0)
}

/// A value of the model as a string of JSON. Each type of the model writes itself as the text
/// that it was built from.
fn string(value: &impl ToString) -> Value {
    Value::String(value.to_string())
}

/// The members of an object, in the order in which they are put.
#[derive(Default)]
struct Keys(Vec<Member>);

impl Keys {
    /// Puts a key and its value.
    fn value(&mut self, key: &str, value: Value) {
        self.0.push(Member::of(key, value));
    }

    /// Puts a key and a text.
    fn text(&mut self, key: &str, text: &impl ToString) {
        self.value(key, string(text));
    }

    /// Puts a key and a text, where there is one.
    fn optional(&mut self, key: &str, text: Option<&impl ToString>) {
        if let Some(text) = text {
            self.text(key, text);
        }
    }

    /// Puts a key and a list, where the list is not empty.
    fn list(&mut self, key: &str, members: Vec<Value>) {
        if !members.is_empty() {
            self.value(
                key,
                Value::Array(members.into_iter().map(Node::of).collect()),
            );
        }
    }
}
