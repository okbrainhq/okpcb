//! Phase 6 fab replay: restart/genesis replay reproduces fab metadata state.
//!
//! No SQL migration is added; fab operations persist through the existing
//! operation-log/snapshot machinery exactly like every other operation.

mod common;

use okpcb_contracts::wire::Operation;
use serde_json::json;

use common::{add_part_op, envelope, repo, seed_assets};

fn set_fab_part_op(part_id: &str, lcsc: Option<&str>, dnp: bool, offset: i64) -> Operation {
    Operation::SetFabPart {
        fab_part: json!({
            "part_id": part_id,
            "lcsc_part": lcsc,
            "dnp": dnp,
            "rotation_offset_mdeg": offset,
        }),
    }
}

#[test]
fn replay_reproduces_fab_metadata() {
    let repo = repo();
    let pt = seed_assets(&repo);
    repo.create_project("P").expect("create");

    let ops = vec![
        add_part_op("part_a", "R1", &pt),
        set_fab_part_op("part_a", Some("C12345"), true, 90_000),
        Operation::SetFabProfile {
            profile: "jlcpcb".to_string(),
        },
    ];
    let env = envelope("op1", 0, false, ops);
    repo.commit("proj_000000", &env).expect("commit");

    let before = repo.get_project("proj_000000").expect("get").expect("some");
    assert_eq!(before.fab.parts.len(), 1);
    let row = &before.fab.parts[0];
    assert_eq!(row.part_id, "part_a");
    assert_eq!(row.lcsc_part.as_deref(), Some("C12345"));
    assert!(row.dnp);
    assert_eq!(row.rotation_offset_mdeg, 90_000);
    assert_eq!(before.fab.profile, "jlcpcb");

    // Force replay from genesis.
    repo.remove_non_genesis_snapshots("proj_000000")
        .expect("remove");
    let after = repo.get_project("proj_000000").expect("get").expect("some");

    assert_eq!(
        serde_json::to_value(&before).unwrap(),
        serde_json::to_value(&after).unwrap()
    );
}

#[test]
fn set_fab_part_idempotent_op_id_replay() {
    let repo = repo();
    let pt = seed_assets(&repo);
    repo.create_project("P").expect("create");

    let env = envelope(
        "op_fab",
        0,
        false,
        vec![
            add_part_op("part_a", "R1", &pt),
            set_fab_part_op("part_a", Some("C9"), false, 0),
        ],
    );
    repo.commit("proj_000000", &env).expect("commit");

    // Same op_id replay must not double-apply.
    repo.commit("proj_000000", &env).expect("replay");
    let snap = repo.get_project("proj_000000").expect("get").expect("some");
    assert_eq!(snap.revision, 1);
    assert_eq!(snap.fab.parts.len(), 1);
}
