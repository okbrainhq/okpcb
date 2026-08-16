//! Phase 3 replay determinism (plan §10, §12).

mod common;

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::wire::ProjectSnapshot;
use okpcb_core::checks::compute_checks;
use okpcb_projections::wiring::render_wiring_svg;

use common::{add_net_class_op, add_net_op, add_part_op, envelope, repo, seed_assets};

fn canonical(snap: &ProjectSnapshot) -> String {
    canonicalize(&serde_json::to_value(snap).expect("serialize")).expect("canonicalize")
}

#[test]
fn replay_from_genesis_matches_checkpointed_restore() {
    let repo = repo();
    repo.create_project("P").expect("create");
    let pt = seed_assets(&repo);

    repo.commit(
        "proj_000000",
        &envelope(
            "op_1",
            0,
            false,
            vec![
                add_net_class_op("nc"),
                add_part_op("p1", "U1", &pt),
                add_part_op("p2", "U2", &pt),
                add_net_op("n1", "N1", vec![("p1", "1"), ("p2", "1")]),
            ],
        ),
    )
    .expect("commit");

    let (checkpoint, catalog) = repo
        .get_snapshot_and_catalog("proj_000000")
        .expect("snapshot")
        .expect("some");
    let checks_before = compute_checks(&checkpoint, &catalog);
    let svg_before = render_wiring_svg(&checkpoint, &catalog).expect("svg");

    // Force replay from genesis.
    repo.remove_non_genesis_snapshots("proj_000000")
        .expect("remove snapshots");

    let (replayed, catalog2) = repo
        .get_snapshot_and_catalog("proj_000000")
        .expect("snapshot")
        .expect("some");

    assert_eq!(canonical(&replayed), canonical(&checkpoint));

    let checks_after = compute_checks(&replayed, &catalog2);
    assert_eq!(
        serde_json::to_value(&checks_after).expect("serialize"),
        serde_json::to_value(&checks_before).expect("serialize")
    );

    let svg_after = render_wiring_svg(&replayed, &catalog2).expect("svg");
    assert_eq!(svg_after, svg_before);
}
