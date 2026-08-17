//! Copper wire type round-trip tests.

use okpcb_contracts::wire::{
    ConductiveRegion, LineOrArcSegment, PointUm, Trace, Via, ZoneIntent, ZoneThermal,
};

#[test]
fn trace_round_trips() {
    let trace = Trace {
        id: "t1".into(),
        net_id: "n1".into(),
        layer: "F.Cu".into(),
        width_um: 200,
        start: PointUm { x_um: 0, y_um: 0 },
        path: vec![
            LineOrArcSegment::Line {
                to: PointUm {
                    x_um: 1000,
                    y_um: 0,
                },
            },
            LineOrArcSegment::Arc {
                to: PointUm {
                    x_um: 2000,
                    y_um: 1000,
                },
                center: PointUm {
                    x_um: 1000,
                    y_um: 1000,
                },
                direction: okpcb_contracts::wire::ArcDirection::Ccw,
            },
        ],
    };
    let v = serde_json::to_value(&trace).unwrap();
    let back: Trace = serde_json::from_value(v).unwrap();
    assert_eq!(trace, back);
}

#[test]
fn via_zone_region_round_trip() {
    let via = Via {
        id: "v1".into(),
        net_id: "n1".into(),
        position: PointUm {
            x_um: 1000,
            y_um: 1000,
        },
        diameter_um: 600,
        drill_um: 300,
        span: vec!["F.Cu".into(), "B.Cu".into()],
    };
    let zone = ZoneIntent {
        id: "z1".into(),
        net_id: "n1".into(),
        layer: "In1.Cu".into(),
        boundary: okpcb_contracts::wire::PolygonUm {
            rings: vec![vec![
                PointUm { x_um: 0, y_um: 0 },
                PointUm {
                    x_um: 1000,
                    y_um: 0,
                },
                PointUm {
                    x_um: 1000,
                    y_um: 1000,
                },
            ]],
        },
        clearance_um: 200,
        priority: 0,
        thermal: ZoneThermal::Thermal {
            spoke_count: 4,
            spoke_width_um: 250,
            gap_um: 200,
            angle_offset_mdeg: 45000,
        },
    };
    let region = ConductiveRegion {
        id: "r1".into(),
        zone_intent_id: Some("z1".into()),
        net_id: "n1".into(),
        layer: "In1.Cu".into(),
        rings: vec![vec![
            PointUm { x_um: 0, y_um: 0 },
            PointUm {
                x_um: 1000,
                y_um: 0,
            },
            PointUm {
                x_um: 1000,
                y_um: 1000,
            },
        ]],
    };
    for v in [
        serde_json::to_value(&via).unwrap(),
        serde_json::to_value(&zone).unwrap(),
        serde_json::to_value(&region).unwrap(),
    ] {
        let _ = v;
    }
    let via_back: Via = serde_json::from_value(serde_json::to_value(&via).unwrap()).unwrap();
    let zone_back: ZoneIntent =
        serde_json::from_value(serde_json::to_value(&zone).unwrap()).unwrap();
    let region_back: ConductiveRegion =
        serde_json::from_value(serde_json::to_value(&region).unwrap()).unwrap();
    assert_eq!(via, via_back);
    assert_eq!(zone, zone_back);
    assert_eq!(region, region_back);
}
