//! Phase 5 execution target.

use okpcb_contracts::asset_digest::verify_asset_digest;
use okpcb_contracts::wire::{
    CandidateCheckRequest, ClearanceProbe, Footprint, PartType, ProjectSnapshot, SpatialQuery,
};
use okpcb_core::analysis::build::build_model;
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::checks::drc::evaluate_drc;
use okpcb_core::connectivity::connectivity_response;
use okpcb_core::geometry::shape2d::{Body, Shape, d2, shapes_distance_um, shapes_touch};
use okpcb_core::routing::candidate::check_candidates;
use okpcb_core::routing::clearance::clearance;
use okpcb_core::routing::ratsnest::compute_ratsnest;
use okpcb_core::spatial::query::spatial_query;
use serde_json::{Value, json};

use crate::phase5::case::{Phase5Capability, Phase5Case};

fn point(v: &Value) -> Result<(i64, i64), String> {
    let o = v.as_object().ok_or("point must be object")?;
    let x = o.get("x_um").and_then(Value::as_i64).ok_or("x_um")?;
    let y = o.get("y_um").and_then(Value::as_i64).ok_or("y_um")?;
    Ok((x, y))
}

fn ring(v: &Value) -> Result<Vec<(i64, i64)>, String> {
    v.as_array()
        .ok_or("ring must be array")?
        .iter()
        .map(point)
        .collect()
}

fn shape(v: &Value) -> Result<Shape, String> {
    let o = v.as_object().ok_or("shape must be object")?;
    match o.get("kind").and_then(Value::as_str).ok_or("kind")? {
        "disk" => {
            let (x, y) = point(o.get("center").ok_or("center")?)?;
            let d = o
                .get("diameter_um")
                .and_then(Value::as_i64)
                .ok_or("diameter_um")?;
            Ok(Shape::disk(d2(x, y), d))
        }
        "capsule" => {
            let (ax, ay) = point(o.get("a").ok_or("a")?)?;
            let (bx, by) = point(o.get("b").ok_or("b")?)?;
            let w = o
                .get("width_um")
                .and_then(Value::as_i64)
                .ok_or("width_um")?;
            Ok(Shape::capsule(d2(ax, ay), d2(bx, by), w))
        }
        "rect" => {
            let (cx, cy) = point(o.get("center").ok_or("center")?)?;
            let size = o.get("size").ok_or("size")?;
            let w = size.get("w_um").and_then(Value::as_i64).ok_or("w_um")?;
            let h = size.get("h_um").and_then(Value::as_i64).ok_or("h_um")?;
            let rot = o.get("rotation_mdeg").and_then(Value::as_i64).unwrap_or(0);
            Ok(Shape::rect(okpcb_core::geometry::shape2d::rect_corners(
                d2(cx, cy),
                w,
                h,
                rot,
            )))
        }
        "region" => {
            let rings = o
                .get("rings")
                .ok_or("rings")?
                .as_array()
                .ok_or("rings array")?
                .iter()
                .map(|r| ring(r).map(|rr| rr.iter().map(|(x, y)| d2(*x, *y)).collect()))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Shape::polygon(rings))
        }
        other => Err(format!("unknown shape kind {other}")),
    }
}

fn build_catalog(case: &Phase5Case) -> Result<AssetCatalog, String> {
    let mut catalog = AssetCatalog::new();
    for fp in &case.footprints {
        verify_asset_digest(fp).map_err(|e| e.to_string())?;
        let footprint: Footprint = serde_json::from_value(fp.clone()).map_err(|e| e.to_string())?;
        catalog.insert(
            AssetKind::Footprint,
            &footprint.id,
            footprint.version,
            fp.clone(),
        );
    }
    for pt in &case.part_types {
        verify_asset_digest(pt).map_err(|e| e.to_string())?;
        let part_type: PartType = serde_json::from_value(pt.clone()).map_err(|e| e.to_string())?;
        catalog.insert(
            AssetKind::PartType,
            &part_type.id,
            part_type.version,
            pt.clone(),
        );
    }
    Ok(catalog)
}

fn build_snapshot(case: &Phase5Case, assets: &AssetCatalog) -> Result<ProjectSnapshot, String> {
    let base: ProjectSnapshot = case
        .project
        .as_ref()
        .map(|p| serde_json::from_value(p.clone()).map_err(|e| e.to_string()))
        .transpose()?
        .unwrap_or_else(|| okpcb_core::empty_project::new("proj_p5", "P5"));

    let mut snapshot = base;
    for env_value in &case.operations {
        let env: okpcb_contracts::wire::OperationEnvelope =
            serde_json::from_value(env_value.clone()).map_err(|e| e.to_string())?;
        let reduced = okpcb_core::reducer::reduce_batch(&snapshot, &env, assets)
            .map_err(|e| e.to_string())?;
        snapshot = reduced.snapshot;
    }
    Ok(snapshot)
}

/// Execute a Phase 5 capability against a case.
pub fn execute(case: &Phase5Case) -> Result<Value, String> {
    match case.kind {
        Phase5Capability::GeometryOverlap => {
            let a = shape(case.shape_a.as_ref().ok_or("shape_a")?)?;
            let b = shape(case.shape_b.as_ref().ok_or("shape_b")?)?;
            Ok(json!({
                "touch": shapes_touch(&a, &b),
                "distance_um": shapes_distance_um(&a, &b),
            }))
        }
        Phase5Capability::CopperOperations => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            Ok(serde_json::to_value(&snapshot.board.copper).map_err(|e| e.to_string())?)
        }
        Phase5Capability::Connectivity => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let model = build_model(&snapshot, &assets).map_err(|e| e.to_string())?;
            let net_id = case.net_id.as_deref().ok_or("net_id")?;
            let resp =
                connectivity_response(&snapshot, &assets, &model, net_id).ok_or("unknown net")?;
            Ok(serde_json::to_value(resp).map_err(|e| e.to_string())?)
        }
        Phase5Capability::Ratsnest => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let model = build_model(&snapshot, &assets).map_err(|e| e.to_string())?;
            let airwires = compute_ratsnest(&snapshot, &assets, &model);
            Ok(json!({
                "project_id": snapshot.id,
                "revision": snapshot.revision,
                "airwires": airwires,
            }))
        }
        Phase5Capability::Drc => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let model = build_model(&snapshot, &assets).map_err(|e| e.to_string())?;
            let drc = evaluate_drc(&snapshot, &model);
            Ok(json!({
                "status": drc.status,
                "codes": drc.errors.iter().map(|d| d.code.clone()).collect::<Vec<_>>(),
            }))
        }
        Phase5Capability::SpatialQuery => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let model = build_model(&snapshot, &assets).map_err(|e| e.to_string())?;
            let query: SpatialQuery =
                serde_json::from_value(case.query.as_ref().ok_or("query")?.clone())
                    .map_err(|e| e.to_string())?;
            let objects = spatial_query(&snapshot, &model, &query);
            Ok(json!({
                "project_id": snapshot.id,
                "revision": snapshot.revision,
                "query": query,
                "objects": objects,
            }))
        }
        Phase5Capability::ClearanceQuery => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let model = build_model(&snapshot, &assets).map_err(|e| e.to_string())?;
            let probe: ClearanceProbe =
                serde_json::from_value(case.probe.as_ref().ok_or("probe")?.clone())
                    .map_err(|e| e.to_string())?;
            let required = case.required_clearance_um.ok_or("required_clearance_um")?;
            let resp = clearance(
                &snapshot,
                &model,
                &probe,
                &case.layers,
                required,
                case.net_id.as_deref(),
                &case.ignore_objects,
            );
            Ok(serde_json::to_value(resp).map_err(|e| e.to_string())?)
        }
        Phase5Capability::CandidateCheck => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let req: CandidateCheckRequest =
                serde_json::from_value(case.candidates.as_ref().ok_or("candidates")?.clone())
                    .map_err(|e| e.to_string())?;
            let resp = check_candidates(&snapshot, &assets, &req).map_err(|e| e.to_string())?;
            Ok(serde_json::to_value(resp).map_err(|e| e.to_string())?)
        }
        Phase5Capability::ZoneRegionSemantics => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let model = build_model(&snapshot, &assets).map_err(|e| e.to_string())?;
            let net_id = case.net_id.as_deref().ok_or("net_id")?;
            let resp =
                connectivity_response(&snapshot, &assets, &model, net_id).ok_or("unknown net")?;
            // Zone intent must never appear in components; regions do.
            let zone_ids: Vec<String> = snapshot
                .board
                .copper
                .zone_intents
                .iter()
                .map(|z| z.id.clone())
                .collect();
            let region_ids: Vec<String> = snapshot
                .board
                .copper
                .regions
                .iter()
                .map(|r| r.id.clone())
                .collect();
            let zone_in_component = resp
                .components
                .iter()
                .any(|c| c.objects.iter().any(|o| zone_ids.contains(o)));
            let region_in_component = resp
                .components
                .iter()
                .any(|c| c.objects.iter().any(|o| region_ids.contains(o)));
            Ok(json!({
                "complete": resp.complete,
                "zone_intent_in_component": zone_in_component,
                "region_in_component": region_in_component,
            }))
        }
    }
}

/// A convenience for tests.
#[allow(dead_code)]
fn _body_disk(shape: &Shape) -> Option<(i64, i64, i64)> {
    match &shape.body {
        Body::Point(c) => Some((c.x_um, c.y_um, shape.radius)),
        _ => None,
    }
}
