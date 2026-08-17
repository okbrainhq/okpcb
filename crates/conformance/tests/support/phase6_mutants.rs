//! Phase 6 mutation-sentinel support: a canonical demo board plus mutation
//! helpers that prove the independent checker catches each defect.

#![allow(dead_code)]

use okpcb_contracts::asset_digest::verify_asset_digest;
use okpcb_contracts::wire::{Footprint, PartType, ProjectSnapshot};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_fab::build_export_input;
use okpcb_fab::emit_all;
use okpcb_fab_check::check_fab_set;
use okpcb_fab_check::report::FabSemanticReportV1;
use serde_json::{Value, json};

const FP_DIGEST: &str = "sha256:03830be6fbada8d58ab0b585cb255c6558a7fd0edc1fde58d17145b5e503df3b";
const PT_DIGEST: &str = "sha256:4bbd2ef455e5ca9b9812dfc7b13fd56659aef290dce3ef4a07fc7f386804ab34";

pub fn footprint_value() -> Value {
    json!({
        "id":"fp_asm_demo","version":1,"digest":FP_DIGEST,"name":"AsmDemo-4Pad",
        "origin":{"x_um":0,"y_um":0},
        "pads":[
          {"number":"1","kind":"smd","at":{"x_um":0,"y_um":0},"rotation_mdeg":0,
           "shape":{"kind":"roundrect","size":{"w_um":1200,"h_um":600},"radius_um":150},
           "copper":{"mode":"surface","layer":"*.Cu"},"mask_layers":["*.Mask"],"paste_layers":["*.Paste"],
           "mask_expansion_um":0,"paste_expansion_um":0,"layer_shape_overrides":[],"drill":null,
           "zone_connect":"inherit","thermal":null},
          {"number":"2","kind":"pth","at":{"x_um":3000,"y_um":0},"rotation_mdeg":0,
           "shape":{"kind":"circle","diameter_um":600},
           "copper":{"mode":"span","from_layer":"F.Cu","to_layer":"B.Cu"},
           "mask_layers":["F.Mask","B.Mask"],"paste_layers":[],
           "mask_expansion_um":0,"paste_expansion_um":0,"layer_shape_overrides":[],
           "drill":{"kind":"round","diameter_um":300,"offset":{"x_um":0,"y_um":0}},
           "zone_connect":"solid","thermal":null},
          {"number":"3","kind":"npth","at":{"x_um":6000,"y_um":0},"rotation_mdeg":0,
           "shape":{"kind":"circle","diameter_um":800},"copper":null,
           "mask_layers":[],"paste_layers":[],"mask_expansion_um":0,"paste_expansion_um":0,
           "layer_shape_overrides":[],
           "drill":{"kind":"round","diameter_um":400,"offset":{"x_um":0,"y_um":0}},
           "zone_connect":"inherit","thermal":null},
          {"number":"4","kind":"pth","at":{"x_um":9000,"y_um":0},"rotation_mdeg":0,
           "shape":{"kind":"oval","size":{"w_um":2000,"h_um":800}},
           "copper":{"mode":"span","from_layer":"F.Cu","to_layer":"B.Cu"},
           "mask_layers":["F.Mask","B.Mask"],"paste_layers":[],
           "mask_expansion_um":0,"paste_expansion_um":0,"layer_shape_overrides":[],
           "drill":{"kind":"slot","length_um":1500,"width_um":500,"rotation_mdeg":0,"offset":{"x_um":0,"y_um":0}},
           "zone_connect":"solid","thermal":null}
        ],"graphics":[],"courtyard":null
    })
}

pub fn part_type_value() -> Value {
    json!({
        "id":"pt_asm_demo","version":1,"digest":PT_DIGEST,"name":"AsmDemo","manufacturer":null,
        "pins":[{"number":"1","name":"A","type":"passive"},{"number":"2","name":"B","type":"passive"}],
        "symbol_units":[{"id":"A","name":null,"pin_numbers":["1","2"]}],
        "package_variants":[{"id":"pkg","name":"Demo",
            "footprint":{"id":"fp_asm_demo","version":1,"digest":FP_DIGEST},
            "pin_pad_map":[{"pin_number":"1","pad_numbers":["1"]},{"pin_number":"2","pad_numbers":["2"]}]}]
    })
}

fn rules() -> Value {
    json!({
        "copper":{"min_track_width_um":200,"min_clearance_um":200,"min_edge_clearance_um":200,"min_region_width_um":200},
        "vias":{"min_diameter_um":600,"min_drill_um":300,"min_annular_ring_um":150},
        "drills":{"min_pth_drill_um":300,"min_npth_drill_um":300,"min_slot_width_um":500,"min_hole_to_hole_um":500,"min_copper_to_hole_um":200,"min_hole_to_edge_um":300},
        "mask":{"min_sliver_um":100,"min_expansion_um":0},
        "silk":{"min_width_um":100,"min_clearance_to_mask_um":100},
        "placement":{"courtyard_clearance_um":0,"component_to_edge_um":0}
    })
}

pub fn snapshot() -> ProjectSnapshot {
    let mut p = okpcb_core::empty_project::new("proj_p6", "P6");
    p.revision = 1;
    p.board.outline = okpcb_contracts::wire::BoardOutline {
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
                        y_um: 80000,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: okpcb_contracts::wire::PointUm {
                        x_um: 0,
                        y_um: 80000,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: okpcb_contracts::wire::PointUm { x_um: 0, y_um: 0 },
                },
            ],
        }],
    };
    p.board.stackup = okpcb_contracts::wire::Stackup {
        board_thickness_um: 1600,
        layers: ["F.Cu", "B.Cu"]
            .iter()
            .map(|n| okpcb_contracts::wire::StackupLayer {
                name: n.to_string(),
                kind: "copper".into(),
                thickness_um: 35,
            })
            .collect(),
    };
    p.board.rules = Some(serde_json::from_value(rules()).unwrap());
    let pt_ref = okpcb_contracts::wire::AssetRef {
        id: "pt_asm_demo".into(),
        version: 1,
        digest: PT_DIGEST.into(),
    };
    let part = |id: &str, r: &str, v: &str| okpcb_contracts::wire::CircuitPart {
        id: id.to_string(),
        reference: r.to_string(),
        value: v.to_string(),
        part_type: pt_ref.clone(),
        package_variant_id: "pkg".into(),
    };
    p.circuit.parts.push(part("a", "R1", "10k"));
    p.circuit.parts.push(part("b", "R2", "10k"));
    p.circuit.parts.push(part("c", "R3", "1k"));
    p.circuit.net_classes.push(okpcb_contracts::wire::NetClass {
        id: "nc".into(),
        track_width_um: 200,
        clearance_um: 200,
        via_diameter_um: 600,
        via_drill_um: 300,
        layer_preference: vec!["F.Cu".into(), "B.Cu".into()],
    });
    p.circuit.nets.push(okpcb_contracts::wire::Net {
        id: "net_1".into(),
        name: "NET_1".into(),
        net_class_id: "nc".into(),
        pins: vec![
            okpcb_contracts::wire::PinRef {
                part_id: "a".into(),
                pin_number: "2".into(),
            },
            okpcb_contracts::wire::PinRef {
                part_id: "b".into(),
                pin_number: "2".into(),
            },
        ],
    });
    p.board.placements.push(okpcb_contracts::wire::Placement {
        part_id: "a".into(),
        position: okpcb_contracts::wire::PointUm {
            x_um: 20000,
            y_um: 40000,
        },
        rotation_mdeg: 0,
        side: "F".into(),
    });
    p.board.placements.push(okpcb_contracts::wire::Placement {
        part_id: "b".into(),
        position: okpcb_contracts::wire::PointUm {
            x_um: 60000,
            y_um: 40000,
        },
        rotation_mdeg: 0,
        side: "B".into(),
    });
    p.board.placements.push(okpcb_contracts::wire::Placement {
        part_id: "c".into(),
        position: okpcb_contracts::wire::PointUm {
            x_um: 40000,
            y_um: 20000,
        },
        rotation_mdeg: 0,
        side: "F".into(),
    });
    p.board.copper.traces.push(okpcb_contracts::wire::Trace {
        id: "t1".into(),
        net_id: "net_1".into(),
        layer: "F.Cu".into(),
        width_um: 200,
        start: okpcb_contracts::wire::PointUm {
            x_um: 23000,
            y_um: 40000,
        },
        path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
            to: okpcb_contracts::wire::PointUm {
                x_um: 57000,
                y_um: 40000,
            },
        }],
    });
    p.fab.parts.push(okpcb_contracts::wire::FabPart {
        part_id: "a".into(),
        lcsc_part: Some("C11111".into()),
        dnp: false,
        rotation_offset_mdeg: 0,
    });
    p.fab.parts.push(okpcb_contracts::wire::FabPart {
        part_id: "b".into(),
        lcsc_part: Some("C11111".into()),
        dnp: false,
        rotation_offset_mdeg: 0,
    });
    p.fab.parts.push(okpcb_contracts::wire::FabPart {
        part_id: "c".into(),
        lcsc_part: Some("C22222".into()),
        dnp: true,
        rotation_offset_mdeg: 0,
    });
    p
}

pub fn catalog() -> AssetCatalog {
    let mut c = AssetCatalog::new();
    for v in [footprint_value(), part_type_value()] {
        verify_asset_digest(&v).expect("digest");
        if v["id"] == "fp_asm_demo" {
            let fp: Footprint = serde_json::from_value(v.clone()).unwrap();
            c.insert(AssetKind::Footprint, &fp.id, fp.version, v);
        } else {
            let pt: PartType = serde_json::from_value(v.clone()).unwrap();
            c.insert(AssetKind::PartType, &pt.id, pt.version, v);
        }
    }
    c
}

/// Emit the full set and return `(bom, cpl, gerber_zip)`.
pub fn emit() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let input = build_export_input(&snapshot(), &catalog()).expect("input");
    let b = emit_all(&input).expect("emit");
    (b.bom, b.cpl, b.gerber_zip)
}

pub fn raw_assets() -> Vec<Value> {
    vec![footprint_value(), part_type_value()]
}

/// Run the checker over (possibly mutated) artifacts.
pub fn check(bom: &[u8], cpl: &[u8], zip: &[u8]) -> FabSemanticReportV1 {
    check_fab_set(&snapshot(), &raw_assets(), zip, bom, cpl).expect("check")
}
