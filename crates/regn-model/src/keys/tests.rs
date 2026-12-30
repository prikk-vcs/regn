//! Tests of the rules for the keys of a record: the prepared sequences of RFC 002, section 12.
//!
//! Every sequence writes out every answer: the keys in force and the project's seal of each
//! block, and what the rules say of each act.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    clippy::panic,
    clippy::unreachable,
    clippy::disallowed_methods
)]

use super::{
    Act, Answer, Block, FaultOfARecord, InForce, Judged, JudgedAct, JudgedBlock, Said, Seal,
    Stands, judge,
};
use crate::{Links, Maintainers, Name, Project, PublicKey, RecordId, Shape, StatementId};

/// The fault of a successor of a statement that no longer stands.
const STALE: FaultOfARecord = FaultOfARecord::ReplacesWhatDoesNotStand;

/// The fault of a deleted file.
const DELETED: FaultOfARecord = FaultOfARecord::ProjectStatementDeleted;

/// The key whose 32 bytes are all `byte`.
fn key(byte: u8) -> PublicKey {
    PublicKey::new(&format!("{byte:02x}").repeat(32)).unwrap()
}

/// The id of the `project` statement that the patch of all `byte` created.
fn id(byte: u8) -> StatementId {
    StatementId::new(&format!(
        "{}/project-{byte:016x}",
        format!("{byte:02x}").repeat(32)
    ))
    .unwrap()
}

/// The record of these tests: its root is the statement of patch 01.
fn record() -> RecordId {
    RecordId::new(&id(0x01).to_string()).unwrap()
}

/// Another record, whose root is the statement of patch e1.
fn another_record() -> RecordId {
    RecordId::new(&id(0xe1).to_string()).unwrap()
}

/// The maintainers with these keys.
fn maintainers(keys: &[u8]) -> Maintainers {
    Maintainers::new(keys.iter().map(|byte| key(*byte)).collect()).unwrap()
}

/// An act that creates a `project` statement.
fn creates(patch: u8, shape: Shape, keys: &[u8]) -> Act {
    let statement = Project {
        speaker: key(0xaa),
        shape,
        name: Name::new("Example project").unwrap(),
        maintainers: maintainers(keys),
        about: None,
        links: Links::default(),
    };
    Act::Creates {
        id: id(patch),
        statement: Box::new(statement),
    }
}

/// The shape of a successor of the record that replaces the statement of the patch
/// `replaces`.
fn replacing(replaces: u8) -> Shape {
    Shape::Successor {
        record: record(),
        replaces: id(replaces),
    }
}

/// The root of the record, which names `keys`.
fn root(keys: &[u8]) -> Act {
    creates(0x01, Shape::Root, keys)
}

/// A successor of the record: the statement of `patch`, which replaces the statement of the
/// patch `replaces` and names `keys`.
fn successor(patch: u8, replaces: u8, keys: &[u8]) -> Act {
    creates(patch, replacing(replaces), keys)
}

/// A successor of the record in a format that this regn does not know.
fn successor_in_a_format_not_known(patch: u8, replaces: u8) -> Act {
    Act::CreatesInAFormatNotKnown {
        id: id(patch),
        shape: replacing(replaces),
    }
}

/// An act that deletes the file of the statement of `patch`.
fn deletes(patch: u8) -> Act {
    Act::Deletes { id: id(patch) }
}

/// A block whose seals by `seals` are in order, and which carries no seal that could not be
/// judged.
fn block(seals: &[u8], acts: Vec<Act>) -> Block {
    Block {
        sealed_by: seals.iter().map(|byte| key(*byte)).collect(),
        holds_a_seal_not_judged: false,
        acts,
    }
}

/// A block as [`block`], which also carries a seal that could not be judged.
fn block_with_a_seal_not_judged(seals: &[u8], acts: Vec<Act>) -> Block {
    Block {
        holds_a_seal_not_judged: true,
        ..block(seals, acts)
    }
}

/// The answer for one block: each act by the patch of its statement.
fn judged(keys_in_force: InForce, seal: Seal, acts: &[(u8, Said)]) -> JudgedBlock {
    let acts = acts
        .iter()
        .map(|(patch, said)| JudgedAct {
            id: id(*patch),
            said: *said,
        })
        .collect();
    JudgedBlock {
        keys_in_force,
        seal,
        acts,
    }
}

/// The answer for a record whose root counts, and in which the statement of `patch` stands at
/// the end.
fn stands(patch: u8, blocks: Vec<JudgedBlock>) -> Answer {
    Answer::Judged(Judged {
        blocks,
        stands: Stands::Known(id(patch)),
    })
}

/// The answer for a record whose root counts, and in which the rules cannot tell what stands
/// at the end: the statement of `patch` was the last that is known to have stood.
fn last_known(patch: u8, blocks: Vec<JudgedBlock>) -> Answer {
    Answer::Judged(Judged {
        blocks,
        stands: Stands::NotKnown {
            last_known: id(patch),
        },
    })
}

/// These keys are in force.
fn keys(keys: &[u8]) -> InForce {
    InForce::Keys(maintainers(keys))
}

/// The project's seal by this key.
fn present(byte: u8) -> Seal {
    Seal::Present(key(byte))
}

// holds: SEC-13
#[test]
fn a_root_that_no_named_key_sealed_does_not_count() {
    // The root names key 01. Key 09 sealed its block, and key 09 is a key of the copy only.
    let history = [
        block(&[0x09], vec![root(&[0x01])]),
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
    ];
    assert_eq!(
        judge(&record(), &history),
        Answer::TheRootDoesNotCount { block: 0 }
    );
    // The root's block is not the first one.
    let later = [
        block(&[0x01], vec![]),
        block(&[0x01], vec![]),
        block(&[0x09, 0x08], vec![root(&[0x01, 0x02])]),
    ];
    assert_eq!(
        judge(&record(), &later),
        Answer::TheRootDoesNotCount { block: 2 }
    );
    // A seal by a named key on another block does not make the root count.
    let elsewhere = [block(&[0x09], vec![root(&[0x01])]), block(&[0x01], vec![])];
    assert_eq!(
        judge(&record(), &elsewhere),
        Answer::TheRootDoesNotCount { block: 0 }
    );
    // A block that nobody sealed.
    assert_eq!(
        judge(&record(), &[block(&[], vec![root(&[0x01])])]),
        Answer::TheRootDoesNotCount { block: 0 }
    );
}

// holds: SEC-13
#[test]
fn a_root_whose_seal_is_not_judged_is_not_judged() {
    let history = [
        block_with_a_seal_not_judged(&[], vec![root(&[0x01])]),
        block(&[0x01], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        Answer::TheRootIsNotJudged { block: 0 }
    );
    let with_another = [
        block(&[0x01], vec![]),
        block_with_a_seal_not_judged(&[0x09], vec![root(&[0x01])]),
    ];
    assert_eq!(
        judge(&record(), &with_another),
        Answer::TheRootIsNotJudged { block: 1 }
    );
    // A seal in order by a named key is enough, whatever else the block carries.
    let named = [block_with_a_seal_not_judged(
        &[0x09, 0x01],
        vec![root(&[0x01])],
    )];
    assert_eq!(
        judge(&record(), &named),
        stands(
            0x01,
            vec![judged(
                keys(&[0x01]),
                present(0x01),
                &[(0x01, Said::TheRoot)]
            )]
        )
    );
}

// holds: SEC-13
#[test]
fn the_roots_own_block_carries_the_projects_seal() {
    // What a contribution in the root's own block is judged by: the project's seal on that
    // block, by the keys that the root names.
    let history = [
        block(&[0x09], vec![]),
        // Before the root no key is in force: no seal can be the project's, whatever the
        // block carries, and whichever key sealed it.
        block_with_a_seal_not_judged(&[0x01], vec![]),
        block(&[0x02], vec![root(&[0x01, 0x02])]),
        block(&[0x09, 0x01], vec![]),
        block(&[0x09], vec![]),
        block(&[], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x01,
            vec![
                judged(InForce::NoKey, Seal::Absent, &[]),
                judged(InForce::NoKey, Seal::Absent, &[]),
                judged(keys(&[0x01, 0x02]), present(0x02), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01, 0x02]), present(0x01), &[]),
                judged(keys(&[0x01, 0x02]), Seal::Absent, &[]),
                judged(keys(&[0x01, 0x02]), Seal::Absent, &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn of_several_seals_by_keys_in_force_the_first_is_named() {
    let history = [block(&[0x09, 0x02, 0x01], vec![root(&[0x01, 0x02])])];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x01,
            vec![judged(
                keys(&[0x01, 0x02]),
                present(0x02),
                &[(0x01, Said::TheRoot)]
            )]
        )
    );
}

// holds: SEC-13
#[test]
fn a_successor_sealed_by_a_key_that_is_not_in_force_is_a_proposal() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        // Key 09 is a key of the copy. The successor would bring in key 02.
        block(&[0x09], vec![successor(0x02, 0x01, &[0x02])]),
        // Nothing changed: key 02 is not in force, and key 01 still is.
        block(&[0x02], vec![]),
        block(&[0x01], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x01,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), Seal::Absent, &[(0x02, Said::Proposal)]),
                judged(keys(&[0x01]), Seal::Absent, &[]),
                judged(keys(&[0x01]), present(0x01), &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_successor_cannot_seal_itself_into_the_record() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        // Sealed only by the key that the successor introduces.
        block(&[0x02], vec![successor(0x02, 0x01, &[0x02])]),
        block(&[0x02], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x01,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), Seal::Absent, &[(0x02, Said::Proposal)]),
                judged(keys(&[0x01]), Seal::Absent, &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_successor_that_counts_brings_its_keys_in_force_from_the_next_block() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02, 0x03])]),
        block(&[0x03], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                // At its own block the keys of the root are in force still.
                judged(keys(&[0x01]), present(0x01), &[(0x02, Said::Counts)]),
                judged(keys(&[0x02, 0x03]), present(0x03), &[]),
            ]
        )
    );
    // In the root's own block, after the root.
    let one_block = [
        block(&[0x01], vec![root(&[0x01]), successor(0x02, 0x01, &[0x02])]),
        block(&[0x01], vec![]),
    ];
    assert_eq!(
        judge(&record(), &one_block),
        stands(
            0x02,
            vec![
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[(0x01, Said::TheRoot), (0x02, Said::Counts)]
                ),
                judged(keys(&[0x02]), Seal::Absent, &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn of_two_successors_of_one_statement_in_two_blocks_the_second_is_a_fault() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
        // The project, by its key of today, seals a second successor of the root.
        block(&[0x02], vec![successor(0x03, 0x01, &[0x03])]),
        block(&[0x02], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), present(0x01), &[(0x02, Said::Counts)]),
                judged(keys(&[0x02]), present(0x02), &[(0x03, Said::Fault(STALE))]),
                // The fault changed nothing: the keys of the first successor are in force.
                judged(keys(&[0x02]), present(0x02), &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn of_two_successors_of_one_statement_in_one_block_the_first_counts() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block(
            &[0x01],
            vec![
                successor(0x02, 0x01, &[0x02]),
                successor(0x03, 0x01, &[0x03]),
            ],
        ),
        block(&[0x02], vec![]),
        block(&[0x03], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[(0x02, Said::Counts), (0x03, Said::Fault(STALE))]
                ),
                judged(keys(&[0x02]), present(0x02), &[]),
                judged(keys(&[0x02]), Seal::Absent, &[]),
            ]
        )
    );
    // A chain in one block: the second replaces the first, and both count.
    let chain = [
        block(
            &[0x01],
            vec![
                root(&[0x01]),
                successor(0x02, 0x01, &[0x02]),
                successor(0x03, 0x02, &[0x03]),
            ],
        ),
        block(&[0x03], vec![]),
    ];
    assert_eq!(
        judge(&record(), &chain),
        stands(
            0x03,
            vec![
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[
                        (0x01, Said::TheRoot),
                        (0x02, Said::Counts),
                        (0x03, Said::Counts)
                    ]
                ),
                judged(keys(&[0x03]), present(0x03), &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_seal_by_a_key_that_was_in_force_earlier_says_nothing() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
        // Key 01 was in force until here. It seals a successor of the statement that stands:
        // a proposal.
        block(&[0x01], vec![successor(0x03, 0x02, &[0x01])]),
        block(&[0x01, 0x02], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), present(0x01), &[(0x02, Said::Counts)]),
                judged(keys(&[0x02]), Seal::Absent, &[(0x03, Said::Proposal)]),
                judged(keys(&[0x02]), present(0x02), &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_successor_of_a_statement_that_no_longer_stands_is_judged_by_the_projects_seal() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
        // Each of the next three blocks holds a second successor of the root, which stands
        // no more. The project sealed the first of them.
        block(&[0x02], vec![successor(0x03, 0x01, &[0x03])]),
        // Key 01 was in force earlier and is no more; key 09 is a key of the copy. The
        // project did not seal this block: the act waits.
        block(&[0x01, 0x09], vec![successor(0x04, 0x01, &[0x04])]),
        // The rules cannot tell whether key 02 sealed this block. If it did, the record has
        // the fault: so the answer is not "no fault".
        block_with_a_seal_not_judged(&[0x09], vec![successor(0x05, 0x01, &[0x05])]),
        block(&[0x02], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), present(0x01), &[(0x02, Said::Counts)]),
                judged(keys(&[0x02]), present(0x02), &[(0x03, Said::Fault(STALE))]),
                judged(
                    keys(&[0x02]),
                    Seal::Absent,
                    &[(0x04, Said::WouldBeAFault(STALE))]
                ),
                judged(
                    keys(&[0x02]),
                    Seal::NotJudged,
                    &[(0x05, Said::FaultNotJudged(STALE))]
                ),
                // None of the three changed anything.
                judged(keys(&[0x02]), present(0x02), &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn deleting_the_file_of_a_project_statement_ends_nothing() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        // The file of the statement that stands is deleted, in a block that the project sealed.
        block(&[0x01], vec![deletes(0x01)]),
        // The root still stands, and its keys are in force.
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
        // In a block that the project did not seal, the deletion waits: of the statement that
        // stands, and of one that counted and stands no more.
        block(&[0x09], vec![deletes(0x02), deletes(0x01)]),
        // In a block whose seal the rules cannot judge.
        block_with_a_seal_not_judged(&[0x01], vec![deletes(0x02)]),
        block(&[0x02], vec![deletes(0x01)]),
        block(&[0x02], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[(0x01, Said::Fault(DELETED))]
                ),
                judged(keys(&[0x01]), present(0x01), &[(0x02, Said::Counts)]),
                judged(
                    keys(&[0x02]),
                    Seal::Absent,
                    &[
                        (0x02, Said::WouldBeAFault(DELETED)),
                        (0x01, Said::WouldBeAFault(DELETED))
                    ]
                ),
                judged(
                    keys(&[0x02]),
                    Seal::NotJudged,
                    &[(0x02, Said::FaultNotJudged(DELETED))]
                ),
                judged(
                    keys(&[0x02]),
                    present(0x02),
                    &[(0x01, Said::Fault(DELETED))]
                ),
                // Nothing ended: the successor stands, and its keys are in force.
                judged(keys(&[0x02]), present(0x02), &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn deleting_the_file_of_a_statement_that_never_counted_is_nothing() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block(&[0x09], vec![successor(0x02, 0x01, &[0x02])]),
        // The proposal, a statement that no act created, and the root of another record.
        block(
            &[0x01],
            vec![
                deletes(0x02),
                deletes(0x77),
                creates(0xe1, Shape::Root, &[0x01]),
                deletes(0xe1),
            ],
        ),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x01,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), Seal::Absent, &[(0x02, Said::Proposal)]),
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[
                        (0x02, Said::Nothing),
                        (0x77, Said::Nothing),
                        (0xe1, Said::Nothing),
                        (0xe1, Said::Nothing)
                    ]
                ),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_block_whose_seal_is_not_judged_and_that_holds_no_successor_changes_nothing() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block_with_a_seal_not_judged(&[], vec![]),
        block_with_a_seal_not_judged(&[0x09], vec![]),
        // A seal in order by a key in force is the project's, whatever else the block carries.
        block_with_a_seal_not_judged(&[0x01], vec![]),
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
        block(&[0x02], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), Seal::NotJudged, &[]),
                judged(keys(&[0x01]), Seal::NotJudged, &[]),
                judged(keys(&[0x01]), present(0x01), &[]),
                judged(keys(&[0x01]), present(0x01), &[(0x02, Said::Counts)]),
                judged(keys(&[0x02]), present(0x02), &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_successor_in_a_block_whose_seal_is_not_judged_leaves_the_keys_not_known() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
        // The rules cannot tell whether key 02 sealed this block. Its second act replaces what
        // stands as well, and its third replaces the root, which stands no more whatever the
        // first act did.
        block_with_a_seal_not_judged(
            &[0x09],
            vec![
                successor(0x03, 0x02, &[0x03]),
                successor(0x04, 0x02, &[0x04]),
                successor(0x05, 0x01, &[0x05]),
            ],
        ),
        // From here on the keys in force are not known, and no seal is the project's or not
        // the project's: not one by key 02, and not one by key 03.
        block(&[0x02], vec![]),
        block(&[0x03], vec![]),
        block(
            &[0x02, 0x03],
            vec![
                // A successor of a successor that may stand, and one of that one.
                successor(0x06, 0x03, &[0x06]),
                successor(0x07, 0x06, &[0x07]),
                // A successor of the last statement that is known to stand.
                successor(0x08, 0x02, &[0x08]),
                // A successor of a statement that stands no more, whatever was sealed.
                successor(0x0a, 0x01, &[0x0a]),
                // A successor of a statement that no act created.
                successor(0x0b, 0x77, &[0x0b]),
                // The file of a successor that may count; of a statement that counted; of a
                // statement that never counted.
                deletes(0x03),
                deletes(0x02),
                deletes(0x05),
            ],
        ),
        block(&[0x01], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        last_known(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), present(0x01), &[(0x02, Said::Counts)]),
                judged(
                    keys(&[0x02]),
                    Seal::NotJudged,
                    &[
                        (0x03, Said::NotJudged),
                        (0x04, Said::NotJudged),
                        (0x05, Said::FaultNotJudged(STALE))
                    ]
                ),
                judged(InForce::NotKnown, Seal::NotJudged, &[]),
                judged(InForce::NotKnown, Seal::NotJudged, &[]),
                judged(
                    InForce::NotKnown,
                    Seal::NotJudged,
                    &[
                        (0x06, Said::NotJudged),
                        (0x07, Said::NotJudged),
                        (0x08, Said::NotJudged),
                        (0x0a, Said::FaultNotJudged(STALE)),
                        (0x0b, Said::ReplacesWhatNeverStood),
                        (0x03, Said::NotJudged),
                        (0x02, Said::FaultNotJudged(DELETED)),
                        (0x05, Said::Nothing),
                    ]
                ),
                judged(InForce::NotKnown, Seal::NotJudged, &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_successor_in_a_format_that_is_not_known_is_never_said_to_count() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        // Not sealed by the project: it does not count, and nothing changes.
        block(&[0x09], vec![successor_in_a_format_not_known(0x02, 0x01)]),
        block(&[0x01], vec![]),
        // Sealed by the project. The rules cannot tell whether it counts: this regn does not
        // read the file, and does not know what its format asks of a successor.
        block(&[0x01], vec![successor_in_a_format_not_known(0x03, 0x01)]),
        // No seal is the project's or not the project's from here on: not one by the old
        // key. A successor in the format that is known replaces the one that may stand.
        block(&[0x01], vec![successor(0x04, 0x03, &[0x04])]),
        block(
            &[0x04],
            vec![deletes(0x03), successor_in_a_format_not_known(0x05, 0x01)],
        ),
    ];
    assert_eq!(
        judge(&record(), &history),
        last_known(
            0x01,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(
                    keys(&[0x01]),
                    Seal::Absent,
                    &[(0x02, Said::DoesNotCountInAFormatNotKnown)]
                ),
                judged(keys(&[0x01]), present(0x01), &[]),
                judged(keys(&[0x01]), present(0x01), &[(0x03, Said::NotJudged)]),
                judged(
                    InForce::NotKnown,
                    Seal::NotJudged,
                    &[(0x04, Said::NotJudged)]
                ),
                judged(
                    InForce::NotKnown,
                    Seal::NotJudged,
                    &[(0x03, Said::NotJudged), (0x05, Said::NotJudged)]
                ),
            ]
        )
    );
    // In a block whose seal is not judged it is not judged either.
    let not_judged = [
        block(&[0x01], vec![root(&[0x01])]),
        block_with_a_seal_not_judged(&[0x09], vec![successor_in_a_format_not_known(0x02, 0x01)]),
        block(&[0x01], vec![]),
    ];
    assert_eq!(
        judge(&record(), &not_judged),
        last_known(
            0x01,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), Seal::NotJudged, &[(0x02, Said::NotJudged)]),
                judged(InForce::NotKnown, Seal::NotJudged, &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn after_a_successor_in_a_format_that_is_not_known_its_own_block_is_not_judged_by_it() {
    // A successor that this regn can read takes its place in the same block. In one reading
    // it counts and brings key 03 in force. In another the first file is refused by a regn
    // that knows its format, and 03 replaces what never stood. The rules say neither.
    let replaced_at_once = [
        block(&[0x01], vec![root(&[0x01])]),
        block(
            &[0x01],
            vec![
                successor_in_a_format_not_known(0x02, 0x01),
                successor(0x03, 0x02, &[0x03]),
            ],
        ),
        block(&[0x03], vec![]),
        block(&[0x01], vec![]),
    ];
    assert_eq!(
        judge(&record(), &replaced_at_once),
        last_known(
            0x01,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[(0x02, Said::NotJudged), (0x03, Said::NotJudged)]
                ),
                judged(InForce::NotKnown, Seal::NotJudged, &[]),
                judged(InForce::NotKnown, Seal::NotJudged, &[]),
            ]
        )
    );
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
        block(
            &[0x02],
            vec![
                successor_in_a_format_not_known(0x03, 0x02),
                // A successor of the last statement that is known to stand: it counts if the
                // one before it does not, and is a fault if that one does.
                successor(0x04, 0x02, &[0x04]),
                // What holds in every reading stays what it is: the root stopped standing
                // before this block, its file is the file of a statement that counted, and
                // no act created the statement of patch 77.
                successor(0x05, 0x01, &[0x05]),
                deletes(0x01),
                successor(0x06, 0x77, &[0x06]),
                // The file of the successor that may stand.
                deletes(0x03),
            ],
        ),
        block(&[0x02], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        last_known(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), present(0x01), &[(0x02, Said::Counts)]),
                judged(
                    keys(&[0x02]),
                    present(0x02),
                    &[
                        (0x03, Said::NotJudged),
                        (0x04, Said::NotJudged),
                        (0x05, Said::Fault(STALE)),
                        (0x01, Said::Fault(DELETED)),
                        (0x06, Said::ReplacesWhatNeverStood),
                        (0x03, Said::NotJudged),
                    ]
                ),
                judged(InForce::NotKnown, Seal::NotJudged, &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_successor_in_a_format_that_is_not_known_is_judged_whatever_it_replaces() {
    let history = [
        // Before the block of the root no key is in force: the project's seal is absent.
        block(&[0x01], vec![successor_in_a_format_not_known(0x0a, 0x01)]),
        block(&[0x01], vec![root(&[0x01])]),
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
        // Without the project's seal: of a statement that no longer stands, and of one that
        // no act created. Neither counts, and neither is a fault or what would be one.
        block(
            &[0x09],
            vec![
                successor_in_a_format_not_known(0x03, 0x01),
                successor_in_a_format_not_known(0x04, 0x77),
            ],
        ),
        block(&[0x02], vec![]),
        // With the project's seal: the rules do not know what that format lets count.
        block(&[0x02], vec![successor_in_a_format_not_known(0x05, 0x77)]),
        block(&[0x02], vec![successor_in_a_format_not_known(0x06, 0x01)]),
    ];
    assert_eq!(
        judge(&record(), &history),
        last_known(
            0x02,
            vec![
                judged(
                    InForce::NoKey,
                    Seal::Absent,
                    &[(0x0a, Said::DoesNotCountInAFormatNotKnown)]
                ),
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), present(0x01), &[(0x02, Said::Counts)]),
                judged(
                    keys(&[0x02]),
                    Seal::Absent,
                    &[
                        (0x03, Said::DoesNotCountInAFormatNotKnown),
                        (0x04, Said::DoesNotCountInAFormatNotKnown)
                    ]
                ),
                // The unsealed ones changed nothing.
                judged(keys(&[0x02]), present(0x02), &[]),
                judged(keys(&[0x02]), present(0x02), &[(0x05, Said::NotJudged)]),
                judged(
                    InForce::NotKnown,
                    Seal::NotJudged,
                    &[(0x06, Said::NotJudged)]
                ),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_root_in_a_format_that_is_not_known_is_not_judged() {
    let in_a_format_not_known = Act::CreatesInAFormatNotKnown {
        id: id(0x01),
        shape: Shape::Root,
    };
    let history = [
        block(&[0x01], vec![]),
        block(&[0x01], vec![in_a_format_not_known]),
        block(&[0x01], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        Answer::TheRootIsInAFormatNotKnown { block: 1 }
    );
    // The statement under the record's id has the shape of a successor: it is no root.
    let no_root = [block(
        &[0x01],
        vec![successor_in_a_format_not_known(0x01, 0x01)],
    )];
    assert_eq!(judge(&record(), &no_root), Answer::NoRoot);
}

// holds: SEC-12
#[test]
fn a_statement_of_another_record_changes_nothing() {
    let of_another = |replaces| Shape::Successor {
        record: another_record(),
        replaces: id(replaces),
    };
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        // Sealed by the project, and naming the statement that stands: but it names another
        // record. Beside it: the root of that record, and a root of a third.
        block(
            &[0x01],
            vec![
                creates(0x02, of_another(0x01), &[0x02]),
                creates(0xe1, Shape::Root, &[0x09]),
                creates(0xe2, Shape::Root, &[0x01]),
            ],
        ),
        // The same in a format that this regn does not know.
        block(
            &[0x01],
            vec![
                creates(0x03, of_another(0xe1), &[0x03]),
                Act::CreatesInAFormatNotKnown {
                    id: id(0x04),
                    shape: of_another(0x01),
                },
                Act::CreatesInAFormatNotKnown {
                    id: id(0xe3),
                    shape: Shape::Root,
                },
            ],
        ),
        block(&[0x02, 0x03, 0x09], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x01,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[
                        (0x02, Said::Nothing),
                        (0xe1, Said::Nothing),
                        (0xe2, Said::Nothing)
                    ]
                ),
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[
                        (0x03, Said::Nothing),
                        (0x04, Said::Nothing),
                        (0xe3, Said::Nothing)
                    ]
                ),
                judged(keys(&[0x01]), Seal::Absent, &[]),
            ]
        )
    );
    // The same history, read for the other record: its root's block carries no seal by the
    // key that its root names.
    assert_eq!(
        judge(&another_record(), &history),
        Answer::TheRootDoesNotCount { block: 1 }
    );
}

// holds: SEC-12
#[test]
fn a_successor_before_the_root_replaces_what_never_stood() {
    let history = [
        // Before the block of the root no key is in force, whoever sealed.
        block(&[0x01], vec![successor(0x02, 0x01, &[0x02])]),
        block_with_a_seal_not_judged(&[0x01], vec![successor(0x03, 0x01, &[0x03])]),
        // In the root's own block, before the root.
        block(&[0x01], vec![successor(0x04, 0x01, &[0x04]), root(&[0x01])]),
        block(&[0x01], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x01,
            vec![
                judged(
                    InForce::NoKey,
                    Seal::Absent,
                    &[(0x02, Said::ReplacesWhatNeverStood)]
                ),
                judged(
                    InForce::NoKey,
                    Seal::Absent,
                    &[(0x03, Said::ReplacesWhatNeverStood)]
                ),
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[(0x04, Said::ReplacesWhatNeverStood), (0x01, Said::TheRoot)]
                ),
                judged(keys(&[0x01]), present(0x01), &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn a_successor_of_a_proposal_replaces_what_never_stood() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        block(&[0x09], vec![successor(0x02, 0x01, &[0x02])]),
        // The project seals a successor of the proposal, and of a statement that no act
        // created. Neither is a fault by these rules.
        block(
            &[0x01],
            vec![
                successor(0x03, 0x02, &[0x03]),
                successor(0x04, 0x77, &[0x04]),
            ],
        ),
        block(&[0x01], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x01,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(keys(&[0x01]), Seal::Absent, &[(0x02, Said::Proposal)]),
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[
                        (0x03, Said::ReplacesWhatNeverStood),
                        (0x04, Said::ReplacesWhatNeverStood)
                    ]
                ),
                judged(keys(&[0x01]), present(0x01), &[]),
            ]
        )
    );
}

// holds: SEC-12
#[test]
fn a_history_without_the_root_holds_no_record() {
    assert_eq!(judge(&record(), &[]), Answer::NoRoot);
    assert_eq!(judge(&record(), &[block(&[0x01], vec![])]), Answer::NoRoot);
    // The root of another record, and a successor that names this one.
    let history = [block(
        &[0x01],
        vec![
            creates(0xe1, Shape::Root, &[0x01]),
            successor(0x02, 0x01, &[0x01]),
        ],
    )];
    assert_eq!(judge(&record(), &history), Answer::NoRoot);
    // Only a deletion of the root's file.
    assert_eq!(
        judge(&record(), &[block(&[0x01], vec![deletes(0x01)])]),
        Answer::NoRoot
    );
    // The statement with the record's id is no root: it names a record.
    let no_root = [block(&[0x01], vec![successor(0x01, 0x01, &[0x01])])];
    assert_eq!(judge(&record(), &no_root), Answer::NoRoot);
}

// holds: SEC-12
#[test]
fn an_id_that_is_created_a_second_time_changes_nothing() {
    let history = [
        block(&[0x01], vec![root(&[0x01])]),
        // The root's id again, with other keys; and a successor twice.
        block(
            &[0x01],
            vec![
                root(&[0x09]),
                successor(0x02, 0x01, &[0x02]),
                successor(0x02, 0x02, &[0x03]),
            ],
        ),
        block(&[0x02], vec![]),
        block(&[0x09, 0x03], vec![]),
    ];
    assert_eq!(
        judge(&record(), &history),
        stands(
            0x02,
            vec![
                judged(keys(&[0x01]), present(0x01), &[(0x01, Said::TheRoot)]),
                judged(
                    keys(&[0x01]),
                    present(0x01),
                    &[
                        (0x01, Said::Nothing),
                        (0x02, Said::Counts),
                        (0x02, Said::Nothing)
                    ]
                ),
                judged(keys(&[0x02]), present(0x02), &[]),
                judged(keys(&[0x02]), Seal::Absent, &[]),
            ]
        )
    );
}

// holds: SEC-13
#[test]
fn the_ids_of_the_faults_are_those_of_the_rfc() {
    assert_eq!(STALE.id(), "replaces-what-does-not-stand");
    assert_eq!(DELETED.id(), "project-statement-deleted");
}
