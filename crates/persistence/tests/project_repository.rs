//! Project repository tests (plan §7.2): create, read, and atomic genesis.

mod common;

use common::{envelope, rename, repo};

#[test]
fn create_project_writes_project_and_revision0_snapshot() {
    let repo = repo();
    let snap = repo.create_project("Hello").expect("create");

    assert_eq!(snap.id, "proj_000000");
    assert_eq!(snap.revision, 0);
    assert_eq!(snap.name, "Hello");
    assert_eq!(snap.schema_version, 2);

    // The project and its genesis snapshot are both readable.
    let loaded = repo.get_project("proj_000000").expect("get").expect("some");
    assert_eq!(loaded, snap);
    assert_eq!(repo.head_revision("proj_000000").expect("head"), Some(0));
}

#[test]
fn get_project_unknown_returns_none() {
    let repo = repo();
    assert!(repo.get_project("proj_missing").expect("get").is_none());
    assert!(repo.head_revision("proj_missing").expect("head").is_none());
}

#[test]
fn created_snapshot_is_exactly_the_frozen_empty_shape() {
    let repo = repo();
    let snap = repo.create_project("Phase 2 project").expect("create");

    let value = serde_json::to_value(&snap).expect("serialize");
    assert_eq!(value["id"], "proj_000000");
    assert_eq!(value["schema_version"], 2);
    assert_eq!(value["revision"], 0);
    assert_eq!(value["name"], "Phase 2 project");
    assert_eq!(
        value["circuit"],
        serde_json::json!({
            "parts": [], "nets": [], "no_connects": [], "net_classes": []
        })
    );
    assert_eq!(
        value["board"],
        serde_json::json!({
            "outline": { "contours": [] },
            "stackup": { "board_thickness_um": 1600, "layers": [] },
            "placements": [],
            "copper": { "traces": [], "vias": [], "zone_intents": [], "regions": [] },
            "rules": null
        })
    );
    assert_eq!(
        value["fab"],
        serde_json::json!({ "parts": [], "profile": "jlcpcb" })
    );
    assert_eq!(
        value["coordinate_system"],
        serde_json::json!({
            "linear_unit": "um",
            "angle_unit": "mdeg",
            "x_axis": "right",
            "y_axis": "up",
            "positive_rotation": "counter_clockwise_front_view",
            "bottom_transform": "mirror_local_x_then_rotate"
        })
    );
}

#[test]
fn commit_advances_head_and_materializes() {
    let repo = repo();
    repo.create_project("Start").expect("create");

    let outcome = repo
        .commit(
            "proj_000000",
            &envelope("op_1", 0, true, vec![rename("One")]),
        )
        .expect("commit");
    assert!(matches!(
        outcome,
        okpcb_persistence::CommitOutcome::Committed(_)
    ));

    assert_eq!(repo.head_revision("proj_000000").expect("head"), Some(1));
    let snap = repo.get_project("proj_000000").expect("get").expect("some");
    assert_eq!(snap.revision, 1);
    assert_eq!(snap.name, "One");
}
