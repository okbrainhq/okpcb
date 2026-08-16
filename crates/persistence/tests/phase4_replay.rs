//! Phase 4 board replay determinism (plan §10.2).

mod common;

use okpcb_contracts::canonical_json::canonicalize;
use okpcb_contracts::wire::{Operation, PointUm, ProjectSnapshot};
use okpcb_projections::board::render_board_svg;

use common::{add_part_op, envelope, repo, seed_assets};

fn canonical(snap: &ProjectSnapshot) -> String {
    canonicalize(&serde_json::to_value(snap).expect("serialize")).expect("canonicalize")
}

fn outline_op() -> Operation {
    Operation::SetOutline {
        outline: serde_json::from_value(serde_json::json!({
            "contours": [{
                "id": "outer", "kind": "outer",
                "start": {"x_um": 0, "y_um": 0},
                "segments": [
                    {"kind": "line", "to": {"x_um": 40000, "y_um": 0}},
                    {"kind": "line", "to": {"x_um": 40000, "y_um": 30000}},
                    {"kind": "line", "to": {"x_um": 0, "y_um": 30000}},
                    {"kind": "line", "to": {"x_um": 0, "y_um": 0}}
                ]
            }]
        }))
        .unwrap(),
    }
}

fn stackup_op() -> Operation {
    Operation::SetStackup {
        stackup: serde_json::from_value(serde_json::json!({
            "board_thickness_um": 1600,
            "layers": [
                {"name": "F.Cu", "kind": "copper", "thickness_um": 35},
                {"name": "B.Cu", "kind": "copper", "thickness_um": 35}
            ]
        }))
        .unwrap(),
    }
}

fn rules_op() -> Operation {
    Operation::SetRules {
        rules: serde_json::from_value(serde_json::json!({
            "copper": {"min_track_width_um":200,"min_clearance_um":200,"min_edge_clearance_um":250,"min_region_width_um":200},
            "vias": {"min_diameter_um":600,"min_drill_um":300,"min_annular_ring_um":150},
            "drills": {"min_pth_drill_um":300,"min_npth_drill_um":500,"min_slot_width_um":500,"min_hole_to_hole_um":250,"min_copper_to_hole_um":200,"min_hole_to_edge_um":300},
            "mask": {"min_sliver_um":100,"min_expansion_um":0},
            "silk": {"min_width_um":100,"min_clearance_to_mask_um":100},
            "placement": {"courtyard_clearance_um":200,"component_to_edge_um":250}
        }))
        .unwrap(),
    }
}

#[test]
fn board_replay_from_genesis_matches_checkpointed_restore() {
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
                add_part_op("p1", "U1", &pt),
                outline_op(),
                stackup_op(),
                rules_op(),
                Operation::PlacePart {
                    part_id: "p1".to_string(),
                    position: PointUm {
                        x_um: 20000,
                        y_um: 15000,
                    },
                    rotation_mdeg: 0,
                    side: "F".to_string(),
                },
            ],
        ),
    )
    .expect("commit 1");

    repo.commit(
        "proj_000000",
        &envelope(
            "op_2",
            1,
            false,
            vec![
                Operation::MovePart {
                    part_id: "p1".to_string(),
                    position: PointUm {
                        x_um: 18000,
                        y_um: 14000,
                    },
                },
                Operation::RotatePart {
                    part_id: "p1".to_string(),
                    rotation_mdeg: -90000,
                },
                Operation::FlipPart {
                    part_id: "p1".to_string(),
                    side: "B".to_string(),
                },
            ],
        ),
    )
    .expect("commit 2");

    let (checkpoint, catalog) = repo
        .get_snapshot_and_catalog("proj_000000")
        .expect("snapshot")
        .expect("some");
    let svg_before = render_board_svg(&checkpoint, &catalog).expect("svg");

    repo.remove_non_genesis_snapshots("proj_000000")
        .expect("remove snapshots");

    let (replayed, catalog2) = repo
        .get_snapshot_and_catalog("proj_000000")
        .expect("snapshot")
        .expect("some");

    assert_eq!(canonical(&replayed), canonical(&checkpoint));
    let svg_after = render_board_svg(&replayed, &catalog2).expect("svg");
    assert_eq!(svg_after, svg_before);
}
