//! Lease tests (plan §7.3, §6.7).

mod common;

use common::{FixedIds, envelope, rename, validators};
use okpcb_persistence::clock::ManualClock;
use okpcb_persistence::{CommitOutcome, PersistenceError, Repository};

const TTL_MS: i64 = 60_000;

fn lease_repo() -> (Repository, ManualClock) {
    let clock = ManualClock::new(1_000_000_000_000);
    let repo = Repository::open_in_memory(validators())
        .expect("open")
        .with_clock(clock.clone())
        .with_id_generator(FixedIds::new())
        .with_lease_ttl_ms(TTL_MS);
    (repo, clock)
}

#[test]
fn acquire_when_absent() {
    let (repo, _clock) = lease_repo();
    repo.create_project("P").expect("create");

    let state = repo
        .lease_acquire("proj_000000", "agent:a")
        .expect("acquire");
    assert_eq!(state.author, "agent:a");
    assert_eq!(state.acquired_at, 1_000_000_000_000);
    assert_eq!(state.expires_at, Some(1_000_000_060_000));
}

#[test]
fn renew_by_same_author_keeps_acquired_at() {
    let (repo, clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_acquire("proj_000000", "agent:a")
        .expect("acquire");

    clock.advance_ms(10_000);
    let state = repo.lease_acquire("proj_000000", "agent:a").expect("renew");
    assert_eq!(state.acquired_at, 1_000_000_000_000);
    assert_eq!(state.expires_at, Some(1_000_000_070_000));
}

#[test]
fn acquire_by_another_author_conflicts() {
    let (repo, _clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_acquire("proj_000000", "agent:a")
        .expect("acquire");

    let err = repo.lease_acquire("proj_000000", "agent:b").unwrap_err();
    assert!(
        matches!(err, PersistenceError::LeaseConflict { .. }),
        "{err:?}"
    );
}

#[test]
fn matching_author_operation_succeeds() {
    let (repo, _clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_acquire("proj_000000", "agent:a")
        .expect("acquire");

    let mut env = envelope("op_1", 0, true, vec![rename("N")]);
    env.author = "agent:a".to_string();
    let outcome = repo.commit("proj_000000", &env).expect("commit");
    assert!(matches!(outcome, CommitOutcome::Committed(_)));
}

#[test]
fn different_author_operation_fails_without_writes() {
    let (repo, _clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_acquire("proj_000000", "agent:a")
        .expect("acquire");

    let mut env = envelope("op_1", 0, true, vec![rename("N")]);
    env.author = "agent:b".to_string();
    let err = repo.commit("proj_000000", &env).unwrap_err();
    assert!(
        matches!(err, PersistenceError::LeaseConflict { .. }),
        "{err:?}"
    );

    assert_eq!(repo.head_revision("proj_000000").expect("head"), Some(0));
    assert!(
        repo.history("proj_000000")
            .expect("history")
            .envelopes
            .is_empty()
    );
}

#[test]
fn expiry_at_exactly_expires_at() {
    let (repo, clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_acquire("proj_000000", "agent:a")
        .expect("acquire");

    // Before expiry: active.
    clock.advance_ms(TTL_MS - 1);
    assert!(repo.lease_get("proj_000000").expect("get").is_some());

    // At exactly expires_at: expired.
    clock.advance_ms(1);
    assert!(repo.lease_get("proj_000000").expect("get").is_none());
}

#[test]
fn acquire_by_another_author_after_expiry() {
    let (repo, clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_acquire("proj_000000", "agent:a")
        .expect("acquire");

    clock.advance_ms(TTL_MS);
    let state = repo
        .lease_acquire("proj_000000", "agent:b")
        .expect("takeover");
    assert_eq!(state.author, "agent:b");
    assert_eq!(state.acquired_at, 1_000_000_060_000);
}

#[test]
fn release_by_owner() {
    let (repo, _clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_acquire("proj_000000", "agent:a")
        .expect("acquire");

    repo.lease_release("proj_000000", "agent:a")
        .expect("release");
    assert!(repo.lease_get("proj_000000").expect("get").is_none());
}

#[test]
fn release_when_absent_is_idempotent() {
    let (repo, _clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_release("proj_000000", "agent:a")
        .expect("release");
}

#[test]
fn release_by_non_owner_conflicts() {
    let (repo, _clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_acquire("proj_000000", "agent:a")
        .expect("acquire");

    let err = repo.lease_release("proj_000000", "agent:b").unwrap_err();
    assert!(
        matches!(err, PersistenceError::LeaseConflict { .. }),
        "{err:?}"
    );
    assert!(repo.lease_get("proj_000000").expect("get").is_some());
}

#[test]
fn lease_is_excluded_from_snapshot_and_history() {
    let (repo, _clock) = lease_repo();
    repo.create_project("P").expect("create");
    repo.lease_acquire("proj_000000", "agent:a")
        .expect("acquire");
    let mut env = envelope("op_1", 0, true, vec![rename("N")]);
    env.author = "agent:a".to_string();
    repo.commit("proj_000000", &env).expect("commit");

    let snap = repo.get_project("proj_000000").expect("get").expect("some");
    let value = serde_json::to_value(&snap).expect("serialize");
    assert!(value.get("lease").is_none());
    assert!(value.get("author").is_none());

    let history = repo.history("proj_000000").expect("history");
    assert_eq!(history.envelopes.len(), 1);
}

#[test]
fn lease_survives_restart_until_expiry() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("db.sqlite");

    {
        let clock = ManualClock::new(1_000_000_000_000);
        let repo = Repository::open(&path, validators())
            .expect("open")
            .with_clock(clock)
            .with_id_generator(FixedIds::new())
            .with_lease_ttl_ms(TTL_MS);
        repo.create_project("P").expect("create");
        repo.lease_acquire("proj_000000", "agent:a")
            .expect("acquire");
    }

    {
        // Reopen with the same epoch: the stored lease is still active.
        let clock = ManualClock::new(1_000_000_000_000);
        let repo = Repository::open(&path, validators())
            .expect("reopen")
            .with_clock(clock)
            .with_lease_ttl_ms(TTL_MS);
        let state = repo.lease_get("proj_000000").expect("get").expect("active");
        assert_eq!(state.author, "agent:a");
    }

    {
        // Reopen past expiry: the lease is inactive.
        let clock = ManualClock::new(1_000_000_060_000);
        let repo = Repository::open(&path, validators())
            .expect("reopen")
            .with_clock(clock)
            .with_lease_ttl_ms(TTL_MS);
        assert!(repo.lease_get("proj_000000").expect("get").is_none());
    }
    drop(dir);
}
