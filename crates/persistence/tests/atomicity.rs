//! Atomicity tests (plan §7.2, §3.3, §9 criterion 11).
//!
//! A commit writes the operation log, idempotency key, optional snapshot, and
//! head revision in one `BEGIN IMMEDIATE` transaction. A fault at any write
//! point must roll back every earlier write.

mod common;

use common::{envelope, rename, repo};
use okpcb_persistence::{CommitOutcome, PersistenceError};

fn atomic_repo() -> okpcb_persistence::Repository {
    // Snapshot every revision so every write point is exercised.
    repo().with_snapshot_interval(1)
}

#[test]
fn successful_commit_writes_all_rows_atomically() {
    let repo = atomic_repo();
    repo.create_project("P").expect("create");

    let outcome = repo
        .commit(
            "proj_000000",
            &envelope("op_1", 0, true, vec![rename("One")]),
        )
        .expect("commit");
    assert!(matches!(outcome, CommitOutcome::Committed(_)));

    assert_eq!(repo.head_revision("proj_000000").expect("head"), Some(1));
    assert_eq!(
        repo.history("proj_000000")
            .expect("history")
            .envelopes
            .len(),
        1
    );
    assert_eq!(
        repo.snapshot_count("proj_000000").expect("snapshots"),
        2,
        "genesis + rev 1"
    );

    // Idempotency key was reserved.
    let replay = repo
        .commit(
            "proj_000000",
            &envelope("op_1", 0, true, vec![rename("One")]),
        )
        .expect("replay");
    assert!(matches!(replay, CommitOutcome::Replayed(_)));
}

#[test]
fn fault_at_each_write_point_rolls_back_everything() {
    for write_index in 1..=4 {
        let repo = atomic_repo().fail_commit_on_write(write_index);
        repo.create_project("P").expect("create");

        let result = repo.commit(
            "proj_000000",
            &envelope("op_1", 0, true, vec![rename("One")]),
        );
        assert!(
            matches!(result, Err(PersistenceError::Internal(_))),
            "write {write_index}: expected injected fault, got {result:?}"
        );

        // Nothing was persisted.
        assert_eq!(repo.head_revision("proj_000000").expect("head"), Some(0));
        assert!(
            repo.history("proj_000000")
                .expect("history")
                .envelopes
                .is_empty()
        );
        assert_eq!(
            repo.snapshot_count("proj_000000").expect("snapshots"),
            1,
            "genesis only"
        );

        // The op_id was not reserved, so a fresh commit succeeds.
        let outcome = repo
            .commit(
                "proj_000000",
                &envelope("op_1", 0, true, vec![rename("One")]),
            )
            .expect("fresh commit");
        assert!(matches!(outcome, CommitOutcome::Committed(_)));
        assert_eq!(repo.head_revision("proj_000000").expect("head"), Some(1));
    }
}

#[test]
fn reducer_failure_writes_nothing() {
    let repo = atomic_repo();
    repo.create_project("P").expect("create");

    // A semantically-invalid operation fails reduction after the head snapshot
    // is read (set_fab_part references an unknown part).
    let env = envelope(
        "op_bad",
        0,
        true,
        vec![
            rename("One"),
            okpcb_contracts::wire::Operation::SetFabPart {
                fab_part: serde_json::json!({
                    "part_id": "nope",
                    "lcsc_part": null,
                    "dnp": false,
                    "rotation_offset_mdeg": 0,
                }),
            },
        ],
    );
    let result = repo.commit("proj_000000", &env);
    assert!(
        matches!(result, Err(PersistenceError::SemanticInvalid { .. })),
        "{result:?}"
    );

    assert_eq!(repo.head_revision("proj_000000").expect("head"), Some(0));
    assert!(
        repo.history("proj_000000")
            .expect("history")
            .envelopes
            .is_empty()
    );
    assert_eq!(repo.snapshot_count("proj_000000").expect("snapshots"), 1);
}
