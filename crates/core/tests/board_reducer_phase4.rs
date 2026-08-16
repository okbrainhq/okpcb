//! Board-domain reducer tests (plan §7).

mod common;

use okpcb_contracts::wire::{
    BoardOutline, Operation, OperationEnvelope, PointUm, RuleSet, Stackup, StackupLayer,
};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::empty_project;
use okpcb_core::reducer::reduce_batch;

fn envelope(rev: u64, ops: Vec<Operation>) -> OperationEnvelope {
    OperationEnvelope {
        op_id: "op_board".to_string(),
        author: "agent:test".to_string(),
        expected_revision: rev,
        strict_drc: false,
        operations: ops,
    }
}

fn outline() -> BoardOutline {
    serde_json::from_value(serde_json::json!({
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
    .expect("outline")
}

fn stackup4() -> Stackup {
    Stackup {
        board_thickness_um: 1600,
        layers: ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
            .iter()
            .map(|n| StackupLayer {
                name: n.to_string(),
                kind: "copper".to_string(),
                thickness_um: 35,
            })
            .collect(),
    }
}

fn rules() -> RuleSet {
    serde_json::from_value(serde_json::json!({
        "copper": {"min_track_width_um":200,"min_clearance_um":200,"min_edge_clearance_um":250,"min_region_width_um":200},
        "vias": {"min_diameter_um":600,"min_drill_um":300,"min_annular_ring_um":150},
        "drills": {"min_pth_drill_um":300,"min_npth_drill_um":500,"min_slot_width_um":500,"min_hole_to_hole_um":250,"min_copper_to_hole_um":200,"min_hole_to_edge_um":300},
        "mask": {"min_sliver_um":100,"min_expansion_um":0},
        "silk": {"min_width_um":100,"min_clearance_to_mask_um":100},
        "placement": {"courtyard_clearance_um":200,"component_to_edge_um":250}
    }))
    .expect("rules")
}

fn configured_base() -> (okpcb_contracts::wire::ProjectSnapshot, AssetCatalog) {
    let mut snapshot = empty_project::new("proj_test", "Test");
    let pt = common::part_type_passive();
    let catalog = common::catalog_of(std::slice::from_ref(&pt));

    let part = common::part("part_u1", "U1", &pt);
    let base = reduce_batch(
        &snapshot,
        &envelope(0, vec![Operation::AddPart { part }]),
        &catalog,
    )
    .expect("add part")
    .snapshot;

    let base = reduce_batch(
        &base,
        &envelope(
            1,
            vec![
                Operation::SetOutline { outline: outline() },
                Operation::SetStackup {
                    stackup: stackup4(),
                },
                Operation::SetRules { rules: rules() },
            ],
        ),
        &catalog,
    )
    .expect("configure board")
    .snapshot;

    snapshot = base;
    (snapshot, catalog)
}

#[test]
fn place_move_rotate_flip_unplace() {
    let (base, catalog) = configured_base();

    // place_part normalizes -90000 -> 270000.
    let placed = reduce_batch(
        &base,
        &envelope(
            2,
            vec![Operation::PlacePart {
                part_id: "part_u1".to_string(),
                position: PointUm {
                    x_um: 20000,
                    y_um: 15000,
                },
                rotation_mdeg: -90000,
                side: "F".to_string(),
            }],
        ),
        &catalog,
    )
    .expect("place")
    .snapshot;

    assert_eq!(placed.board.placements.len(), 1);
    assert_eq!(placed.board.placements[0].rotation_mdeg, 270000);

    // rotate_part absolute replacement, normalize 450000 -> 90000.
    let rotated = reduce_batch(
        &placed,
        &envelope(
            3,
            vec![Operation::RotatePart {
                part_id: "part_u1".to_string(),
                rotation_mdeg: 450000,
            }],
        ),
        &catalog,
    )
    .expect("rotate")
    .snapshot;
    assert_eq!(rotated.board.placements[0].rotation_mdeg, 90000);

    // move_part replaces only position.
    let moved = reduce_batch(
        &rotated,
        &envelope(
            4,
            vec![Operation::MovePart {
                part_id: "part_u1".to_string(),
                position: PointUm {
                    x_um: 18000,
                    y_um: 14000,
                },
            }],
        ),
        &catalog,
    )
    .expect("move")
    .snapshot;
    assert_eq!(
        moved.board.placements[0].position,
        PointUm {
            x_um: 18000,
            y_um: 14000
        }
    );
    assert_eq!(moved.board.placements[0].rotation_mdeg, 90000);

    // flip_part sets explicit side, preserves rotation.
    let flipped = reduce_batch(
        &moved,
        &envelope(
            5,
            vec![Operation::FlipPart {
                part_id: "part_u1".to_string(),
                side: "B".to_string(),
            }],
        ),
        &catalog,
    )
    .expect("flip")
    .snapshot;
    assert_eq!(flipped.board.placements[0].side, "B");
    assert_eq!(flipped.board.placements[0].rotation_mdeg, 90000);
    assert_eq!(
        flipped.board.placements[0].position,
        PointUm {
            x_um: 18000,
            y_um: 14000
        }
    );

    // unplace_part removes the placement.
    let unplaced = reduce_batch(
        &flipped,
        &envelope(
            6,
            vec![Operation::UnplacePart {
                part_id: "part_u1".to_string(),
            }],
        ),
        &catalog,
    )
    .expect("unplace")
    .snapshot;
    assert!(unplaced.board.placements.is_empty());
}

#[test]
fn place_part_requires_board_configured() {
    let mut snapshot = empty_project::new("proj_test", "Test");
    let pt = common::part_type_passive();
    let catalog = common::catalog_of(std::slice::from_ref(&pt));
    let part = common::part("part_u1", "U1", &pt);
    snapshot = reduce_batch(
        &snapshot,
        &envelope(0, vec![Operation::AddPart { part }]),
        &catalog,
    )
    .expect("add")
    .snapshot;

    let err = reduce_batch(
        &snapshot,
        &envelope(
            1,
            vec![Operation::PlacePart {
                part_id: "part_u1".to_string(),
                position: PointUm { x_um: 0, y_um: 0 },
                rotation_mdeg: 0,
                side: "F".to_string(),
            }],
        ),
        &catalog,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        okpcb_core::reduce_error::ReduceError::Semantic { .. }
    ));
}

#[test]
fn open_outline_is_rejected() {
    let base = empty_project::new("proj_test", "Test");
    let bad: BoardOutline = serde_json::from_value(serde_json::json!({
        "contours": [{
            "id": "outer", "kind": "outer",
            "start": {"x_um": 0, "y_um": 0},
            "segments": [
                {"kind": "line", "to": {"x_um": 10000, "y_um": 0}},
                {"kind": "line", "to": {"x_um": 10000, "y_um": 10000}},
                {"kind": "line", "to": {"x_um": 0, "y_um": 10000}},
                {"kind": "line", "to": {"x_um": 0, "y_um": 1}}
            ]
        }]
    }))
    .expect("outline");

    let err = reduce_batch(
        &base,
        &envelope(0, vec![Operation::SetOutline { outline: bad }]),
        &AssetCatalog::new(),
    )
    .unwrap_err();
    match err {
        okpcb_core::reduce_error::ReduceError::Semantic { path, .. } => {
            assert_eq!(path, "/outline/contours/0");
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn placements_are_sorted_by_part_id() {
    let (mut base, catalog) = configured_base();
    let pt = common::part_type_passive();
    let p2 = common::part("part_a2", "U2", &pt);
    base = reduce_batch(
        &base,
        &envelope(2, vec![Operation::AddPart { part: p2 }]),
        &catalog,
    )
    .expect("add2")
    .snapshot;

    let placed = reduce_batch(
        &base,
        &envelope(
            3,
            vec![
                Operation::PlacePart {
                    part_id: "part_a2".to_string(),
                    position: PointUm {
                        x_um: 1000,
                        y_um: 1000,
                    },
                    rotation_mdeg: 0,
                    side: "F".to_string(),
                },
                Operation::PlacePart {
                    part_id: "part_u1".to_string(),
                    position: PointUm {
                        x_um: 2000,
                        y_um: 2000,
                    },
                    rotation_mdeg: 0,
                    side: "F".to_string(),
                },
            ],
        ),
        &catalog,
    )
    .expect("place both")
    .snapshot;

    let ids: Vec<String> = placed
        .board
        .placements
        .iter()
        .map(|p| p.part_id.clone())
        .collect();
    assert_eq!(ids, vec!["part_a2".to_string(), "part_u1".to_string()]);
}
