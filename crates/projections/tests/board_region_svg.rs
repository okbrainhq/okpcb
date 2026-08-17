//! Board region SVG rendering tests.

use okpcb_contracts::wire::{ConductiveRegion, PointUm};
use okpcb_core::empty_project;
use okpcb_projections::board::render_board_svg;
use serde_json::json;

fn snapshot_with_region() -> okpcb_contracts::wire::ProjectSnapshot {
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
    let region: ConductiveRegion = serde_json::from_value(json!({
        "id": "region_1", "zone_intent_id": null, "net_id": "net_1", "layer": "F.Cu",
        "rings": [
            [{"x_um": 1000,"y_um": 1000},{"x_um": 9000,"y_um": 1000},{"x_um": 9000,"y_um": 9000},{"x_um": 1000,"y_um": 9000}],
            [{"x_um": 4000,"y_um": 4000},{"x_um": 6000,"y_um": 4000},{"x_um": 6000,"y_um": 6000},{"x_um": 4000,"y_um": 6000}]
        ]
    })).unwrap();
    snap.board.copper.regions.push(region);
    snap
}

#[test]
fn board_svg_contains_region_with_holes() {
    let snap = snapshot_with_region();
    let bytes =
        render_board_svg(&snap, &okpcb_core::assets::catalog::AssetCatalog::new()).expect("svg");
    let text = String::from_utf8(bytes).expect("utf8");
    assert!(text.contains("region--"), "{text}");
    assert!(text.contains("fill-rule=\"evenodd\""), "{text}");
    assert!(text.contains("data-region-id=\"region_1\""), "{text}");
}
