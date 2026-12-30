//! The rules for the keys of a record: K-1 to K-6 of RFC 002, section 7.5.
//!
//! A record names its own keys. Its root names the first ones, and a later `project`
//! statement that takes the root's place, a successor, names the keys from then on. These
//! rules say which `project` statements count, which keys are in force at each block, and
//! whether a seal on a block is the project's.
//!
//! [`judge`] takes what a reader of a history knows of each block, from the oldest block to
//! the newest, and names nothing of Prikk. It reads nothing and starts nothing.
//!
//! **Three answers stay three.** Where the rules cannot tell, the answer is *not judged*. It
//! is never a yes, and never a no.
//!
//! **Every answer is about one copy of a history.** Another copy can hold a seal that this one
//! lacks, and a seal can come later.

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use crate::{Maintainers, Project, PublicKey, RecordId, Shape, StatementId};

/// What a reader knows of one block of a history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The public keys whose seal on this block is in order.
    pub sealed_by: Vec<PublicKey>,
    /// Whether the block carries a seal that could not be judged: one that could not be
    /// checked, or whose key could not be named.
    pub holds_a_seal_not_judged: bool,
    /// What the patches of the block did to the files of `project` statements, from the first
    /// patch of the block to the last.
    pub acts: Vec<Act>,
}

/// What a patch did to the file of a `project` statement.
///
/// The rules take each statement id as created once. Where an id is given as created a second
/// time, the second act changes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// The patch created the file of a `project` statement of the format `regn-statement-v0`.
    Creates {
        /// The id of the statement.
        id: StatementId,
        /// The statement.
        statement: Box<Project>,
    },
    /// The patch created the file of a statement of the kind `project` in a format that this
    /// regn does not know. Such a file is read by its envelope: without `record` and
    /// `replaces` it has the shape of a root, and with both that of a successor. With one of
    /// the two it takes no statement's place and names no record of its own: it changes
    /// nothing, and is not given here. [`crate::Envelope::shape_of_a_project`] says the shape.
    ///
    /// That such a file changes nothing, and that a statement of another kind changes nothing,
    /// rests on a promise that every later format keeps (RFC 002, section 9, rule 4): the
    /// keys of a record change, and a record ends, only through a `project` statement with
    /// `record` and `replaces`.
    ///
    /// The rules never say of such a statement that it counts: this regn reads nothing of the
    /// file beyond its envelope, and does not know what that format asks of a successor.
    ///
    /// **It must be given.** A successor that is left out leaves the old keys in force, which
    /// is a yes where regn cannot tell.
    CreatesInAFormatNotKnown {
        /// The id of the statement.
        id: StatementId,
        /// What the envelope says of its shape.
        shape: Shape,
    },
    /// The patch deleted the file of a `project` statement.
    Deletes {
        /// The id of the statement whose file was deleted.
        id: StatementId,
    },
}

/// What the rules say of one history, for one record.
///
/// A block is named by its number, counted from 0 at the oldest block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// The history holds no root of this record. Nothing of the record is judged.
    NoRoot,
    /// The root does not count (K-1): no key that the root names sealed its block, and the
    /// block carries no seal that could not be judged. Nothing of the record is judged.
    TheRootDoesNotCount {
        /// The number of the root's block.
        block: usize,
    },
    /// Whether the root counts is not judged: no key that the root names sealed its block
    /// with a seal that is in order, and the block carries a seal that could not be judged.
    /// Nothing of the record is judged. This is no fault of the record.
    TheRootIsNotJudged {
        /// The number of the root's block.
        block: usize,
    },
    /// The root is written in a format that this regn does not know: its keys cannot be read.
    /// Nothing of the record is judged.
    TheRootIsInAFormatNotKnown {
        /// The number of the root's block.
        block: usize,
    },
    /// The root counts (K-1).
    Judged(Judged),
}

/// What the rules say of a record whose root counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    /// One answer for each block, from the oldest to the newest.
    pub blocks: Vec<JudgedBlock>,
    /// Which `project` statement stands at the end of the history.
    pub stands: Stands,
}

/// Which `project` statement stands at the end of a history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stands {
    /// This statement stands.
    Known(StatementId),
    /// The rules cannot tell: the history holds a successor of which they cannot tell whether
    /// it counts. Its answer is [`Said::NotJudged`].
    NotKnown {
        /// The last statement that is known to have stood.
        last_known: StatementId,
    },
}

/// What the rules say of one block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgedBlock {
    /// The keys in force at this block (K-3).
    pub keys_in_force: InForce,
    /// The project's seal on this block (K-4).
    pub seal: Seal,
    /// What the rules say of each act of the block, in the order of the acts.
    pub acts: Vec<JudgedAct>,
}

/// What the rules say of one act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgedAct {
    /// The id of the statement that the act created, or whose file it deleted.
    pub id: StatementId,
    /// What the rules say of the act.
    pub said: Said,
}

/// The keys in force at a block (K-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InForce {
    /// No key: the block stands before the block of the root.
    NoKey,
    /// At the block of the root: the keys that the root names. At a later block: the keys
    /// named by the `project` statement that stood when the block began. So the keys of a
    /// successor are in force from the block after its own, and a successor cannot seal itself
    /// into the record.
    Keys(Maintainers),
    /// Not known, from the block after a successor of which the rules cannot tell whether it
    /// counts ([`Said::NotJudged`]), to the end.
    NotKnown,
}

/// The project's seal on a block (K-4).
///
/// A seal is the project's when a key in force at that block made it. A seal by any other key
/// says nothing about the project, whatever keys a copy adopts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seal {
    /// A key in force sealed the block, and its seal is in order. Where several did, this is
    /// the first of them in the order of [`Block::sealed_by`].
    Present(PublicKey),
    /// No key in force sealed the block with a seal that is in order, and the block carries
    /// no seal that could not be judged. Or no key is in force: before the block of the root
    /// no seal can be the project's, whatever the block carries.
    Absent,
    /// The rules cannot tell: no key in force sealed the block with a seal that is in order,
    /// and the block carries a seal that could not be judged; or the keys in force are not
    /// known.
    NotJudged,
}

/// What the rules say of one act.
///
/// **A fault of the record, what would be one, and a fault that is not judged are three
/// answers.** Only [`Said::Fault`] is a fault of the record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// The act created the root, and the root counts (K-1).
    TheRoot,
    /// The act created a successor that counts (K-2): it names this record, it replaces the
    /// `project` statement that stood, and the block carries the project's seal. It stands
    /// from its own patch on, and its keys are in force from the next block.
    Counts,
    /// The act created a successor that replaces the `project` statement that stands, in a
    /// block without the project's seal: a proposal (K-5). It does not count, and it is no
    /// fault. It would count if a key in force at its block sealed that block.
    Proposal,
    /// The rules cannot tell whether the statement counts or counted. The act created one
    /// of these:
    ///
    /// - a successor that replaces the `project` statement that stands, in a block whose
    ///   project's seal is not judged;
    /// - a successor of this record in a format that this regn does not know, in a block
    ///   whose project's seal is present or not judged, whatever it replaces;
    /// - after one of those: a successor that replaces it, or that replaces the last
    ///   statement that is known to stand, also in the same block and whatever the seal.
    ///
    /// Or the act deleted the file of such a successor.
    ///
    /// From its patch on, which statement stands is not known, and from the next block on the
    /// keys in force are not known.
    ///
    /// The rules look no further: of two successors of the statement that stands, in one
    /// block whose seal is not judged, the second can count in no reading, and is given this
    /// answer like the first. The answer errs to the side that says less.
    NotJudged,
    /// The act created a successor of this record in a format that this regn does not know,
    /// in a block without the project's seal: nobody sealed the block, or only keys that are
    /// not in force did. It does not count, and it is no fault: no format lets a `project`
    /// statement count without a seal, on its own block, by a key that was in force when
    /// that block began. What it would be with that seal, the rules cannot tell.
    DoesNotCountInAFormatNotKnown,
    /// **The record has this fault:** the act is in a block that carries the project's seal.
    /// The act changes nothing else.
    Fault(FaultOfARecord),
    /// The act is in a block without the project's seal, so it waits, and the record has no
    /// fault by it. It would give the record this fault if the project sealed the block.
    WouldBeAFault(FaultOfARecord),
    /// The act is in a block whose project's seal is not judged: whether the record has this
    /// fault is not judged.
    FaultNotJudged(FaultOfARecord),
    /// The act created a successor that replaces a statement which never counted: a
    /// proposal, a statement of another kind, or a statement that this history did not create
    /// before it. It does not count, and it is no fault by these rules, whoever sealed it.
    ReplacesWhatNeverStood,
    /// The act changes nothing by these rules: it created a `project` statement of another
    /// record, or a statement whose id was created before; or it deleted the file of a
    /// `project` statement that never counted.
    Nothing,
}

/// A fault of a record by the rules for its keys.
///
/// In all three answers that name one ([`Said::Fault`], [`Said::WouldBeAFault`],
/// [`Said::FaultNotJudged`]) the act itself has no effect on the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultOfARecord {
    /// A successor replaces a `project` statement of this record which counted and no longer
    /// stands (K-5). The successor does not count: a change of the keys that has no effect.
    ReplacesWhatDoesNotStand,
    /// The file of a `project` statement that counts or counted was deleted (K-6). Nothing
    /// ends by it: a `project` statement is ended only by a successor.
    ProjectStatementDeleted,
}

impl FaultOfARecord {
    /// Returns the id of the fault, as RFC 002 writes it.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::ReplacesWhatDoesNotStand => "replaces-what-does-not-stand",
            Self::ProjectStatementDeleted => "project-statement-deleted",
        }
    }
}

/// Judges the keys of one record along one history, by the rules K-1 to K-6.
///
/// **`blocks` are the blocks of the history from the oldest to the newest.** The function
/// cannot tell another order from a history: given the newest block first, it answers, and
/// wrongly. A `project` statement that names another record, and a root whose id is not
/// `record`, change nothing.
///
/// - **K-1.** The root counts when the project's seal on its block is present: one of the keys
///   that it names sealed that block.
/// - **K-2.** A successor counts when it names this record, replaces the `project` statement
///   that stands, and its block carries the project's seal.
/// - **K-3.** The keys in force: [`InForce`]. Within a block, the acts are taken in their
///   order: which statement stands changes at a successor that counts, and the keys in force
///   change at the next block.
/// - **K-4.** The project's seal: [`Seal`].
/// - **K-5.** A successor that does not count changes nothing: [`Said::Proposal`],
///   [`FaultOfARecord::ReplacesWhatDoesNotStand`].
/// - **K-6.** A deletion ends nothing: [`FaultOfARecord::ProjectStatementDeleted`].
#[must_use]
pub fn judge(record: &RecordId, blocks: &[Block]) -> Answer {
    let (root_block, root) = match the_root(record, blocks) {
        Some((block, Root::Read(root))) => (block, root),
        Some((block, Root::InAFormatNotKnown)) => {
            return Answer::TheRootIsInAFormatNotKnown { block };
        }
        None => return Answer::NoRoot,
    };
    let mut reading = Reading {
        record,
        stands: None,
        counted: BTreeSet::new(),
        open: BTreeSet::new(),
        created: BTreeSet::new(),
        not_known_from_the_next_block: false,
    };
    let mut judged = Vec::with_capacity(blocks.len());
    for (number, block) in blocks.iter().enumerate() {
        let keys_in_force = if reading.not_known_from_the_next_block {
            InForce::NotKnown
        } else if number == root_block {
            InForce::Keys(root.maintainers.clone())
        } else {
            match &reading.stands {
                Some(stands) => InForce::Keys(stands.maintainers.clone()),
                None => InForce::NoKey,
            }
        };
        let seal = the_projects_seal(&keys_in_force, block);
        let mut acts = Vec::with_capacity(block.acts.len());
        for act in &block.acts {
            let (id, said) = match act {
                Act::Creates { id, statement } => (
                    id,
                    reading.creates(id, &statement.shape, Some(&statement.maintainers), seal),
                ),
                Act::CreatesInAFormatNotKnown { id, shape } => {
                    (id, reading.creates(id, shape, None, seal))
                }
                Act::Deletes { id } => (id, Some(reading.deletes(id, seal))),
            };
            match said {
                Some(said) => acts.push(JudgedAct {
                    id: id.clone(),
                    said,
                }),
                // Only the root has no answer of its own: it does not count, or is not judged.
                None if seal == Seal::Absent => {
                    return Answer::TheRootDoesNotCount { block: number };
                }
                None => return Answer::TheRootIsNotJudged { block: number },
            }
        }
        judged.push(JudgedBlock {
            keys_in_force,
            seal,
            acts,
        });
    }
    // The root counts, or the walk would have ended at it: so a statement stands.
    match reading.stands {
        Some(stands) if reading.open.is_empty() => Answer::Judged(Judged {
            blocks: judged,
            stands: Stands::Known(stands.id),
        }),
        Some(stands) => Answer::Judged(Judged {
            blocks: judged,
            stands: Stands::NotKnown {
                last_known: stands.id,
            },
        }),
        None => Answer::NoRoot,
    }
}

/// The root of a record, as an act gave it.
enum Root<'blocks> {
    /// A root of the format `regn-statement-v0`.
    Read(&'blocks Project),
    /// A root in a format that this regn does not know.
    InAFormatNotKnown,
}

/// Finds the root of a record: the first act that creates the statement whose id is the
/// record id, where that statement has the shape of a root. Returns the number of its block.
fn the_root<'blocks>(
    record: &RecordId,
    blocks: &'blocks [Block],
) -> Option<(usize, Root<'blocks>)> {
    let (number, shape, root) = blocks.iter().enumerate().find_map(|(number, block)| {
        block.acts.iter().find_map(|act| match act {
            Act::Creates { id, statement } if id == record.root() => {
                Some((number, &statement.shape, Root::Read(statement.as_ref())))
            }
            Act::CreatesInAFormatNotKnown { id, shape } if id == record.root() => {
                Some((number, shape, Root::InAFormatNotKnown))
            }
            _ => None,
        })
    })?;
    (*shape == Shape::Root).then_some((number, root))
}

/// Says whether a seal on a block is the project's (K-4).
fn the_projects_seal(keys_in_force: &InForce, block: &Block) -> Seal {
    let keys = match keys_in_force {
        InForce::NotKnown => return Seal::NotJudged,
        // No key is in force, so no seal can be the project's, whatever the block carries.
        InForce::NoKey => return Seal::Absent,
        InForce::Keys(keys) => keys,
    };
    match block.sealed_by.iter().find(|key| keys.holds(**key)) {
        Some(key) => Seal::Present(*key),
        None if block.holds_a_seal_not_judged => Seal::NotJudged,
        None => Seal::Absent,
    }
}

/// The `project` statement that stands.
struct Standing {
    /// Its id.
    id: StatementId,
    /// The keys that it names.
    maintainers: Maintainers,
}

/// What is known of a record at one point of the walk along its history.
struct Reading<'record> {
    /// The record.
    record: &'record RecordId,
    /// The `project` statement that stands, or, where `open` holds a statement, the last one
    /// that is known to stand. None before the root.
    stands: Option<Standing>,
    /// The `project` statements that count or counted.
    counted: BTreeSet<StatementId>,
    /// The successors of which the rules cannot tell whether they count.
    open: BTreeSet<StatementId>,
    /// Every statement id that an act created.
    created: BTreeSet<StatementId>,
    /// Whether `open` held a statement when the block began that is being judged, or holds
    /// one now: the keys in force are then not known from the next block on.
    not_known_from_the_next_block: bool,
}

impl Reading<'_> {
    /// Judges an act that creates a `project` statement. `maintainers` are the keys that it
    /// names, or `None` where its format is not known. Returns `None` for the root where it
    /// does not count or is not judged.
    fn creates(
        &mut self,
        id: &StatementId,
        shape: &Shape,
        maintainers: Option<&Maintainers>,
        seal: Seal,
    ) -> Option<Said> {
        if !self.created.insert(id.clone()) {
            return Some(Said::Nothing);
        }
        let said = match (shape, maintainers) {
            (Shape::Root, _) if id != self.record.root() => Said::Nothing,
            (Shape::Root, Some(maintainers)) => {
                // K-1.
                if !matches!(seal, Seal::Present(_)) {
                    return None;
                }
                self.now_stands(id, maintainers);
                Said::TheRoot
            }
            // The walk does not begin where the root is in a format that is not known.
            (Shape::Root, None) => Said::Nothing,
            (Shape::Successor { record, .. }, _) if record != self.record => Said::Nothing,
            (Shape::Successor { replaces, .. }, Some(maintainers)) => {
                self.successor(id, maintainers, replaces, seal)
            }
            (Shape::Successor { .. }, None) => match seal {
                // No format lets a `project` statement count without the project's seal.
                Seal::Absent => Said::DoesNotCountInAFormatNotKnown,
                // Whether it counts is not known, whatever it replaces.
                Seal::Present(_) | Seal::NotJudged => self.may_stand(id),
            },
        };
        Some(said)
    }

    /// Takes a successor as one of which the rules cannot tell whether it counts.
    fn may_stand(&mut self, id: &StatementId) -> Said {
        self.open.insert(id.clone());
        self.not_known_from_the_next_block = true;
        Said::NotJudged
    }

    /// Judges a successor of this record in the format that this regn knows (K-2, K-5).
    fn successor(
        &mut self,
        id: &StatementId,
        maintainers: &Maintainers,
        replaces: &StatementId,
        seal: Seal,
    ) -> Said {
        if self
            .stands
            .as_ref()
            .is_some_and(|stands| stands.id == *replaces)
        {
            match seal {
                // Where a successor may stand, `stands` is only the last statement that is
                // known to stand: a successor of it counts in one reading and not in another.
                Seal::Present(_) if self.open.is_empty() => {
                    self.now_stands(id, maintainers);
                    Said::Counts
                }
                Seal::Absent => Said::Proposal,
                Seal::Present(_) | Seal::NotJudged => self.may_stand(id),
            }
        } else if self.open.contains(replaces) {
            // It replaces a successor that may stand, so this one may count as well.
            self.may_stand(id)
        } else if self.counted.contains(replaces) {
            by_the_seal(FaultOfARecord::ReplacesWhatDoesNotStand, seal)
        } else {
            Said::ReplacesWhatNeverStood
        }
    }

    /// Judges an act that deletes the file of a `project` statement (K-6).
    fn deletes(&self, id: &StatementId, seal: Seal) -> Said {
        if self.counted.contains(id) {
            by_the_seal(FaultOfARecord::ProjectStatementDeleted, seal)
        } else if self.open.contains(id) {
            Said::NotJudged
        } else {
            Said::Nothing
        }
    }

    /// Takes a statement that counts as the one that stands, from its own patch on.
    fn now_stands(&mut self, id: &StatementId, maintainers: &Maintainers) {
        self.counted.insert(id.clone());
        self.stands = Some(Standing {
            id: id.clone(),
            maintainers: maintainers.clone(),
        });
    }
}

/// Says whose a fault is: only what the project sealed is the record's.
fn by_the_seal(fault: FaultOfARecord, seal: Seal) -> Said {
    match seal {
        Seal::Present(_) => Said::Fault(fault),
        Seal::Absent => Said::WouldBeAFault(fault),
        Seal::NotJudged => Said::FaultNotJudged(fault),
    }
}
