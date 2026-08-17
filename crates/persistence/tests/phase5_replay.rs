//! Phase 5 replay: restart/genesis replay reproduces the snapshot with copper.

mod common;

use okpcb_contracts::wire::Operation;

use common::{add_net_class_op, add_net_op, add_part_op, envelope, repo, seed_assets};

fn trace_op(id: &str) -> Operation {
    Operation::AddTrace {
        trace: okpcb_contracts::wire::Trace {
            id: id.to_string(),
            net_id: "net_1".to_string(),
            layer: "F.Cu".to_string(),
            width_um: 200,
            start: okpcb_contracts::wire::PointUm {
                x_um: 10000,
                y_um: 50000,
            },
            path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
                to: okpcb_contracts::wire::PointUm {
                    x_um: 20000,
                    y_um: 50000,
                },
            }],
        },
    }
}

#[test]
fn replay_reproduces_copper_snapshot() {
    let repo = repo();
    let pt = seed_assets(&repo);
    repo.create_project("P").expect("create");

    let ops = vec![
        Operation::SetOutline {
            outline: okpcb_contracts::wire::BoardOutline {
                contours: vec![okpcb_contracts::wire::OutlineContour {
                    id: "outline".into(),
                    kind: "outer".into(),
                    start: okpcb_contracts::wire::PointUm { x_um: 0, y_um: 0 },
                    segments: vec![
                        okpcb_contracts::wire::LineOrArcSegment::Line {
                            to: okpcb_contracts::wire::PointUm {
                                x_um: 100000,
                                y_um: 0,
                            },
                        },
                        okpcb_contracts::wire::LineOrArcSegment::Line {
                            to: okpcb_contracts::wire::PointUm {
                                x_um: 100000,
                                y_um: 100000,
                            },
                        },
                        okpcb_contracts::wire::LineOrArcSegment::Line {
                            to: okpcb_contracts::wire::PointUm {
                                x_um: 0,
                                y_um: 100000,
                            },
                        },
                        okpcb_contracts::wire::LineOrArcSegment::Line {
                            to: okpcb_contracts::wire::PointUm { x_um: 0, y_um: 0 },
                        },
                    ],
                }],
            },
        },
        Operation::SetStackup {
            stackup: okpcb_contracts::wire::Stackup {
                board_thickness_um: 1600,
                layers: ["F.Cu", "B.Cu"]
                    .iter()
                    .map(|n| okpcb_contracts::wire::StackupLayer {
                        name: n.to_string(),
                        kind: "copper".into(),
                        thickness_um: 35,
                    })
                    .collect(),
            },
        },
        Operation::SetRules {
            rules: okpcb_contracts::wire::RuleSet {
                copper: okpcb_contracts::wire::CopperRules {
                    min_track_width_um: 200,
                    min_clearance_um: 200,
                    min_edge_clearance_um: 200,
                    min_region_width_um: 200,
                },
                vias: okpcb_contracts::wire::ViaRules {
                    min_diameter_um: 600,
                    min_drill_um: 300,
                    min_annular_ring_um: 150,
                },
                drills: okpcb_contracts::wire::DrillRules {
                    min_pth_drill_um: 300,
                    min_npth_drill_um: 300,
                    min_slot_width_um: 500,
                    min_hole_to_hole_um: 500,
                    min_copper_to_hole_um: 200,
                    min_hole_to_edge_um: 300,
                },
                mask: okpcb_contracts::wire::MaskRules {
                    min_sliver_um: 100,
                    min_expansion_um: 0,
                },
                silk: okpcb_contracts::wire::SilkRules {
                    min_width_um: 100,
                    min_clearance_to_mask_um: 100,
                },
                placement: okpcb_contracts::wire::PlacementRules {
                    courtyard_clearance_um: 0,
                    component_to_edge_um: 0,
                },
            },
        },
        add_net_class_op("nc"),
        add_part_op("part_a", "R1", &pt),
        add_net_op("net_1", "N", vec![("part_a", "1")]),
        trace_op("trace_1"),
    ];
    let env = envelope("op1", 0, false, ops);
    repo.commit("proj_000000", &env).expect("commit");

    let before = repo.get_project("proj_000000").expect("get").expect("some");

    // Force replay from genesis.
    repo.remove_non_genesis_snapshots("proj_000000")
        .expect("remove");
    let after = repo.get_project("proj_000000").expect("get").expect("some");

    assert_eq!(
        serde_json::to_value(&before).unwrap(),
        serde_json::to_value(&after).unwrap()
    );
    assert_eq!(after.board.copper.traces.len(), 1);
}
