//! Shared test support for the fab crate: a deterministic demo board.

#![allow(dead_code)]

use okpcb_contracts::asset_digest::compute_asset_digest;
use okpcb_contracts::wire::{
    AssetRef, CircuitPart, CopperRules, DrillRules, FabPart, Footprint, MaskRules, Net,
    PlacementRules, PointUm, RuleSet, SilkRules, Stackup, StackupLayer, Trace, Via, ViaRules,
};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_fab::FabExportInput;
use okpcb_fab::build_export_input;
use serde_json::{Value, json};

fn footprint_value() -> Value {
    json!({
        "id": "fp_demo",
        "version": 1,
        "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        "name": "Demo-4Pad",
        "origin": { "x_um": 0, "y_um": 0 },
        "pads": [
            {
                "number": "1", "kind": "smd",
                "at": { "x_um": 0, "y_um": 0 }, "rotation_mdeg": 0,
                "shape": { "kind": "roundrect", "size": { "w_um": 1200, "h_um": 600 }, "radius_um": 150 },
                "copper": { "mode": "surface", "layer": "*.Cu" },
                "mask_layers": ["*.Mask"], "paste_layers": ["*.Paste"],
                "mask_expansion_um": 0, "paste_expansion_um": 0,
                "layer_shape_overrides": [], "drill": null,
                "zone_connect": "inherit", "thermal": null
            },
            {
                "number": "2", "kind": "pth",
                "at": { "x_um": 3000, "y_um": 0 }, "rotation_mdeg": 0,
                "shape": { "kind": "circle", "diameter_um": 600 },
                "copper": { "mode": "span", "from_layer": "F.Cu", "to_layer": "B.Cu" },
                "mask_layers": ["F.Mask", "B.Mask"], "paste_layers": [],
                "mask_expansion_um": 0, "paste_expansion_um": 0,
                "layer_shape_overrides": [],
                "drill": { "kind": "round", "diameter_um": 300, "offset": { "x_um": 0, "y_um": 0 } },
                "zone_connect": "solid", "thermal": null
            },
            {
                "number": "3", "kind": "npth",
                "at": { "x_um": 6000, "y_um": 0 }, "rotation_mdeg": 0,
                "shape": { "kind": "circle", "diameter_um": 800 },
                "copper": null,
                "mask_layers": [], "paste_layers": [],
                "mask_expansion_um": 0, "paste_expansion_um": 0,
                "layer_shape_overrides": [],
                "drill": { "kind": "round", "diameter_um": 400, "offset": { "x_um": 0, "y_um": 0 } },
                "zone_connect": "inherit", "thermal": null
            },
            {
                "number": "4", "kind": "pth",
                "at": { "x_um": 9000, "y_um": 0 }, "rotation_mdeg": 0,
                "shape": { "kind": "oval", "size": { "w_um": 2000, "h_um": 800 } },
                "copper": { "mode": "span", "from_layer": "F.Cu", "to_layer": "B.Cu" },
                "mask_layers": ["F.Mask", "B.Mask"], "paste_layers": [],
                "mask_expansion_um": 0, "paste_expansion_um": 0,
                "layer_shape_overrides": [],
                "drill": { "kind": "slot", "length_um": 1500, "width_um": 500,
                           "rotation_mdeg": 0, "offset": { "x_um": 0, "y_um": 0 } },
                "zone_connect": "solid", "thermal": null
            }
        ],
        "graphics": [
            { "kind": "line", "id": "g1", "layer": "F.SilkS",
              "from": { "x_um": -2000, "y_um": 2000 }, "to": { "x_um": 2000, "y_um": 2000 },
              "width_um": 150 }
        ],
        "courtyard": null
    })
}

fn footprint() -> Footprint {
    let v = digestify(footprint_value());
    serde_json::from_value(v).unwrap()
}

fn part_type_value(fp_digest: &str) -> Value {
    json!({
        "id": "pt_demo",
        "version": 1,
        "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        "name": "Demo Passive",
        "manufacturer": null,
        "pins": [
            { "number": "1", "name": "A", "type": "passive" },
            { "number": "2", "name": "B", "type": "passive" }
        ],
        "symbol_units": [ { "id": "A", "name": null, "pin_numbers": ["1", "2"] } ],
        "package_variants": [
            {
                "id": "pkg", "name": "Demo",
                "footprint": { "id": "fp_demo", "version": 1, "digest": fp_digest },
                "pin_pad_map": [
                    { "pin_number": "1", "pad_numbers": ["1"] },
                    { "pin_number": "2", "pad_numbers": ["2"] }
                ]
            }
        ]
    })
}

fn digestify(mut v: Value) -> Value {
    let d = compute_asset_digest(&v).unwrap();
    v["digest"] = json!(d);
    v
}

/// The demo footprint and part type (both with real digests).
pub fn assets() -> (Footprint, okpcb_contracts::wire::PartType) {
    let fp = footprint();
    let fp_digest = fp.digest.clone();
    let pt_v = digestify(part_type_value(&fp_digest));
    let pt: okpcb_contracts::wire::PartType = serde_json::from_value(pt_v).unwrap();
    (fp, pt)
}

pub fn catalog() -> AssetCatalog {
    let (fp, pt) = assets();
    let mut cat = AssetCatalog::new();
    cat.insert(
        AssetKind::Footprint,
        &fp.id,
        fp.version,
        serde_json::to_value(&fp).unwrap(),
    );
    cat.insert(
        AssetKind::PartType,
        &pt.id,
        pt.version,
        serde_json::to_value(&pt).unwrap(),
    );
    cat
}

pub fn rules() -> RuleSet {
    RuleSet {
        copper: CopperRules {
            min_track_width_um: 200,
            min_clearance_um: 200,
            min_edge_clearance_um: 200,
            min_region_width_um: 200,
        },
        vias: ViaRules {
            min_diameter_um: 600,
            min_drill_um: 300,
            min_annular_ring_um: 150,
        },
        drills: DrillRules {
            min_pth_drill_um: 300,
            min_npth_drill_um: 300,
            min_slot_width_um: 500,
            min_hole_to_hole_um: 500,
            min_copper_to_hole_um: 200,
            min_hole_to_edge_um: 300,
        },
        mask: MaskRules {
            min_sliver_um: 100,
            min_expansion_um: 0,
        },
        silk: SilkRules {
            min_width_um: 100,
            min_clearance_to_mask_um: 100,
        },
        placement: PlacementRules {
            courtyard_clearance_um: 0,
            component_to_edge_um: 0,
        },
    }
}

fn part(id: &str, reference: &str, value: &str, pt_digest: &str) -> CircuitPart {
    CircuitPart {
        id: id.to_string(),
        reference: reference.to_string(),
        value: value.to_string(),
        part_type: AssetRef {
            id: "pt_demo".into(),
            version: 1,
            digest: pt_digest.to_string(),
        },
        package_variant_id: "pkg".into(),
    }
}

pub fn demo_snapshot() -> okpcb_contracts::wire::ProjectSnapshot {
    let (_, pt) = assets();
    let pt_digest = pt.digest.clone();
    let mut p = okpcb_core::empty_project::new("proj_demo", "Demo");
    p.revision = 1;
    p.board.outline = okpcb_contracts::wire::BoardOutline {
        contours: vec![okpcb_contracts::wire::OutlineContour {
            id: "outline".into(),
            kind: "outer".into(),
            start: PointUm { x_um: 0, y_um: 0 },
            segments: vec![
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm {
                        x_um: 100000,
                        y_um: 0,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm {
                        x_um: 100000,
                        y_um: 80000,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm {
                        x_um: 0,
                        y_um: 80000,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm { x_um: 0, y_um: 0 },
                },
            ],
        }],
    };
    p.board.stackup = Stackup {
        board_thickness_um: 1600,
        layers: ["F.Cu", "B.Cu"]
            .iter()
            .map(|n| StackupLayer {
                name: n.to_string(),
                kind: "copper".into(),
                thickness_um: 35,
            })
            .collect(),
    };
    p.board.rules = Some(rules());

    p.circuit.parts.push(part("a", "R1", "10k", &pt_digest));
    p.circuit.parts.push(part("b", "R2", "10k", &pt_digest));
    p.circuit.parts.push(part("c", "R3", "1k", &pt_digest));

    p.circuit.net_classes.push(okpcb_contracts::wire::NetClass {
        id: "nc".into(),
        track_width_um: 200,
        clearance_um: 200,
        via_diameter_um: 600,
        via_drill_um: 300,
        layer_preference: vec!["F.Cu".into(), "B.Cu".into()],
    });
    p.circuit.nets.push(Net {
        id: "net_1".into(),
        name: "NET_1".into(),
        net_class_id: "nc".into(),
        pins: vec![
            okpcb_contracts::wire::PinRef {
                part_id: "a".into(),
                pin_number: "1".into(),
            },
            okpcb_contracts::wire::PinRef {
                part_id: "b".into(),
                pin_number: "1".into(),
            },
        ],
    });

    p.board.placements.push(okpcb_contracts::wire::Placement {
        part_id: "a".into(),
        position: PointUm {
            x_um: 20000,
            y_um: 40000,
        },
        rotation_mdeg: 0,
        side: "F".into(),
    });
    p.board.placements.push(okpcb_contracts::wire::Placement {
        part_id: "b".into(),
        position: PointUm {
            x_um: 60000,
            y_um: 40000,
        },
        rotation_mdeg: 0,
        side: "B".into(),
    });
    p.board.placements.push(okpcb_contracts::wire::Placement {
        part_id: "c".into(),
        position: PointUm {
            x_um: 40000,
            y_um: 20000,
        },
        rotation_mdeg: 0,
        side: "F".into(),
    });

    p.board.copper.traces.push(Trace {
        id: "t1".into(),
        net_id: "net_1".into(),
        layer: "F.Cu".into(),
        width_um: 200,
        start: PointUm {
            x_um: 20000,
            y_um: 40000,
        },
        path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
            to: PointUm {
                x_um: 60000,
                y_um: 40000,
            },
        }],
    });
    p.board.copper.vias.push(Via {
        id: "v1".into(),
        net_id: "net_1".into(),
        position: PointUm {
            x_um: 40000,
            y_um: 30000,
        },
        diameter_um: 600,
        drill_um: 300,
        span: vec!["F.Cu".into(), "B.Cu".into()],
    });
    p.board
        .copper
        .regions
        .push(okpcb_contracts::wire::ConductiveRegion {
            id: "r1".into(),
            zone_intent_id: None,
            net_id: "net_1".into(),
            layer: "F.Cu".into(),
            rings: vec![
                vec![
                    PointUm {
                        x_um: 30000,
                        y_um: 10000,
                    },
                    PointUm {
                        x_um: 50000,
                        y_um: 10000,
                    },
                    PointUm {
                        x_um: 50000,
                        y_um: 30000,
                    },
                    PointUm {
                        x_um: 30000,
                        y_um: 30000,
                    },
                ],
                vec![
                    PointUm {
                        x_um: 38000,
                        y_um: 18000,
                    },
                    PointUm {
                        x_um: 42000,
                        y_um: 18000,
                    },
                    PointUm {
                        x_um: 42000,
                        y_um: 22000,
                    },
                    PointUm {
                        x_um: 38000,
                        y_um: 22000,
                    },
                ],
            ],
        });

    p.fab.parts.push(FabPart {
        part_id: "a".into(),
        lcsc_part: Some("C11111".into()),
        dnp: false,
        rotation_offset_mdeg: 0,
    });
    p.fab.parts.push(FabPart {
        part_id: "b".into(),
        lcsc_part: Some("C11111".into()),
        dnp: false,
        rotation_offset_mdeg: 0,
    });
    p.fab.parts.push(FabPart {
        part_id: "c".into(),
        lcsc_part: Some("C22222".into()),
        dnp: true,
        rotation_offset_mdeg: 0,
    });

    p
}

pub fn demo_input() -> FabExportInput {
    build_export_input(&demo_snapshot(), &catalog()).expect("build demo input")
}
