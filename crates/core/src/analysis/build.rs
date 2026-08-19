//! Deterministic full build of the resolved board model.

use std::collections::HashMap;

use okpcb_contracts::wire::ProjectSnapshot;
use okpcb_contracts::wire::common::pad_object_ref;

use crate::analysis::model::{
    BoardModel, ConductiveObject, CopperKind, DrillInfo, LayerCopper, MaskOpening, PadEndpoint,
    PlacementBody, SilkGraphic,
};
use crate::assets::binding::find_package_variant;
use crate::assets::catalog::AssetCatalog;
use crate::board::operations::resolve_part_footprint;
use crate::board::outline::flatten_contour;
use crate::circuit::index::{find_net, find_part};
use crate::copper::resolved::{resolve_region, resolve_trace, resolve_via, resolve_zone_intent};
use crate::footprint::resolved::{
    ResolvedAperture, ResolvedDrillKind, ResolvedFootprint, ResolvedGraphic, ResolvedPad,
};
use crate::footprint::resolver::resolve_footprint;
use crate::geometry::ResolvedShape;
use crate::geometry::shape2d::{Shape, d2, rect_corners};
use crate::units::{Bounds, Point};

fn doubled_shape(shape: &ResolvedShape) -> Shape {
    match shape {
        ResolvedShape::Circle {
            center,
            diameter_um,
        } => Shape::disk(d2(center.x_um, center.y_um), *diameter_um),
        ResolvedShape::Rect {
            center,
            size,
            rotation_mdeg,
        } => Shape::rect(rect_corners(
            d2(center.x_um, center.y_um),
            size.w_um,
            size.h_um,
            *rotation_mdeg,
        )),
        ResolvedShape::RoundRect {
            center,
            size,
            radius_um,
            rotation_mdeg,
        } => {
            let inner_w = (size.w_um - 2 * radius_um).max(0);
            let inner_h = (size.h_um - 2 * radius_um).max(0);
            Shape::roundrect(
                rect_corners(
                    d2(center.x_um, center.y_um),
                    inner_w,
                    inner_h,
                    *rotation_mdeg,
                ),
                *radius_um,
            )
        }
        ResolvedShape::Oval {
            center,
            size,
            rotation_mdeg,
        } => {
            let (w, h) = (size.w_um, size.h_um);
            let cap = w.min(h);
            let (al, bl) = if w >= h {
                ((-(w - h), 0), (w - h, 0))
            } else {
                ((0, -(h - w)), (0, h - w))
            };
            let a = crate::transform::rotate(*rotation_mdeg, al.0, al.1);
            let b = crate::transform::rotate(*rotation_mdeg, bl.0, bl.1);
            let c = d2(center.x_um, center.y_um);
            Shape::capsule(
                Point::new(c.x_um + a.x_um, c.y_um + a.y_um),
                Point::new(c.x_um + b.x_um, c.y_um + b.y_um),
                cap,
            )
        }
        ResolvedShape::Polygon { rings } => {
            let rings = rings
                .iter()
                .map(|r| r.iter().map(|p| d2(p.x_um, p.y_um)).collect())
                .collect();
            Shape::polygon(rings)
        }
    }
}

fn aperture_shape(ap: &ResolvedAperture) -> Shape {
    doubled_shape(&ap.shape)
}

/// A pad's logical pin and net, resolved through the package binding.
#[derive(Debug, Clone)]
pub struct PadBinding {
    pub pin_number: Option<String>,
    pub net_id: Option<String>,
}

/// Map each placed pad number to its logical pin and net (if any).
fn build_pad_net_map(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> HashMap<(String, String), PadBinding> {
    let mut map = HashMap::new();
    for part in &snapshot.circuit.parts {
        let Some(part_type) = assets.resolve_part_type(&part.part_type) else {
            continue;
        };
        let Some(variant) = find_package_variant(&part_type, &part.package_variant_id) else {
            continue;
        };
        for entry in &variant.pin_pad_map {
            let net_id = snapshot
                .circuit
                .nets
                .iter()
                .find(|n| {
                    n.pins
                        .iter()
                        .any(|p| p.part_id == part.id && p.pin_number == entry.pin_number)
                })
                .map(|n| n.id.clone());
            for pad_number in &entry.pad_numbers {
                map.insert(
                    (part.id.clone(), pad_number.clone()),
                    PadBinding {
                        pin_number: Some(entry.pin_number.clone()),
                        net_id: net_id.clone(),
                    },
                );
            }
        }
    }
    map
}

/// Resolve the conductive copper objects for one placed pad.
fn build_pad_object(pad: &ResolvedPad, object_ref: &str, net_id: Option<&str>) -> ConductiveObject {
    let mut layers = Vec::new();
    for ap in &pad.copper {
        layers.push(LayerCopper {
            layer: ap.layer.clone(),
            shapes: vec![aperture_shape(ap)],
            bounds: ap.bounds,
        });
    }
    let mut bounds = Bounds::empty();
    for l in &layers {
        bounds = bounds.union(&l.bounds);
    }
    ConductiveObject {
        object_ref: object_ref.to_string(),
        kind: CopperKind::Pad,
        net_id: net_id.map(str::to_string),
        conductive: !pad.copper.is_empty(),
        layers,
        bounds,
    }
}

fn drill_info(pad: &ResolvedPad, object_ref: &str) -> Option<DrillInfo> {
    let d = pad.drill.as_ref()?;
    let (center, diameter, slot, bounds) = match &d.kind {
        ResolvedDrillKind::Round {
            center,
            diameter_um,
        } => (*center, Some(*diameter_um), None, d.bounds),
        ResolvedDrillKind::Slot {
            center,
            length_um,
            width_um,
            rotation_mdeg,
            ..
        } => (
            *center,
            None,
            Some((*length_um, *width_um, *rotation_mdeg)),
            d.bounds,
        ),
    };
    Some(DrillInfo {
        object_ref: object_ref.to_string(),
        plated: d.plated,
        center: d2(center.x_um, center.y_um),
        diameter_um: diameter,
        slot,
        bounds,
    })
}

/// Build the complete resolved board model from a snapshot and catalog.
pub fn build_model(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> Result<BoardModel, String> {
    let stackup = snapshot.board.stackup.layer_names();
    let pad_nets = build_pad_net_map(snapshot, assets);

    let mut copper: Vec<ConductiveObject> = Vec::new();
    let mut drills: Vec<DrillInfo> = Vec::new();
    let mut pads: Vec<PadEndpoint> = Vec::new();
    let mut mask_openings: Vec<MaskOpening> = Vec::new();
    let mut silk_graphics: Vec<SilkGraphic> = Vec::new();
    let mut placements: Vec<PlacementBody> = Vec::new();

    // Placed footprints.
    for placement in &snapshot.board.placements {
        let Some(part) = find_part(snapshot, &placement.part_id) else {
            continue;
        };
        let footprint = resolve_part_footprint(part, assets).map_err(|e| e.message)?;
        let resolved = resolve_footprint(&footprint, &placement.part_id, placement, &stackup)
            .map_err(|e| e.message)?;
        build_placement(
            &resolved,
            placement,
            &pad_nets,
            &mut copper,
            &mut drills,
            &mut pads,
            &mut mask_openings,
            &mut silk_graphics,
            &mut placements,
        );
    }

    // Traces.
    let mut traces = Vec::new();
    for trace in &snapshot.board.copper.traces {
        let resolved = resolve_trace(trace);
        let layers = vec![LayerCopper {
            layer: resolved.layer.clone(),
            shapes: resolved.primitives.clone(),
            bounds: resolved.bounds,
        }];
        copper.push(ConductiveObject {
            object_ref: resolved.id.clone(),
            kind: CopperKind::Trace,
            net_id: Some(resolved.net_id.clone()),
            conductive: true,
            layers,
            bounds: resolved.bounds,
        });
        traces.push(resolved);
    }

    // Vias.
    let mut vias = Vec::new();
    for via in &snapshot.board.copper.vias {
        let resolved = resolve_via(via, &stackup);
        let layers: Vec<LayerCopper> = resolved
            .span
            .iter()
            .map(|layer| LayerCopper {
                layer: layer.clone(),
                shapes: vec![Shape::disk(resolved.position, resolved.diameter_um)],
                bounds: resolved.bounds,
            })
            .collect();
        copper.push(ConductiveObject {
            object_ref: resolved.id.clone(),
            kind: CopperKind::Via,
            net_id: Some(resolved.net_id.clone()),
            conductive: true,
            layers,
            bounds: resolved.bounds,
        });
        drills.push(DrillInfo {
            object_ref: resolved.id.clone(),
            plated: true,
            center: resolved.position,
            diameter_um: Some(resolved.drill_um),
            slot: None,
            bounds: resolved.bounds,
        });
        vias.push(resolved);
    }

    // Regions.
    let mut regions = Vec::new();
    for region in &snapshot.board.copper.regions {
        let resolved = resolve_region(region);
        let layers = vec![LayerCopper {
            layer: resolved.layer.clone(),
            shapes: vec![Shape::polygon(resolved.rings.clone())],
            bounds: resolved.bounds,
        }];
        copper.push(ConductiveObject {
            object_ref: resolved.id.clone(),
            kind: CopperKind::Region,
            net_id: Some(resolved.net_id.clone()),
            conductive: true,
            layers,
            bounds: resolved.bounds,
        });
        regions.push(resolved);
    }

    // Zone intents (non-conductive).
    let zone_intents = snapshot
        .board
        .copper
        .zone_intents
        .iter()
        .map(resolve_zone_intent)
        .collect::<Vec<_>>();

    // Outline rings.
    let mut outline_rings = Vec::new();
    let mut cutout_rings = Vec::new();
    let mut outline_bounds = Bounds::empty();
    for contour in &snapshot.board.outline.contours {
        let pts = flatten_contour(contour)
            .into_iter()
            .map(|p| d2(p.x_um, p.y_um))
            .collect::<Vec<_>>();
        for p in &pts {
            outline_bounds =
                outline_bounds.union(&Bounds::from_point(Point::new(p.x_um / 2, p.y_um / 2)));
        }
        if contour.kind == "outer" {
            outline_rings.push(pts);
        } else {
            cutout_rings.push(pts);
        }
    }

    Ok(BoardModel {
        project_id: snapshot.id.clone(),
        revision: snapshot.revision,
        stackup,
        copper,
        drills,
        pads,
        traces,
        vias,
        regions,
        zone_intents,
        mask_openings,
        silk_graphics,
        placements,
        net_classes: snapshot.circuit.net_classes.clone(),
        outline_bounds,
        outline_rings,
        cutout_rings,
    })
}

#[allow(clippy::too_many_arguments)]
fn build_placement(
    resolved: &ResolvedFootprint,
    placement: &okpcb_contracts::wire::Placement,
    pad_nets: &HashMap<(String, String), PadBinding>,
    copper: &mut Vec<ConductiveObject>,
    drills: &mut Vec<DrillInfo>,
    pads: &mut Vec<PadEndpoint>,
    mask_openings: &mut Vec<MaskOpening>,
    silk_graphics: &mut Vec<SilkGraphic>,
    placements: &mut Vec<PlacementBody>,
) {
    let part_id = &resolved.part_id;

    for pad in &resolved.pads {
        let object_ref = pad_object_ref(part_id, &pad.number);
        let binding = pad_nets.get(&(part_id.clone(), pad.number.clone()));
        let net_id = binding.and_then(|b| b.net_id.clone());
        let pin_number = binding.and_then(|b| b.pin_number.clone());

        copper.push(build_pad_object(pad, &object_ref, net_id.as_deref()));
        if let Some(d) = drill_info(pad, &object_ref) {
            drills.push(d);
        }
        pads.push(PadEndpoint {
            object_ref,
            part_id: part_id.clone(),
            pad_number: pad.number.clone(),
            pin_number,
            net_id,
            center: d2(pad.center.x_um, pad.center.y_um),
            kind: pad.kind.clone(),
        });

        for ap in &pad.mask {
            mask_openings.push(MaskOpening {
                object_ref: pad_object_ref(part_id, &pad.number),
                layer: ap.layer.clone(),
                shape: aperture_shape(ap),
                bounds: ap.bounds,
            });
        }
    }

    for g in &resolved.graphics {
        if (g.layer().starts_with("F.SilkS") || g.layer().starts_with("B.SilkS"))
            && let Some(silk) = silk_shape(g)
        {
            silk_graphics.push(silk);
        }
    }

    let mut body_bounds = resolved.body_bounds;
    let courtyard = resolved.courtyard.as_ref().map(|c| {
        body_bounds = body_bounds.union(&c.bounds);
        (c.layer.clone(), c.rings.clone(), c.bounds)
    });
    let mut graphics = Vec::new();
    for g in &resolved.graphics {
        graphics.push((g.id().to_string(), g.layer().to_string(), g.bounds()));
    }

    placements.push(PlacementBody {
        part_id: part_id.clone(),
        side: placement.side.clone(),
        bounds: body_bounds,
        courtyard,
        graphics,
    });
}

fn silk_shape(g: &ResolvedGraphic) -> Option<SilkGraphic> {
    let object_ref = format!("{}:{}", g.id(), g.layer());
    let (shape, width) = match g {
        ResolvedGraphic::Line {
            from, to, width_um, ..
        } => (
            Shape::capsule(d2(from.x_um, from.y_um), d2(to.x_um, to.y_um), *width_um),
            Some(*width_um),
        ),
        ResolvedGraphic::Arc {
            from, to, width_um, ..
        } => (
            Shape::capsule(d2(from.x_um, from.y_um), d2(to.x_um, to.y_um), *width_um),
            Some(*width_um),
        ),
        ResolvedGraphic::Polygon { rings, .. } => {
            let r = rings
                .iter()
                .map(|ring| ring.iter().map(|p| d2(p.x_um, p.y_um)).collect())
                .collect();
            (Shape::polygon(r), None)
        }
        ResolvedGraphic::Rect {
            center,
            size,
            rotation_mdeg,
            ..
        } => (
            Shape::rect(rect_corners(
                d2(center.x_um, center.y_um),
                size.w_um,
                size.h_um,
                *rotation_mdeg,
            )),
            None,
        ),
        ResolvedGraphic::Circle {
            center, radius_um, ..
        } => (
            Shape::disk(d2(center.x_um, center.y_um), 2 * radius_um),
            None,
        ),
        ResolvedGraphic::Text { .. } => return None,
    };
    let bounds = shape_bounds(&shape);
    Some(SilkGraphic {
        object_ref,
        layer: g.layer().to_string(),
        shape,
        width_um: width,
        bounds,
    })
}

fn shape_bounds(shape: &Shape) -> Bounds {
    match &shape.body {
        crate::geometry::shape2d::Body::Point(c) => {
            Bounds::from_point(Point::new(c.x_um / 2, c.y_um / 2))
        }
        crate::geometry::shape2d::Body::Segment(s) => {
            Bounds::from_point(Point::new(s.a.x_um / 2, s.a.y_um / 2))
                .union(&Bounds::from_point(Point::new(s.b.x_um / 2, s.b.y_um / 2)))
        }
        crate::geometry::shape2d::Body::Polygon(rings) => {
            let mut b = Bounds::empty();
            for ring in rings {
                for p in ring {
                    b = b.union(&Bounds::from_point(Point::new(p.x_um / 2, p.y_um / 2)));
                }
            }
            b
        }
    }
}

/// Convenience: the net id of a net by id (used by callers).
pub fn net_exists(snapshot: &ProjectSnapshot, net_id: &str) -> bool {
    find_net(snapshot, net_id).is_some()
}
