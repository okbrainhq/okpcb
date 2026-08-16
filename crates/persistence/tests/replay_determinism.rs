//! Replay-determinism test (plan §7.5).
//!
//! Restoring from a checkpointed snapshot plus the appended log must be
//! byte-identical to replaying every operation from genesis.

mod common;

use common::{FixedIds, envelope, rename, validators};
use okpcb_contracts::canonical_json::canonicalize;
use okpcb_persistence::Repository;
use okpcb_persistence::clock::ManualClock;

fn run_once() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("db.sqlite");
    let clock = ManualClock::new(1_000_000_000_000);

    let project_id = {
        let repo = Repository::open(&path, validators())
            .expect("open")
            .with_clock(clock.clone())
            .with_id_generator(FixedIds::new())
            .with_snapshot_interval(100);
        let snap = repo.create_project("start").expect("create");
        let pid = snap.id.clone();
        for i in 0..250u64 {
            repo.commit(
                &pid,
                &envelope(
                    &format!("op_{i:04}"),
                    i,
                    true,
                    vec![rename(&format!("name-{i}"))],
                ),
            )
            .expect("commit");
        }
        assert_eq!(repo.head_revision(&pid).expect("head"), Some(250));
        pid
    };

    let canonical_of = |snap: &okpcb_contracts::wire::ProjectSnapshot| {
        canonicalize(&serde_json::to_value(snap).expect("serialize"))
            .expect("canonicalize")
            .into_bytes()
    };

    // Capture canonical head bytes from a fresh open.
    let head_bytes = {
        let repo = Repository::open(&path, validators())
            .expect("open")
            .with_clock(clock.clone())
            .with_snapshot_interval(100);
        let snap = repo.get_project(&project_id).expect("get").expect("some");
        assert_eq!(snap.revision, 250);
        canonical_of(&snap)
    };

    // Checkpointed restore: snapshot at revision 200 plus 50 log rows.
    {
        let repo = Repository::open(&path, validators())
            .expect("open")
            .with_clock(clock.clone())
            .with_snapshot_interval(100);
        // genesis (0), 100, and 200.
        assert_eq!(repo.snapshot_count(&project_id).expect("snapshots"), 3);
        let snap = repo.get_project(&project_id).expect("get").expect("some");
        assert_eq!(snap.revision, 250);
        assert_eq!(canonical_of(&snap), head_bytes);
        assert_eq!(snap.name, "name-249");
    }

    // Replay from genesis only.
    {
        let repo = Repository::open(&path, validators())
            .expect("open")
            .with_clock(clock.clone())
            .with_snapshot_interval(100);
        repo.remove_non_genesis_snapshots(&project_id)
            .expect("remove");
        assert_eq!(repo.snapshot_count(&project_id).expect("snapshots"), 1);

        let snap = repo.get_project(&project_id).expect("get").expect("some");
        assert_eq!(snap.revision, 250);
        assert_eq!(snap.name, "name-249");
        assert_eq!(canonical_of(&snap), head_bytes);

        let history = repo.history(&project_id).expect("history");
        assert_eq!(history.envelopes.len(), 250);
    }

    drop(dir);
}

#[test]
fn replay_from_genesis_matches_checkpointed_restore() {
    run_once();
    run_once();
}
