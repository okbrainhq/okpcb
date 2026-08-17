//! Routing query wire type round-trip tests.

use okpcb_contracts::wire::{BoundsUm, ClearanceProbe, PointUm, SpatialKind, SpatialQuery};

#[test]
fn spatial_query_round_trips() {
    let q = SpatialQuery {
        bbox: BoundsUm {
            min_x_um: 0,
            min_y_um: 0,
            max_x_um: 1000,
            max_y_um: 1000,
        },
        layers: vec!["F.Cu".into()],
        kinds: vec![SpatialKind::Trace, SpatialKind::Via],
        include_geometry: true,
    };
    let v = serde_json::to_value(&q).unwrap();
    let back: SpatialQuery = serde_json::from_value(v).unwrap();
    assert_eq!(q, back);
}

#[test]
fn clearance_probe_round_trips() {
    let point = ClearanceProbe::Point {
        at: PointUm { x_um: 1, y_um: 2 },
    };
    let path = ClearanceProbe::Path {
        points: vec![PointUm { x_um: 0, y_um: 0 }, PointUm { x_um: 100, y_um: 0 }],
        width_um: 200,
    };
    let p: ClearanceProbe = serde_json::from_value(serde_json::to_value(&point).unwrap()).unwrap();
    let q: ClearanceProbe = serde_json::from_value(serde_json::to_value(&path).unwrap()).unwrap();
    assert_eq!(point, p);
    assert_eq!(path, q);
}
