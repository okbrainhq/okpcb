//! Board copper SVG rendering tests.

use okpcb_contracts::wire::{PointUm, Trace};
use okpcb_core::empty_project;
use okpcb_projections::board::render_board_svg;
use serde_json::json;

fn snapshot_with_trace() -> okpcb_contracts::wire::ProjectSnapshot {
    let mut snap = empty_project::new("proj_svg", "SVG");
    snap.board.outline = okpcb_contracts::wire::BoardOutline {
        contours: vec![okpcb_contracts::wire::OutlineContour {
            id: "outline".into(),
            kind: "outer".into(),
            start: PointUm { x_um: 0, y_um: 0 },
            segments: vec![
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm {
                        x_um: 40000,
                        y_um: 0,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm {
                        x_um: 40000,
                        y_um: 40000,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm {
                        x_um: 0,
                        y_um: 40000,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm { x_um: 0, y_um: 0 },
                },
            ],
        }],
    };
    snap.board.stackup = okpcb_contracts::wire::Stackup {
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
    snap.board.copper.traces.push(Trace {
        id: "trace_1".into(),
        net_id: "net_1".into(),
        layer: "F.Cu".into(),
        width_um: 200,
        start: PointUm {
            x_um: 1000,
            y_um: 1000,
        },
        path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
            to: PointUm {
                x_um: 5000,
                y_um: 1000,
            },
        }],
    });
    snap
}

#[test]
fn board_svg_contains_trace() {
    let snap = snapshot_with_trace();
    let bytes =
        render_board_svg(&snap, &okpcb_core::assets::catalog::AssetCatalog::new()).expect("svg");
    let text = String::from_utf8(bytes).expect("utf8");
    assert!(text.contains("trace--"), "{text}");
    assert!(text.contains("data-trace-id=\"trace_1\""), "{text}");
}

#[test]
fn board_svg_has_zone_intent_overlay() {
    let mut snap = snapshot_with_trace();
    let zone: okpcb_contracts::wire::ZoneIntent = serde_json::from_value(json!({
        "id": "zone_1", "net_id": "net_1", "layer": "F.Cu",
        "boundary": {"rings": [[{"x_um": 0,"y_um": 0},{"x_um": 10000,"y_um": 0},{"x_um": 10000,"y_um": 10000},{"x_um": 0,"y_um": 10000}]]},
        "clearance_um": 200, "priority": 0, "thermal": {"mode": "solid"}
    })).unwrap();
    snap.board.copper.zone_intents.push(zone);
    let bytes =
        render_board_svg(&snap, &okpcb_core::assets::catalog::AssetCatalog::new()).expect("svg");
    let text = String::from_utf8(bytes).expect("utf8");
    assert!(text.contains("zone--"), "{text}");
    assert!(text.contains("data-conductive=\"false\""), "{text}");
}
