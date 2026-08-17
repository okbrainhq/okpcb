//! Copper-domain reducer operations (add/update/remove trace, via, zone intent,
//! and conductive region), plus cross-object integrity helpers.

use okpcb_contracts::wire::{
    ConductiveRegion, LineOrArcSegment, ProjectSnapshot, Trace, Via, ZoneIntent,
};

use crate::circuit::index::find_net;
use crate::circuit::operations::OpFailure;
use crate::copper::normalize::normalize_polygon;
use crate::geometry::engine::dist_sq;
use crate::geometry::shape2d::d2;
use crate::layer::COPPER_LAYERS;
use crate::units::{MAX_COORDINATE_UM, MIN_COORDINATE_UM};

fn fail(path: &str, message: impl Into<String>) -> OpFailure {
    OpFailure {
        path: path.to_string(),
        message: message.into(),
    }
}

fn layer_in_stackup(snapshot: &ProjectSnapshot, layer: &str) -> bool {
    snapshot
        .board
        .stackup
        .layers
        .iter()
        .any(|l| l.name == layer)
}

/// The board must be configured before authoring copper.
fn require_board(snapshot: &ProjectSnapshot, path: &str) -> Result<(), OpFailure> {
    if snapshot.board.outline.contours.is_empty() {
        return Err(fail("/outline", "board outline is empty"));
    }
    if snapshot.board.stackup.layers.is_empty() {
        return Err(fail("/stackup", "board stackup is not complete"));
    }
    if snapshot.board.rules.is_none() {
        return Err(fail("/rules", "board rules are not configured"));
    }
    let _ = path;
    Ok(())
}

fn require_net(snapshot: &ProjectSnapshot, net_id: &str, path: &str) -> Result<(), OpFailure> {
    if find_net(snapshot, net_id).is_none() {
        return Err(fail(path, format!("net `{net_id}` does not exist")));
    }
    Ok(())
}

/// Whether `id` is already used by any copper collection.
fn copper_id_used(snapshot: &ProjectSnapshot, id: &str) -> bool {
    snapshot.board.copper.traces.iter().any(|t| t.id == id)
        || snapshot.board.copper.vias.iter().any(|v| v.id == id)
        || snapshot
            .board
            .copper
            .zone_intents
            .iter()
            .any(|z| z.id == id)
        || snapshot.board.copper.regions.iter().any(|r| r.id == id)
}

fn in_domain_um(min_x: i64, min_y: i64, max_x: i64, max_y: i64) -> bool {
    min_x >= MIN_COORDINATE_UM
        && min_y >= MIN_COORDINATE_UM
        && max_x <= MAX_COORDINATE_UM
        && max_y <= MAX_COORDINATE_UM
}

/// Validate a trace centerline structurally and check domain representability.
fn validate_trace(snapshot: &ProjectSnapshot, trace: &Trace) -> Result<(), OpFailure> {
    if trace.path.is_empty() {
        return Err(fail("/trace/path", "trace path is empty"));
    }
    if !layer_in_stackup(snapshot, &trace.layer) {
        return Err(fail(
            "/trace/layer",
            format!("layer `{}` is not in the stackup", trace.layer),
        ));
    }
    require_net(snapshot, &trace.net_id, "/trace/net_id")?;

    let mut current = d2(trace.start.x_um, trace.start.y_um);
    let mut min_x = current.x_um;
    let mut min_y = current.y_um;
    let mut max_x = current.x_um;
    let mut max_y = current.y_um;

    for (i, seg) in trace.path.iter().enumerate() {
        let seg_path = format!("/trace/path/{i}");
        let to = match seg {
            LineOrArcSegment::Line { to } => d2(to.x_um, to.y_um),
            LineOrArcSegment::Arc {
                to,
                center,
                direction: _,
            } => {
                let to_p = d2(to.x_um, to.y_um);
                let center_p = d2(center.x_um, center.y_um);
                if to_p == current {
                    return Err(fail(&seg_path, "arc has identical start and end points"));
                }
                if dist_sq(current, center_p) != dist_sq(to_p, center_p) {
                    return Err(fail(
                        &seg_path,
                        "arc endpoints have unequal squared radii from center",
                    ));
                }
                if current == center_p {
                    return Err(fail(&seg_path, "arc has zero radius"));
                }
                to_p
            }
        };
        if to == current {
            return Err(fail(&seg_path, "line segment has zero length"));
        }
        min_x = min_x.min(to.x_um);
        min_y = min_y.min(to.y_um);
        max_x = max_x.max(to.x_um);
        max_y = max_y.max(to.y_um);
        current = to;
    }

    // Outward stroke bounds (doubled): expand by the width.
    let half = trace.width_um;
    if !in_domain_um(
        (min_x - half) / 2,
        (min_y - half) / 2,
        (max_x + half + 1) / 2,
        (max_y + half + 1) / 2,
    ) {
        return Err(fail("/trace", "trace bounds exceed the coordinate domain"));
    }
    Ok(())
}

fn validate_via(snapshot: &ProjectSnapshot, via: &Via) -> Result<(), OpFailure> {
    require_net(snapshot, &via.net_id, "/via/net_id")?;
    if via.span != ["F.Cu".to_string(), "B.Cu".to_string()] {
        return Err(fail(
            "/via/span",
            "span must be exactly [\"F.Cu\", \"B.Cu\"]",
        ));
    }
    if via.diameter_um <= via.drill_um {
        return Err(fail(
            "/via/diameter_um",
            "via diameter must be strictly greater than drill",
        ));
    }
    let r = (via.diameter_um + 1) / 2;
    if !in_domain_um(
        via.position.x_um - r,
        via.position.y_um - r,
        via.position.x_um + r,
        via.position.y_um + r,
    ) {
        return Err(fail("/via", "via bounds exceed the coordinate domain"));
    }
    Ok(())
}

fn validate_zone_intent(
    snapshot: &ProjectSnapshot,
    z: &ZoneIntent,
) -> Result<ZoneIntent, OpFailure> {
    if !layer_in_stackup(snapshot, &z.layer) {
        return Err(fail(
            "/zone_intent/layer",
            format!("layer `{}` is not in the stackup", z.layer),
        ));
    }
    require_net(snapshot, &z.net_id, "/zone_intent/net_id")?;
    let rings = normalize_polygon(&z.boundary.rings, "/zone_intent/boundary")?;
    Ok(ZoneIntent {
        boundary: okpcb_contracts::wire::PolygonUm { rings },
        ..z.clone()
    })
}

fn validate_region(
    snapshot: &ProjectSnapshot,
    r: &ConductiveRegion,
) -> Result<ConductiveRegion, OpFailure> {
    if !layer_in_stackup(snapshot, &r.layer) {
        return Err(fail(
            "/region/layer",
            format!("layer `{}` is not in the stackup", r.layer),
        ));
    }
    require_net(snapshot, &r.net_id, "/region/net_id")?;
    let rings = normalize_polygon(&r.rings, "/region/rings")?;
    Ok(ConductiveRegion { rings, ..r.clone() })
}

// ---------------------------------------------------------------------------
// Trace
// ---------------------------------------------------------------------------

pub fn add_trace(snapshot: &mut ProjectSnapshot, trace: &Trace) -> Result<Vec<String>, OpFailure> {
    require_board(snapshot, "/outline")?;
    if copper_id_used(snapshot, &trace.id) {
        return Err(fail(
            "/trace/id",
            format!("copper id `{}` already exists", trace.id),
        ));
    }
    validate_trace(snapshot, trace)?;
    snapshot.board.copper.traces.push(trace.clone());
    snapshot.board.copper.traces.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(vec![trace.id.clone()])
}

pub fn update_trace(
    snapshot: &mut ProjectSnapshot,
    trace: &Trace,
) -> Result<Vec<String>, OpFailure> {
    require_board(snapshot, "/outline")?;
    if !snapshot
        .board
        .copper
        .traces
        .iter()
        .any(|t| t.id == trace.id)
    {
        if copper_id_used(snapshot, &trace.id) {
            return Err(fail("/trace/id", "id belongs to a different copper kind"));
        }
        return Err(fail(
            "/trace/id",
            format!("trace `{}` does not exist", trace.id),
        ));
    }
    validate_trace(snapshot, trace)?;
    if let Some(t) = snapshot
        .board
        .copper
        .traces
        .iter_mut()
        .find(|t| t.id == trace.id)
    {
        *t = trace.clone();
    }
    Ok(vec![trace.id.clone()])
}

pub fn remove_trace(
    snapshot: &mut ProjectSnapshot,
    trace_id: &str,
) -> Result<Vec<String>, OpFailure> {
    if !snapshot
        .board
        .copper
        .traces
        .iter()
        .any(|t| t.id == trace_id)
    {
        return Err(fail(
            "/trace_id",
            format!("trace `{trace_id}` does not exist"),
        ));
    }
    snapshot.board.copper.traces.retain(|t| t.id != trace_id);
    Ok(vec![trace_id.to_string()])
}

// ---------------------------------------------------------------------------
// Via
// ---------------------------------------------------------------------------

pub fn add_via(snapshot: &mut ProjectSnapshot, via: &Via) -> Result<Vec<String>, OpFailure> {
    require_board(snapshot, "/outline")?;
    if copper_id_used(snapshot, &via.id) {
        return Err(fail(
            "/via/id",
            format!("copper id `{}` already exists", via.id),
        ));
    }
    validate_via(snapshot, via)?;
    snapshot.board.copper.vias.push(via.clone());
    snapshot.board.copper.vias.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(vec![via.id.clone()])
}

pub fn update_via(snapshot: &mut ProjectSnapshot, via: &Via) -> Result<Vec<String>, OpFailure> {
    require_board(snapshot, "/outline")?;
    if !snapshot.board.copper.vias.iter().any(|v| v.id == via.id) {
        if copper_id_used(snapshot, &via.id) {
            return Err(fail("/via/id", "id belongs to a different copper kind"));
        }
        return Err(fail("/via/id", format!("via `{}` does not exist", via.id)));
    }
    validate_via(snapshot, via)?;
    if let Some(v) = snapshot
        .board
        .copper
        .vias
        .iter_mut()
        .find(|v| v.id == via.id)
    {
        *v = via.clone();
    }
    Ok(vec![via.id.clone()])
}

pub fn remove_via(snapshot: &mut ProjectSnapshot, via_id: &str) -> Result<Vec<String>, OpFailure> {
    if !snapshot.board.copper.vias.iter().any(|v| v.id == via_id) {
        return Err(fail("/via_id", format!("via `{via_id}` does not exist")));
    }
    snapshot.board.copper.vias.retain(|v| v.id != via_id);
    Ok(vec![via_id.to_string()])
}

// ---------------------------------------------------------------------------
// Zone intent
// ---------------------------------------------------------------------------

pub fn add_zone_intent(
    snapshot: &mut ProjectSnapshot,
    z: &ZoneIntent,
) -> Result<Vec<String>, OpFailure> {
    require_board(snapshot, "/outline")?;
    if copper_id_used(snapshot, &z.id) {
        return Err(fail(
            "/zone_intent/id",
            format!("copper id `{}` already exists", z.id),
        ));
    }
    let z = validate_zone_intent(snapshot, z)?;
    let id = z.id.clone();
    snapshot.board.copper.zone_intents.push(z);
    snapshot
        .board
        .copper
        .zone_intents
        .sort_by(|a, b| a.id.cmp(&b.id));
    Ok(vec![id])
}

pub fn update_zone_intent(
    snapshot: &mut ProjectSnapshot,
    z: &ZoneIntent,
) -> Result<Vec<String>, OpFailure> {
    require_board(snapshot, "/outline")?;
    if !snapshot
        .board
        .copper
        .zone_intents
        .iter()
        .any(|x| x.id == z.id)
    {
        if copper_id_used(snapshot, &z.id) {
            return Err(fail(
                "/zone_intent/id",
                "id belongs to a different copper kind",
            ));
        }
        return Err(fail(
            "/zone_intent/id",
            format!("zone intent `{}` does not exist", z.id),
        ));
    }
    let z = validate_zone_intent(snapshot, z)?;
    if let Some(x) = snapshot
        .board
        .copper
        .zone_intents
        .iter_mut()
        .find(|x| x.id == z.id)
    {
        *x = z.clone();
    }
    Ok(vec![z.id.clone()])
}

pub fn remove_zone_intent(
    snapshot: &mut ProjectSnapshot,
    zone_intent_id: &str,
) -> Result<Vec<String>, OpFailure> {
    if !snapshot
        .board
        .copper
        .zone_intents
        .iter()
        .any(|z| z.id == zone_intent_id)
    {
        return Err(fail(
            "/zone_intent_id",
            format!("zone intent `{zone_intent_id}` does not exist"),
        ));
    }
    if snapshot
        .board
        .copper
        .regions
        .iter()
        .any(|r| r.zone_intent_id.as_deref() == Some(zone_intent_id))
    {
        return Err(fail(
            "/zone_intent_id",
            "zone intent is still referenced by a region",
        ));
    }
    snapshot
        .board
        .copper
        .zone_intents
        .retain(|z| z.id != zone_intent_id);
    Ok(vec![zone_intent_id.to_string()])
}

// ---------------------------------------------------------------------------
// Conductive region
// ---------------------------------------------------------------------------

pub fn add_region(
    snapshot: &mut ProjectSnapshot,
    region: &ConductiveRegion,
) -> Result<Vec<String>, OpFailure> {
    require_board(snapshot, "/outline")?;
    if copper_id_used(snapshot, &region.id) {
        return Err(fail(
            "/region/id",
            format!("copper id `{}` already exists", region.id),
        ));
    }
    validate_region_zone_link(snapshot, region, "/region")?;
    let region = validate_region(snapshot, region)?;
    let id = region.id.clone();
    snapshot.board.copper.regions.push(region);
    snapshot
        .board
        .copper
        .regions
        .sort_by(|a, b| a.id.cmp(&b.id));
    Ok(vec![id])
}

pub fn update_region(
    snapshot: &mut ProjectSnapshot,
    region: &ConductiveRegion,
) -> Result<Vec<String>, OpFailure> {
    require_board(snapshot, "/outline")?;
    if !snapshot
        .board
        .copper
        .regions
        .iter()
        .any(|r| r.id == region.id)
    {
        if copper_id_used(snapshot, &region.id) {
            return Err(fail("/region/id", "id belongs to a different copper kind"));
        }
        return Err(fail(
            "/region/id",
            format!("region `{}` does not exist", region.id),
        ));
    }
    validate_region_zone_link(snapshot, region, "/region")?;
    let region = validate_region(snapshot, region)?;
    if let Some(r) = snapshot
        .board
        .copper
        .regions
        .iter_mut()
        .find(|r| r.id == region.id)
    {
        *r = region.clone();
    }
    Ok(vec![region.id.clone()])
}

pub fn remove_region(
    snapshot: &mut ProjectSnapshot,
    region_id: &str,
) -> Result<Vec<String>, OpFailure> {
    if !snapshot
        .board
        .copper
        .regions
        .iter()
        .any(|r| r.id == region_id)
    {
        return Err(fail(
            "/region_id",
            format!("region `{region_id}` does not exist"),
        ));
    }
    snapshot.board.copper.regions.retain(|r| r.id != region_id);
    Ok(vec![region_id.to_string()])
}

/// If a region links a zone intent, that zone must exist and have matching net
/// and layer (final-candidate invariant).
fn validate_region_zone_link(
    snapshot: &ProjectSnapshot,
    region: &ConductiveRegion,
    path: &str,
) -> Result<(), OpFailure> {
    if let Some(zid) = &region.zone_intent_id {
        let Some(zone) = snapshot
            .board
            .copper
            .zone_intents
            .iter()
            .find(|z| &z.id == zid)
        else {
            return Err(fail(
                &format!("{path}/zone_intent_id"),
                format!("zone intent `{zid}` does not exist"),
            ));
        };
        if zone.net_id != region.net_id {
            return Err(fail(
                &format!("{path}/zone_intent_id"),
                "linked zone intent has a different net",
            ));
        }
        if zone.layer != region.layer {
            return Err(fail(
                &format!("{path}/zone_intent_id"),
                "linked zone intent has a different layer",
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Cross-object integrity (used by existing circuit/board operations)
// ---------------------------------------------------------------------------

/// True when any copper object references `net_id`.
pub fn copper_references_net(snapshot: &ProjectSnapshot, net_id: &str) -> bool {
    snapshot
        .board
        .copper
        .traces
        .iter()
        .any(|t| t.net_id == net_id)
        || snapshot
            .board
            .copper
            .vias
            .iter()
            .any(|v| v.net_id == net_id)
        || snapshot
            .board
            .copper
            .zone_intents
            .iter()
            .any(|z| z.net_id == net_id)
        || snapshot
            .board
            .copper
            .regions
            .iter()
            .any(|r| r.net_id == net_id)
}

/// True when any copper object uses `layer`.
pub fn copper_references_layer(snapshot: &ProjectSnapshot, layer: &str) -> bool {
    snapshot
        .board
        .copper
        .traces
        .iter()
        .any(|t| t.layer == layer)
        || snapshot
            .board
            .copper
            .regions
            .iter()
            .any(|r| r.layer == layer)
        || snapshot
            .board
            .copper
            .zone_intents
            .iter()
            .any(|z| z.layer == layer)
}

/// The copper layer names that must remain in the stackup (used by set_stackup).
pub fn copper_layers_in_use(snapshot: &ProjectSnapshot) -> Vec<String> {
    let mut layers: Vec<String> = snapshot
        .board
        .copper
        .traces
        .iter()
        .map(|t| t.layer.clone())
        .chain(
            snapshot
                .board
                .copper
                .regions
                .iter()
                .map(|r| r.layer.clone()),
        )
        .chain(
            snapshot
                .board
                .copper
                .zone_intents
                .iter()
                .map(|z| z.layer.clone()),
        )
        .collect();
    layers.sort();
    layers.dedup();
    layers.retain(|l| COPPER_LAYERS.contains(&l.as_str()));
    layers
}
