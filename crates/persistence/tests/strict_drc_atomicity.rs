//! Strict-DRC admission behavior (at the persistence layer).

use std::sync::Arc;

use okpcb_contracts::asset_digest::compute_asset_digest;
use okpcb_contracts::wire::{Operation, OperationEnvelope};
use okpcb_persistence::{CommitOutcome, PersistenceError, Repository};
use serde_json::{Value, json};

fn validators() -> Arc<okpcb_contracts::validators::Validators> {
    let catalog = okpcb_contracts::catalog::Catalog::load().expect("catalog");
    Arc::new(okpcb_contracts::validators::Validators::load(&catalog).expect("validators"))
}

fn rules() -> okpcb_contracts::wire::RuleSet {
    okpcb_contracts::wire::RuleSet {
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
    }
}

fn outline() -> okpcb_contracts::wire::BoardOutline {
    okpcb_contracts::wire::BoardOutline {
        contours: vec![okpcb_contracts::wire::OutlineContour {
            id: "outline".to_string(),
            kind: "outer".to_string(),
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
    }
}

fn stackup() -> okpcb_contracts::wire::Stackup {
    okpcb_contracts::wire::Stackup {
        board_thickness_um: 1600,
        layers: ["F.Cu", "B.Cu"]
            .iter()
            .map(|n| okpcb_contracts::wire::StackupLayer {
                name: n.to_string(),
                kind: "copper".to_string(),
                thickness_um: 35,
            })
            .collect(),
    }
}

fn footprint() -> Value {
    let fp = json!({
        "id": "fp_one", "version": 1, "name": "fp_one", "origin": {"x_um":0,"y_um":0},
        "pads": [{"number":"1","kind":"smd","at":{"x_um":0,"y_um":0},"rotation_mdeg":0,
            "shape":{"kind":"circle","diameter_um":600},"copper":{"mode":"surface","layer":"*.Cu"},
            "mask_layers":["*.Mask"],"paste_layers":[],"mask_expansion_um":0,"paste_expansion_um":0,
            "layer_shape_overrides":[],"drill":null,"zone_connect":"solid","thermal":null}],
        "graphics":[], "courtyard": null
    });
    let mut fp = fp;
    let d = compute_asset_digest(&fp).unwrap();
    fp.as_object_mut()
        .unwrap()
        .insert("digest".into(), json!(d));
    fp
}

fn part_type(fp_digest: &str) -> Value {
    let mut pt = json!({
        "id": "pt_one", "version": 1, "name": "pt_one", "manufacturer": null,
        "pins": [{"number":"1","name":"1","type":"passive"}],
        "symbol_units": [{"id":"u","name":null,"pin_numbers":["1"]}],
        "package_variants": [{"id":"pkg","name":null,
            "footprint": {"id":"fp_one","version":1,"digest":fp_digest},
            "pin_pad_map": [{"pin_number":"1","pad_numbers":["1"]}]}]
    });
    let d = compute_asset_digest(&pt).unwrap();
    pt.as_object_mut()
        .unwrap()
        .insert("digest".into(), json!(d));
    pt
}

fn setup(repo: &Repository) -> String {
    let fp = footprint();
    let fp_digest = fp["digest"].as_str().unwrap().to_string();
    let pt = part_type(&fp_digest);
    let pt_digest = pt["digest"].as_str().unwrap().to_string();
    repo.put_asset("footprint", "fp_one", 1, &fp).expect("fp");
    repo.put_asset("part_type", "pt_one", 1, &pt).expect("pt");

    let snap = repo.create_project("P").expect("create");
    let ops = vec![
        Operation::SetOutline { outline: outline() },
        Operation::SetStackup { stackup: stackup() },
        Operation::SetRules { rules: rules() },
        Operation::AddNetClass {
            net_class: okpcb_contracts::wire::NetClass {
                id: "nc".to_string(),
                track_width_um: 200,
                clearance_um: 200,
                via_diameter_um: 600,
                via_drill_um: 300,
                layer_preference: vec!["F.Cu".to_string(), "B.Cu".to_string()],
            },
        },
        Operation::AddPart {
            part: okpcb_contracts::wire::CircuitPart {
                id: "part_a".to_string(),
                reference: "R1".to_string(),
                value: "v".to_string(),
                part_type: okpcb_contracts::wire::AssetRef {
                    id: "pt_one".to_string(),
                    version: 1,
                    digest: pt_digest,
                },
                package_variant_id: "pkg".to_string(),
            },
        },
        Operation::AddNet {
            net: okpcb_contracts::wire::Net {
                id: "net_1".to_string(),
                name: "N".to_string(),
                net_class_id: "nc".to_string(),
                pins: vec![okpcb_contracts::wire::PinRef {
                    part_id: "part_a".to_string(),
                    pin_number: "1".to_string(),
                }],
            },
        },
    ];
    let env = OperationEnvelope {
        op_id: "op_setup".to_string(),
        author: "a".to_string(),
        expected_revision: snap.revision,
        strict_drc: false,
        operations: ops,
    };
    repo.commit(&snap.id, &env).expect("setup");
    snap.id
}

fn thin_trace() -> okpcb_contracts::wire::Trace {
    okpcb_contracts::wire::Trace {
        id: "t1".to_string(),
        net_id: "net_1".to_string(),
        layer: "F.Cu".to_string(),
        width_um: 100,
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
    }
}

#[test]
fn strict_drc_rejects_new_violation() {
    let repo = Repository::open_in_memory(validators()).expect("repo");
    let pid = setup(&repo);

    let env = OperationEnvelope {
        op_id: "op_strict".to_string(),
        author: "a".to_string(),
        expected_revision: 1,
        strict_drc: true,
        operations: vec![Operation::AddTrace {
            trace: thin_trace(),
        }],
    };
    let result = repo.commit(&pid, &env);
    assert!(
        matches!(result, Err(PersistenceError::StrictDrcRejected { .. })),
        "{result:?}"
    );
    assert_eq!(repo.head_revision(&pid).expect("head"), Some(1));
}

#[test]
fn nonstrict_commits_violation() {
    let repo = Repository::open_in_memory(validators()).expect("repo");
    let pid = setup(&repo);

    let env = OperationEnvelope {
        op_id: "op_nonstrict".to_string(),
        author: "a".to_string(),
        expected_revision: 1,
        strict_drc: false,
        operations: vec![Operation::AddTrace {
            trace: thin_trace(),
        }],
    };
    let result = repo.commit(&pid, &env);
    assert!(
        matches!(result, Ok(CommitOutcome::Committed(_))),
        "{result:?}"
    );
    assert_eq!(repo.head_revision(&pid).expect("head"), Some(2));
}
