//! Uniform-grid spatial index tests.

use okpcb_contracts::wire::SpatialKind;
use okpcb_core::spatial::{SpatialEntry, SpatialIndex};
use okpcb_core::units::Bounds;

#[test]
fn insert_and_query_by_bounds_and_layer() {
    let mut idx = SpatialIndex::new();
    idx.insert(SpatialEntry {
        object_ref: "t1".to_string(),
        kind: SpatialKind::Trace,
        sub_index: 0,
        layer: "F.Cu".to_string(),
        bounds: Bounds::new(0, 0, 1000, 1000),
        net_id: None,
    });
    idx.insert(SpatialEntry {
        object_ref: "t2".to_string(),
        kind: SpatialKind::Trace,
        sub_index: 0,
        layer: "B.Cu".to_string(),
        bounds: Bounds::new(500, 500, 1500, 1500),
        net_id: None,
    });

    let hits = idx.query(&Bounds::new(0, 0, 1200, 1200), &["F.Cu".to_string()]);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].object_ref, "t1");

    let hits = idx.query(&Bounds::new(0, 0, 1200, 1200), &["B.Cu".to_string()]);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].object_ref, "t2");
}

#[test]
fn negative_coordinates_use_floor_division() {
    let mut idx = SpatialIndex::new();
    idx.insert(SpatialEntry {
        object_ref: "t1".to_string(),
        kind: SpatialKind::Trace,
        sub_index: 0,
        layer: "F.Cu".to_string(),
        bounds: Bounds::new(-3000, -3000, -1000, -1000),
        net_id: None,
    });
    let hits = idx.query(
        &Bounds::new(-3500, -3500, -2000, -2000),
        &["F.Cu".to_string()],
    );
    assert_eq!(hits.len(), 1);
}
