//! Inner-plane closure from the FINAL (post-routing) copper.
//!
//! These operations are applied only after a human has routed the board: the
//! `In1.Cu` GND and `In2.Cu` V_SUPPLY planes must be built from the final
//! copper so every foreign via/PTH gets a real antipad opening and every
//! same-net via connects to its plane. A `ZoneIntent` is non-conductive metadata;
//! only the explicit `ConductiveRegion` rings are plane copper.

use okpcb_contracts::wire::{
    ConductiveRegion, Operation, PointUm, ProjectSnapshot, ZoneIntent, ZoneThermal,
};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::footprint::resolver::resolve_footprint;

/// Build the inner-plane closure operations from the POST-ROUTE snapshot.
pub fn plane_ops(
    snap: &ProjectSnapshot,
    catalog: &AssetCatalog,
) -> Vec<Operation> {
    let gnd_aps = antipads(snap, catalog, "net_gnd");
    let vsupply_aps = antipads(snap, catalog, "net_v_supply");
    vec![
        Operation::AddZoneIntent { zone_intent: zone_intent("zone_gnd_in1", "net_gnd", "In1.Cu") },
        Operation::AddZoneIntent { zone_intent: zone_intent("zone_v_supply_in2", "net_v_supply", "In2.Cu") },
        Operation::AddRegion { region: plane_region("region_gnd_in1", "zone_gnd_in1", "net_gnd", "In1.Cu", &gnd_aps) },
        Operation::AddRegion { region: plane_region("region_v_supply_in2", "zone_v_supply_in2", "net_v_supply", "In2.Cu", &vsupply_aps) },
    ]
}

fn zone_intent(id: &str, net_id: &str, layer: &str) -> ZoneIntent {
    ZoneIntent {
        id: id.to_string(),
        net_id: net_id.to_string(),
        layer: layer.to_string(),
        boundary: okpcb_contracts::wire::PolygonUm {
            rings: vec![vec![
                PointUm { x_um: 500, y_um: 500 },
                PointUm { x_um: 29980, y_um: 500 },
                PointUm { x_um: 29980, y_um: 68080 },
                PointUm { x_um: 500, y_um: 68080 },
            ]],
        },
        clearance_um: 200,
        priority: 0,
        thermal: ZoneThermal::Thermal {
            spoke_count: 4,
            spoke_width_um: 250,
            gap_um: 200,
            angle_offset_mdeg: 0,
        },
    }
}

/// Build a plane region: outer ring inset from the board, with square antipad holes.
fn plane_region(
    id: &str,
    zone_id: &str,
    net_id: &str,
    layer: &str,
    antipads: &[(i64, i64, i64)],
) -> ConductiveRegion {
    let mut rings: Vec<Vec<PointUm>> = vec![vec![
        PointUm { x_um: 500, y_um: 500 },
        PointUm { x_um: 29980, y_um: 500 },
        PointUm { x_um: 29980, y_um: 68080 },
        PointUm { x_um: 500, y_um: 68080 },
    ]];
    for &(cx, cy, half) in antipads {
        // Square hole (CCW winding not required for holes; kernel tolerates).
        rings.push(vec![
            PointUm { x_um: cx - half, y_um: cy - half },
            PointUm { x_um: cx + half, y_um: cy - half },
            PointUm { x_um: cx + half, y_um: cy + half },
            PointUm { x_um: cx - half, y_um: cy + half },
        ]);
    }
    ConductiveRegion {
        id: id.to_string(),
        zone_intent_id: Some(zone_id.to_string()),
        net_id: net_id.to_string(),
        layer: layer.to_string(),
        rings,
    }
}

/// Compute antipad obstacles for a plane: every foreign-net PTH pad, every NPTH
/// hole, and every foreign via. Returns `(center_x, center_y, half_size_um)`.
pub fn antipads(
    snap: &ProjectSnapshot,
    catalog: &AssetCatalog,
    plane_net: &str,
) -> Vec<(i64, i64, i64)> {
    let stackup = snap.board.stackup.layer_names();
    let mut out = Vec::new();
    for part in &snap.circuit.parts {
        let Some(placement) = snap.board.placements.iter().find(|p| p.part_id == part.id) else { continue };
        let Ok(fp) = okpcb_core::board::operations::resolve_part_footprint(part, catalog) else { continue };
        let Ok(resolved) = resolve_footprint(&fp, &part.id, placement, &stackup) else { continue };
        let pt = catalog.resolve_part_type(&part.part_type).unwrap();
        let variant = pt.package_variants.iter().find(|v| v.id == part.package_variant_id).unwrap();
        let mut pad_net: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
        for entry in &variant.pin_pad_map {
            let net_id = snap
                .circuit
                .nets
                .iter()
                .find(|n| n.pins.iter().any(|p| p.part_id == part.id && p.pin_number == entry.pin_number))
                .map(|n| n.id.clone());
            if let Some(n) = &net_id {
                for pn in &entry.pad_numbers {
                    pad_net.insert(pn.clone(), n.clone());
                }
            }
        }
        for pad in &resolved.pads {
            let net = pad_net.get(&pad.number).cloned();
            if pad.kind == "pth" {
                // Foreign PTH pad -> antipad. Same-net -> leave solid (plane connects).
                if net.as_deref() != Some(plane_net) {
                    let d = pad
                        .copper
                        .first()
                        .and_then(|a| match &a.shape {
                            okpcb_core::geometry::ResolvedShape::Circle { diameter_um, .. } => Some(*diameter_um),
                            _ => None,
                        })
                        .unwrap_or(1700);
                    out.push((pad.center.x_um, pad.center.y_um, (d + 400) / 2));
                }
            } else if pad.kind == "npth" {
                // Netless hole -> antipad.
                let d = pad
                    .drill
                    .as_ref()
                    .map(|dr| match &dr.kind {
                        okpcb_core::footprint::resolved::ResolvedDrillKind::Round { diameter_um, .. } => *diameter_um,
                        _ => 1200,
                    })
                    .unwrap_or(1200);
                out.push((pad.center.x_um, pad.center.y_um, (d + 400) / 2));
            }
        }
    }
    // Vias.
    for via in &snap.board.copper.vias {
        if via.net_id != plane_net {
            out.push((via.position.x_um, via.position.y_um, (via.diameter_um + 400) / 2));
        }
    }
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{build_design, reduce_in_process};

    #[test]
    fn plane_ops_compute_antipads_against_the_placed_board() {
        let design = build_design();
        let snap = reduce_in_process(&design);

        // A fully placed board has foreign PTH pads (connectors + pot terminals)
        // and NPTH support holes, so both planes must carry antipads even before
        // any routing (vias) exists.
        let gnd_aps = antipads(&snap, &design.catalog, "net_gnd");
        let vs_aps = antipads(&snap, &design.catalog, "net_v_supply");
        assert!(!gnd_aps.is_empty(), "GND plane needs antipads");
        assert!(!vs_aps.is_empty(), "V_SUPPLY plane needs antipads");

        for &(cx, cy, half) in gnd_aps.iter().chain(vs_aps.iter()) {
            assert!(half > 0);
            assert!(cx >= 0 && cy >= 0);
        }

        let ops = plane_ops(&snap, &design.catalog);
        assert_eq!(ops.len(), 4, "two zone intents + two regions");

        // The regions are emitted with their zone intent ids linked.
        let mut zone_ids = std::collections::BTreeSet::new();
        let mut region_ids = std::collections::BTreeSet::new();
        for op in &ops {
            match op {
                Operation::AddZoneIntent { zone_intent } => {
                    zone_ids.insert(zone_intent.id.clone());
                }
                Operation::AddRegion { region } => {
                    region_ids.insert(region.id.clone());
                    assert!(region.zone_intent_id.is_some());
                }
                other => panic!("unexpected plane op: {:?}", other.kind()),
            }
        }
        assert_eq!(zone_ids.len(), 2);
        assert_eq!(region_ids.len(), 2);
    }

    #[test]
    fn plane_ops_commit_cleanly_through_the_reducer() {
        use okpcb_contracts::wire::OperationEnvelope;
        use okpcb_core::reducer::reduce_batch;

        let design = build_design();
        let snap = reduce_in_process(&design);

        let ops = plane_ops(&snap, &design.catalog);
        let envelope = OperationEnvelope {
            op_id: "op_imix_planes_001".to_string(),
            author: "agent:finalize".to_string(),
            expected_revision: snap.revision,
            strict_drc: false,
            operations: ops,
        };

        // The plane closure must reduce cleanly against the placed board: the
        // zone intents + ConductiveRegion planes with square antipad holes
        // (foreign PTH pads, NPTH holes) must not trip ring/winding validation.
        let reduced = reduce_batch(&snap, &envelope, &design.catalog)
            .unwrap_or_else(|e| panic!("plane ops must commit: {e:?}"))
            .snapshot;

        assert_eq!(reduced.board.copper.zone_intents.len(), 2);
        assert_eq!(reduced.board.copper.regions.len(), 2);
        // Each region must carry antipad holes (outer ring + >= 1 hole ring).
        for region in &reduced.board.copper.regions {
            assert!(
                region.rings.len() >= 2,
                "region {} must have antipad holes (found {} rings)",
                region.id,
                region.rings.len()
            );
        }
    }
}
