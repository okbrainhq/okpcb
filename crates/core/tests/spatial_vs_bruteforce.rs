//! Spatial index vs brute-force equivalence.

use okpcb_contracts::wire::SpatialKind;
use okpcb_core::spatial::{SpatialEntry, SpatialIndex, bounds_intersect};
use okpcb_core::units::Bounds;

fn entry(i: usize) -> SpatialEntry {
    let x = ((i * 733) % 40) as i64 * 500 - 5000;
    let y = ((i * 919) % 40) as i64 * 500 - 5000;
    SpatialEntry {
        object_ref: format!("o{i}"),
        kind: SpatialKind::Trace,
        sub_index: 0,
        layer: "F.Cu".to_string(),
        bounds: Bounds::new(x, y, x + 300, y + 300),
        net_id: None,
    }
}

#[test]
fn grid_matches_bruteforce() {
    let mut idx = SpatialIndex::new();
    for i in 0..200 {
        idx.insert(entry(i));
    }

    let queries = [
        Bounds::new(-4000, -4000, 4000, 4000),
        Bounds::new(-100, -100, 100, 100),
        Bounds::new(5000, 5000, 20000, 20000),
    ];
    for q in queries {
        let got: Vec<String> = idx
            .query(&q, &["F.Cu".to_string()])
            .iter()
            .map(|e| e.object_ref.clone())
            .collect();
        let expected: Vec<String> = idx
            .all()
            .iter()
            .filter(|e| bounds_intersect(&e.bounds, &q))
            .map(|e| e.object_ref.clone())
            .collect();
        assert_eq!(got, expected, "query mismatch for {q:?}");
    }
}
