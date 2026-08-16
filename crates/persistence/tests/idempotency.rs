//! Idempotency tests (plan §7.2, §3.1).

mod common;

use common::{envelope, rename, repo};
use okpcb_persistence::{CommitOutcome, PersistenceError};

fn commit_first(
    repo: &okpcb_persistence::Repository,
    project: &str,
) -> okpcb_contracts::wire::OperationResult {
    match repo
        .commit(project, &envelope("op_a", 0, true, vec![rename("First")]))
        .expect("commit")
    {
        CommitOutcome::Committed(result) => result,
        CommitOutcome::Replayed(_) => panic!("expected fresh commit"),
    }
}

#[test]
fn exact_retry_returns_replay_without_advancing_head() {
    let repo = repo();
    repo.create_project("P").expect("create");

    let original = commit_first(&repo, "proj_000000");
    assert!(original.persisted);
    assert!(!original.replayed);
    assert_eq!(original.revision, 1);

    let replay = match repo
        .commit(
            "proj_000000",
            &envelope("op_a", 0, true, vec![rename("First")]),
        )
        .expect("replay")
    {
        CommitOutcome::Replayed(result) => result,
        CommitOutcome::Committed(_) => panic!("expected replay"),
    };

    assert!(replay.persisted);
    assert!(replay.replayed);
    assert_eq!(replay.revision, 1);
    assert_eq!(replay.previous_revision, original.previous_revision);
    assert_eq!(replay.results, original.results);
    assert_eq!(replay.project_id, original.project_id);
    assert_eq!(replay.op_id, original.op_id);

    // Head did not advance.
    assert_eq!(repo.head_revision("proj_000000").expect("head"), Some(1));
    // History has exactly one row.
    assert_eq!(
        repo.history("proj_000000")
            .expect("history")
            .envelopes
            .len(),
        1
    );
}

#[test]
fn same_op_id_different_author_conflicts() {
    let repo = repo();
    repo.create_project("P").expect("create");
    commit_first(&repo, "proj_000000");

    let mut env = envelope("op_a", 1, true, vec![rename("First")]);
    env.author = "agent:someone-else".to_string();
    let err = repo.commit("proj_000000", &env).unwrap_err();
    assert!(
        matches!(err, PersistenceError::OpIdConflict { .. }),
        "{err:?}"
    );
}

#[test]
fn same_op_id_different_revision_conflicts() {
    let repo = repo();
    repo.create_project("P").expect("create");
    commit_first(&repo, "proj_000000");

    let env = envelope("op_a", 1, true, vec![rename("First")]);
    let err = repo.commit("proj_000000", &env).unwrap_err();
    assert!(
        matches!(err, PersistenceError::OpIdConflict { .. }),
        "{err:?}"
    );
}

#[test]
fn same_op_id_different_strict_flag_conflicts() {
    let repo = repo();
    repo.create_project("P").expect("create");
    commit_first(&repo, "proj_000000");

    let env = envelope("op_a", 1, false, vec![rename("First")]);
    let err = repo.commit("proj_000000", &env).unwrap_err();
    assert!(
        matches!(err, PersistenceError::OpIdConflict { .. }),
        "{err:?}"
    );
}

#[test]
fn same_op_id_different_operation_conflicts() {
    let repo = repo();
    repo.create_project("P").expect("create");
    commit_first(&repo, "proj_000000");

    let env = envelope("op_a", 1, true, vec![rename("Different")]);
    let err = repo.commit("proj_000000", &env).unwrap_err();
    assert!(
        matches!(err, PersistenceError::OpIdConflict { .. }),
        "{err:?}"
    );
}

#[test]
fn same_op_id_different_operation_order_conflicts() {
    let repo = repo();
    repo.create_project("P").expect("create");

    repo.commit(
        "proj_000000",
        &envelope("op_multi", 0, true, vec![rename("A"), rename("B")]),
    )
    .expect("commit");

    let env = envelope("op_multi", 1, true, vec![rename("B"), rename("A")]);
    let err = repo.commit("proj_000000", &env).unwrap_err();
    assert!(
        matches!(err, PersistenceError::OpIdConflict { .. }),
        "{err:?}"
    );
}

#[test]
fn failed_request_does_not_reserve_op_id() {
    let repo = repo();
    repo.create_project("P").expect("create");

    // Stale revision fails.
    let err = repo
        .commit("proj_000000", &envelope("op_x", 5, true, vec![rename("X")]))
        .unwrap_err();
    assert!(matches!(err, PersistenceError::RevisionConflict { .. }));

    // The same op_id now succeeds as a fresh commit (not a conflict/replay).
    let outcome = repo
        .commit("proj_000000", &envelope("op_x", 0, true, vec![rename("X")]))
        .expect("commit");
    assert!(matches!(outcome, CommitOutcome::Committed(_)));
    assert_eq!(repo.head_revision("proj_000000").expect("head"), Some(1));
}

#[test]
fn dry_run_does_not_reserve_op_id() {
    let repo = repo();
    repo.create_project("P").expect("create");

    let validated = repo
        .validate(
            "proj_000000",
            &envelope("op_dry", 0, true, vec![rename("D")]),
        )
        .expect("validate");
    assert!(!validated.persisted);

    // Commit with the same op_id is a fresh commit, not a replay.
    let outcome = repo
        .commit(
            "proj_000000",
            &envelope("op_dry", 0, true, vec![rename("D")]),
        )
        .expect("commit");
    assert!(matches!(outcome, CommitOutcome::Committed(_)));
}

#[test]
fn canonically_equivalent_json_replays() {
    let repo = repo();
    repo.create_project("P").expect("create");
    commit_first(&repo, "proj_000000");

    // Reconstruct the same envelope from JSON with a different key order.
    let scrambled = r#"{
        "operations": [{"name": "First", "type": "set_project_name"}],
        "strict_drc": true,
        "author": "agent:test",
        "op_id": "op_a",
        "expected_revision": 0
    }"#;
    let value: serde_json::Value = serde_json::from_str(scrambled).expect("parse");
    let env: okpcb_contracts::wire::OperationEnvelope =
        serde_json::from_value(value).expect("deserialize");

    let outcome = repo.commit("proj_000000", &env).expect("commit");
    assert!(matches!(outcome, CommitOutcome::Replayed(_)));
}
