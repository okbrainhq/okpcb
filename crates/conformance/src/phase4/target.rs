//! Phase 4 execution target: footprint geometry, outline, board ops, SVG.

use okpcb_contracts::asset_digest::verify_asset_digest;
use okpcb_contracts::wire::{Footprint, PartType, Placement, ProjectSnapshot, Stackup};
use okpcb_core::assets::catalog::{AssetCatalog, AssetKind};
use okpcb_core::board::outline::{normalize_outline, outline_area_um2, outline_bounds};
use okpcb_core::footprint::resolver::resolve_footprint;
use okpcb_projections::board::render_board_svg;
use serde_json::{Value, json};

use crate::phase4::case::{Phase4Capability, Phase4Case};

/// The output of executing one Phase 4 capability.
pub enum Phase4Output {
    Json(Value),
    Svg(Vec<u8>),
}

fn point_json(p: okpcb_core::units::Point) -> Value {
    json!({ "x_um": p.x_um, "y_um": p.y_um })
}

fn bounds_json(b: okpcb_core::units::Bounds) -> Value {
    json!({
        "min_x_um": b.min_x, "min_y_um": b.min_y,
        "max_x_um": b.max_x, "max_y_um": b.max_y
    })
}

fn resolved_to_json(r: &okpcb_core::footprint::resolved::ResolvedFootprint) -> Value {
    let pads: Vec<Value> = r
        .pads
        .iter()
        .map(|p| {
            let copper_layers: Vec<String> = p.copper.iter().map(|a| a.layer.clone()).collect();
            let mask_layers: Vec<String> = p.mask.iter().map(|a| a.layer.clone()).collect();
            let paste_layers: Vec<String> = p.paste.iter().map(|a| a.layer.clone()).collect();
            let drill = p.drill.as_ref().map(|d| {
                let mut obj = serde_json::Map::new();
                obj.insert("plated".into(), json!(d.plated));
                match &d.kind {
                    okpcb_core::footprint::resolved::ResolvedDrillKind::Round {
                        center,
                        diameter_um,
                    } => {
                        obj.insert("kind".into(), json!("round"));
                        obj.insert("center".into(), point_json(*center));
                        obj.insert("diameter_um".into(), json!(diameter_um));
                    }
                    okpcb_core::footprint::resolved::ResolvedDrillKind::Slot {
                        center,
                        length_um,
                        width_um,
                        rotation_mdeg,
                        ..
                    } => {
                        obj.insert("kind".into(), json!("slot"));
                        obj.insert("center".into(), point_json(*center));
                        obj.insert("length_um".into(), json!(length_um));
                        obj.insert("width_um".into(), json!(width_um));
                        obj.insert("rotation_mdeg".into(), json!(rotation_mdeg));
                    }
                }
                Value::Object(obj)
            });
            json!({
                "number": p.number,
                "kind": p.kind,
                "center": point_json(p.center),
                "orientation_mdeg": p.orientation_mdeg,
                "copper_layers": copper_layers,
                "mask_layers": mask_layers,
                "paste_layers": paste_layers,
                "copper_bounds": p.copper_bounds.map(bounds_json),
                "overall_bounds": bounds_json(p.overall_bounds),
                "drill": drill,
            })
        })
        .collect();

    let graphics: Vec<Value> = r
        .graphics
        .iter()
        .map(|g| {
            json!({
                "id": g.id(),
                "layer": g.layer(),
                "bounds": bounds_json(g.bounds()),
            })
        })
        .collect();

    let courtyard = r.courtyard.as_ref().map(|c| {
        json!({
            "layer": c.layer,
            "rings": c.rings.iter().map(|ring| {
                ring.iter().map(|p| point_json(*p)).collect::<Vec<_>>()
            }).collect::<Vec<_>>(),
            "bounds": bounds_json(c.bounds),
        })
    });

    json!({
        "part_id": r.part_id,
        "footprint_id": r.footprint_id,
        "pads": pads,
        "graphics": graphics,
        "courtyard": courtyard,
        "body_bounds": bounds_json(r.body_bounds),
        "render_bounds": bounds_json(r.render_bounds),
    })
}

fn build_catalog(case: &Phase4Case) -> Result<AssetCatalog, String> {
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

fn build_snapshot(case: &Phase4Case, assets: &AssetCatalog) -> Result<ProjectSnapshot, String> {
    let base: ProjectSnapshot = case
        .project
        .as_ref()
        .map(|p| serde_json::from_value(p.clone()).map_err(|e| e.to_string()))
        .transpose()?
        .unwrap_or_else(|| okpcb_core::empty_project::new("proj_phase4", "Phase4"));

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

/// Execute a Phase 4 capability against a case.
pub fn execute(case: &Phase4Case) -> Result<Phase4Output, String> {
    match case.kind {
        Phase4Capability::FootprintGeometry => {
            let footprint: Footprint = serde_json::from_value(
                case.footprint
                    .as_ref()
                    .ok_or_else(|| "missing footprint".to_string())?
                    .clone(),
            )
            .map_err(|e| e.to_string())?;
            let placement: Placement = serde_json::from_value(
                case.placement
                    .as_ref()
                    .ok_or_else(|| "missing placement".to_string())?
                    .clone(),
            )
            .map_err(|e| e.to_string())?;
            let stackup: Stackup = serde_json::from_value(
                case.stackup
                    .as_ref()
                    .ok_or_else(|| "missing stackup".to_string())?
                    .clone(),
            )
            .map_err(|e| e.to_string())?;
            let resolved = resolve_footprint(
                &footprint,
                &placement.part_id,
                &placement,
                &stackup.layer_names(),
            )
            .map_err(|e| e.message)?;
            Ok(Phase4Output::Json(resolved_to_json(&resolved)))
        }
        Phase4Capability::OutlineGeometry => {
            let outline: okpcb_contracts::wire::BoardOutline = serde_json::from_value(
                case.outline
                    .as_ref()
                    .ok_or_else(|| "missing outline".to_string())?
                    .clone(),
            )
            .map_err(|e| e.to_string())?;
            let normalized = normalize_outline(&outline).map_err(|e| e.message)?;
            let bbox = outline_bounds(&normalized);
            let area = outline_area_um2(&normalized);
            Ok(Phase4Output::Json(json!({
                "contours": normalized.contours,
                "bbox": bounds_json(bbox),
                "area_um2": area,
            })))
        }
        Phase4Capability::BoardOperations => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            Ok(Phase4Output::Json(
                serde_json::to_value(&snapshot.board).map_err(|e| e.to_string())?,
            ))
        }
        Phase4Capability::BoardSvg => {
            let assets = build_catalog(case)?;
            let snapshot = build_snapshot(case, &assets)?;
            let bytes = render_board_svg(&snapshot, &assets).map_err(|e| e.to_string())?;
            Ok(Phase4Output::Svg(bytes))
        }
    }
}
