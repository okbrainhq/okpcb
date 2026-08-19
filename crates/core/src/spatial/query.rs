//! Spatial query response builder.

use okpcb_contracts::wire::{BoundsUm, ProjectSnapshot, SpatialKind, SpatialObject, SpatialQuery};
use serde_json::{Value, json};

use crate::analysis::model::BoardModel;
use crate::units::Bounds;

fn bbox(b: Bounds) -> BoundsUm {
    BoundsUm {
        min_x_um: b.min_x,
        min_y_um: b.min_y,
        max_x_um: b.max_x,
        max_y_um: b.max_y,
    }
}

fn bounds_intersect(a: &Bounds, q: &BoundsUm) -> bool {
    a.min_x <= q.max_x_um && a.max_x >= q.min_x_um && a.min_y <= q.max_y_um && a.max_y >= q.min_y_um
}

fn want_kind(kinds: &[SpatialKind], k: SpatialKind) -> bool {
    kinds.is_empty() || kinds.contains(&k)
}

fn want_layer(layers: &[String], l: &str) -> bool {
    layers.iter().any(|q| q == l)
}

fn pt(x: i64, y: i64) -> Value {
    json!({ "x_um": x, "y_um": y })
}

/// Build the spatial response objects for a query.
pub fn spatial_query(
    snapshot: &ProjectSnapshot,
    model: &BoardModel,
    query: &SpatialQuery,
) -> Vec<SpatialObject> {
    let mut out: Vec<SpatialObject> = Vec::new();
    let qbox = &query.bbox;

    // Pads + drills.
    for pad in &model.pads {
        let Some(pad_obj) = model.copper.iter().find(|o| o.object_ref == pad.object_ref) else {
            continue;
        };
        let layers: Vec<String> = pad_obj.layers.iter().map(|l| l.layer.clone()).collect();
        let intersects = layers.iter().any(|l| want_layer(&query.layers, l))
            && bounds_intersect(&pad_obj.bounds, qbox);
        if !intersects {
            continue;
        }
        if !want_kind(&query.kinds, SpatialKind::Pad) {
            continue;
        }
        let geometry = if query.include_geometry {
            Some(json!({
                "center": pt(pad.center.x_um / 2, pad.center.y_um / 2),
                "layers": layers,
            }))
        } else {
            None
        };
        out.push(SpatialObject {
            object_ref: pad.object_ref.clone(),
            kind: SpatialKind::Pad,
            bounds: bbox(pad_obj.bounds),
            layers,
            net_id: pad.net_id.clone(),
            geometry,
        });
    }

    // Traces.
    for trace in &snapshot.board.copper.traces {
        let r = crate::copper::resolved::resolve_trace(trace);
        if !want_layer(&query.layers, &trace.layer) || !bounds_intersect(&r.bounds, qbox) {
            continue;
        }
        if !want_kind(&query.kinds, SpatialKind::Trace) {
            continue;
        }
        let geometry = if query.include_geometry {
            Some(serde_json::to_value(trace).unwrap_or(Value::Null))
        } else {
            None
        };
        out.push(SpatialObject {
            object_ref: trace.id.clone(),
            kind: SpatialKind::Trace,
            bounds: bbox(r.bounds),
            layers: vec![trace.layer.clone()],
            net_id: Some(trace.net_id.clone()),
            geometry,
        });
    }

    // Vias.
    let stackup = snapshot.board.stackup.layer_names();
    for via in &snapshot.board.copper.vias {
        let r = crate::copper::resolved::resolve_via(via, &stackup);
        let layers: Vec<String> = r.span.clone();
        if !layers.iter().any(|l| want_layer(&query.layers, l))
            || !bounds_intersect(&r.bounds, qbox)
        {
            continue;
        }
        if !want_kind(&query.kinds, SpatialKind::Via) {
            continue;
        }
        let geometry = if query.include_geometry {
            Some(serde_json::to_value(via).unwrap_or(Value::Null))
        } else {
            None
        };
        out.push(SpatialObject {
            object_ref: via.id.clone(),
            kind: SpatialKind::Via,
            bounds: bbox(r.bounds),
            layers,
            net_id: Some(via.net_id.clone()),
            geometry,
        });
    }

    // Regions.
    for region in &snapshot.board.copper.regions {
        let r = crate::copper::resolved::resolve_region(region);
        if !want_layer(&query.layers, &region.layer) || !bounds_intersect(&r.bounds, qbox) {
            continue;
        }
        if !want_kind(&query.kinds, SpatialKind::Region) {
            continue;
        }
        let geometry = if query.include_geometry {
            Some(serde_json::to_value(region).unwrap_or(Value::Null))
        } else {
            None
        };
        out.push(SpatialObject {
            object_ref: region.id.clone(),
            kind: SpatialKind::Region,
            bounds: bbox(r.bounds),
            layers: vec![region.layer.clone()],
            net_id: Some(region.net_id.clone()),
            geometry,
        });
    }

    // Zone intents.
    for zone in &snapshot.board.copper.zone_intents {
        let r = crate::copper::resolved::resolve_zone_intent(zone);
        if !want_layer(&query.layers, &zone.layer) || !bounds_intersect(&r.bounds, qbox) {
            continue;
        }
        if !want_kind(&query.kinds, SpatialKind::ZoneIntent) {
            continue;
        }
        let geometry = if query.include_geometry {
            Some(serde_json::to_value(zone).unwrap_or(Value::Null))
        } else {
            None
        };
        out.push(SpatialObject {
            object_ref: zone.id.clone(),
            kind: SpatialKind::ZoneIntent,
            bounds: bbox(r.bounds),
            layers: vec![zone.layer.clone()],
            net_id: Some(zone.net_id.clone()),
            geometry,
        });
    }

    // Outline contours.
    for contour in &snapshot.board.outline.contours {
        let pts = crate::board::outline::flatten_contour(contour);
        let mut b = Bounds::empty();
        for p in &pts {
            b = b.union(&Bounds::from_point(crate::units::Point::new(
                p.x_um, p.y_um,
            )));
        }
        if !want_layer(&query.layers, "Edge.Cuts") || !bounds_intersect(&b, qbox) {
            continue;
        }
        if !want_kind(&query.kinds, SpatialKind::Outline) {
            continue;
        }
        let geometry = if query.include_geometry {
            Some(serde_json::to_value(contour).unwrap_or(Value::Null))
        } else {
            None
        };
        out.push(SpatialObject {
            object_ref: contour.id.clone(),
            kind: SpatialKind::Outline,
            bounds: bbox(b),
            layers: vec!["Edge.Cuts".to_string()],
            net_id: None,
            geometry,
        });
    }

    // Placements.
    for placement in &snapshot.board.placements {
        let Some(body) = model
            .placements
            .iter()
            .find(|p| p.part_id == placement.part_id)
        else {
            continue;
        };
        let layer = if placement.side == "B" {
            "B.Fab"
        } else {
            "F.Fab"
        };
        if !want_layer(&query.layers, layer) || !bounds_intersect(&body.bounds, qbox) {
            continue;
        }
        if !want_kind(&query.kinds, SpatialKind::Placement) {
            continue;
        }
        let geometry = if query.include_geometry {
            Some(serde_json::to_value(placement).unwrap_or(Value::Null))
        } else {
            None
        };
        out.push(SpatialObject {
            object_ref: placement.part_id.clone(),
            kind: SpatialKind::Placement,
            bounds: bbox(body.bounds),
            layers: vec![layer.to_string()],
            net_id: None,
            geometry,
        });
    }

    // Courtyards.
    for body in &model.placements {
        let Some((layer, rings, bounds)) = &body.courtyard else {
            continue;
        };
        if !want_layer(&query.layers, layer) || !bounds_intersect(bounds, qbox) {
            continue;
        }
        if !want_kind(&query.kinds, SpatialKind::Courtyard) {
            continue;
        }
        let geometry = if query.include_geometry {
            Some(json!({
                "rings": rings.iter().map(|r| r.iter().map(|p| pt(p.x_um / 2, p.y_um / 2)).collect::<Vec<_>>()).collect::<Vec<_>>(),
            }))
        } else {
            None
        };
        out.push(SpatialObject {
            object_ref: format!("{}:courtyard", body.part_id),
            kind: SpatialKind::Courtyard,
            bounds: bbox(*bounds),
            layers: vec![layer.clone()],
            net_id: None,
            geometry,
        });
    }

    out.sort_by(|a, b| {
        a.object_ref
            .cmp(&b.object_ref)
            .then_with(|| a.kind.cmp(&b.kind))
    });
    out.dedup_by(|a, b| a.object_ref == b.object_ref && a.kind == b.kind);
    out
}
