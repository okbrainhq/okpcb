//! Footprint geometry resolver (plan §5).
//!
//! Resolves a placed footprint into per-layer apertures, drills, graphics, and
//! courtyard using the frozen two-stage Q32 placement transform. Pure and
//! deterministic; no I/O.

use okpcb_contracts::wire::{
    ArcDirection, Drill, Footprint, Graphic, HorizontalJustify, Pad, PadCopper, PadShape,
    Placement, PointUm, VerticalJustify,
};

use crate::footprint::resolved::{
    ResolvedAperture, ResolvedCourtyard, ResolvedDrill, ResolvedDrillKind, ResolvedFootprint,
    ResolvedGraphic, ResolvedPad,
};
use crate::geometry::ResolvedShape;
use crate::layer::{Side, expand_pth_span, resolve_layer};
use crate::transform::{
    ArcDirection as CoreArcDirection, resolve_arc_direction, resolve_orientation, rotate,
    transform_point, transform_ring,
};
use crate::units::{Bounds, Point, Size};

/// A structured footprint-resolution failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveError {
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

fn err(code: &'static str, path: &str, message: impl Into<String>) -> ResolveError {
    ResolveError {
        code,
        path: path.to_string(),
        message: message.into(),
    }
}

fn point(p: &PointUm) -> Point {
    Point::new(p.x_um, p.y_um)
}

fn side_of(placement: &Placement) -> Result<Side, ResolveError> {
    Side::parse(&placement.side)
        .ok_or_else(|| err("RESOLVE_INVALID_SIDE", "/side", "unknown placement side"))
}

fn orientation(rotation: i64, side: Side, local: i64) -> i64 {
    resolve_orientation(rotation, side, local)
}

/// Two-stage transform of a pad-local point (relative to the pad origin) into
/// board coordinates.
fn pad_local_to_world(
    pad: &Pad,
    position: Point,
    rotation: i64,
    side: Side,
    origin: Point,
    local: Point,
) -> Point {
    // Stage 1: footprint_point = pad.at + rotate(pad.rotation, local).
    let r = rotate(pad.rotation_mdeg, local.x_um, local.y_um);
    let fp = Point::new(pad.at.x_um + r.x_um, pad.at.y_um + r.y_um);
    // Stage 2: placement transform.
    transform_point(position, rotation, side, origin, fp)
}

/// Resolve the effective (possibly overridden) pad shape for a physical layer.
fn shape_for_layer<'a>(
    base: &'a PadShape,
    overrides: &'a [(String, PadShape)],
    layer: &str,
) -> &'a PadShape {
    overrides
        .iter()
        .find(|(l, _)| l == layer)
        .map(|(_, s)| s)
        .unwrap_or(base)
}

/// Apply mask/paste expansion in the shape's local frame. Returns `None` when
/// the aperture has no positive-area geometry remaining.
fn expand(shape: &PadShape, e: i64) -> Option<PadShape> {
    if e == 0 {
        return Some(shape.clone());
    }
    match shape {
        PadShape::Circle { diameter_um } => {
            let d = diameter_um + 2 * e;
            (d > 0).then_some(PadShape::Circle { diameter_um: d })
        }
        PadShape::Rect { size } => {
            let w = size.w_um + 2 * e;
            let h = size.h_um + 2 * e;
            (w > 0 && h > 0).then_some(PadShape::Rect {
                size: okpcb_contracts::wire::SizeUm { w_um: w, h_um: h },
            })
        }
        PadShape::RoundRect { size, radius_um } => {
            let w = size.w_um + 2 * e;
            let h = size.h_um + 2 * e;
            let r = (radius_um + e).max(0);
            (w > 0 && h > 0 && r >= 0).then_some(PadShape::RoundRect {
                size: okpcb_contracts::wire::SizeUm { w_um: w, h_um: h },
                radius_um: r,
            })
        }
        PadShape::Oval { size } => {
            let w = size.w_um + 2 * e;
            let h = size.h_um + 2 * e;
            (w > 0 && h > 0).then_some(PadShape::Oval {
                size: okpcb_contracts::wire::SizeUm { w_um: w, h_um: h },
            })
        }
        // Polygon offsetting is deferred; non-zero expansion keeps the polygon
        // shape and expands its bounds only.
        PadShape::Polygon { rings } => Some(PadShape::Polygon {
            rings: rings.clone(),
        }),
    }
}

/// Transform a pad shape into board coordinates.
#[allow(clippy::too_many_arguments)]
fn transform_shape(
    shape: &PadShape,
    center: Point,
    orient: i64,
    pad: &Pad,
    position: Point,
    rotation: i64,
    side: Side,
    origin: Point,
) -> ResolvedShape {
    match shape {
        PadShape::Circle { diameter_um } => ResolvedShape::Circle {
            center,
            diameter_um: *diameter_um,
        },
        PadShape::Rect { size } => ResolvedShape::Rect {
            center,
            size: Size::new(size.w_um, size.h_um),
            rotation_mdeg: orient,
        },
        PadShape::RoundRect { size, radius_um } => ResolvedShape::RoundRect {
            center,
            size: Size::new(size.w_um, size.h_um),
            radius_um: *radius_um,
            rotation_mdeg: orient,
        },
        PadShape::Oval { size } => ResolvedShape::Oval {
            center,
            size: Size::new(size.w_um, size.h_um),
            rotation_mdeg: orient,
        },
        PadShape::Polygon { rings } => {
            let mut world_rings: Vec<Vec<Point>> = Vec::with_capacity(rings.len());
            for ring in rings {
                let mut world: Vec<Point> = ring
                    .iter()
                    .map(|v| pad_local_to_world(pad, position, rotation, side, origin, point(v)))
                    .collect();
                // Mirroring a back placement reverses winding; rewind canonically.
                let ccw = crate::geometry::is_ccw(&world);
                let is_outer = world_rings.is_empty();
                if (is_outer && !ccw) || (!is_outer && ccw) {
                    world.reverse();
                }
                world_rings.push(world);
            }
            ResolvedShape::Polygon { rings: world_rings }
        }
    }
}

/// Build a resolved aperture for one physical layer.
#[allow(clippy::too_many_arguments)]
fn aperture(
    pad: &Pad,
    layer: &str,
    expansion: i64,
    center: Point,
    orient: i64,
    position: Point,
    rotation: i64,
    side: Side,
    origin: Point,
    overrides: &[(String, PadShape)],
) -> Option<ResolvedAperture> {
    let base = shape_for_layer(&pad.shape, overrides, layer);
    let expanded = expand(base, expansion)?;
    let shape = transform_shape(
        &expanded, center, orient, pad, position, rotation, side, origin,
    );
    let bounds = shape.bounds();
    Some(ResolvedAperture {
        layer: layer.to_string(),
        shape,
        bounds,
    })
}

fn resolve_drill(
    pad: &Pad,
    plated: bool,
    position: Point,
    rotation: i64,
    side: Side,
    origin: Point,
) -> Option<ResolvedDrill> {
    let drill = pad.drill.as_ref()?;
    let off = match drill {
        Drill::Round { offset, .. } => point(offset),
        Drill::Slot { offset, .. } => point(offset),
    };
    let center_fp = {
        let r = rotate(pad.rotation_mdeg, off.x_um, off.y_um);
        Point::new(pad.at.x_um + r.x_um, pad.at.y_um + r.y_um)
    };
    let center = transform_point(position, rotation, side, origin, center_fp);

    let (kind, bounds) = match drill {
        Drill::Round { diameter_um, .. } => {
            let half = (diameter_um + 1) / 2;
            (
                ResolvedDrillKind::Round {
                    center,
                    diameter_um: *diameter_um,
                },
                Bounds::centered(center, half, half),
            )
        }
        Drill::Slot {
            length_um,
            width_um,
            rotation_mdeg,
            ..
        } => {
            let local_slot_angle = pad.rotation_mdeg + rotation_mdeg;
            let slot_orient = orientation(rotation, side, local_slot_angle);
            let half_cl = (length_um - width_um) / 2;
            let radius_ceil = (width_um + 1) / 2;
            let from_local = rotate(local_slot_angle, -half_cl, 0);
            let to_local = rotate(local_slot_angle, half_cl, 0);
            let from = {
                let r = rotate(pad.rotation_mdeg, from_local.x_um, from_local.y_um);
                let fp = Point::new(center_fp.x_um + r.x_um, center_fp.y_um + r.y_um);
                transform_point(position, rotation, side, origin, fp)
            };
            let to = {
                let r = rotate(pad.rotation_mdeg, to_local.x_um, to_local.y_um);
                let fp = Point::new(center_fp.x_um + r.x_um, center_fp.y_um + r.y_um);
                transform_point(position, rotation, side, origin, fp)
            };
            let b = Bounds::from_point(from)
                .union(&Bounds::from_point(to))
                .expand(radius_ceil);
            (
                ResolvedDrillKind::Slot {
                    center,
                    length_um: *length_um,
                    width_um: *width_um,
                    rotation_mdeg: slot_orient,
                    centerline_from: from,
                    centerline_to: to,
                },
                b,
            )
        }
    };

    Some(ResolvedDrill {
        plated,
        kind,
        bounds,
    })
}

/// Resolve a footprint graphic into board coordinates.
fn resolve_graphic(
    g: &Graphic,
    position: Point,
    rotation: i64,
    side: Side,
    origin: Point,
) -> ResolvedGraphic {
    match g {
        Graphic::Line {
            id,
            layer,
            from,
            to,
            width_um,
        } => ResolvedGraphic::Line {
            id: id.clone(),
            layer: layer.clone(),
            from: transform_point(position, rotation, side, origin, point(from)),
            to: transform_point(position, rotation, side, origin, point(to)),
            width_um: *width_um,
        },
        Graphic::Arc {
            id,
            layer,
            from,
            to,
            center,
            direction,
            width_um,
        } => {
            let dir = match direction {
                ArcDirection::Cw => CoreArcDirection::Clockwise,
                ArcDirection::Ccw => CoreArcDirection::CounterClockwise,
            };
            ResolvedGraphic::Arc {
                id: id.clone(),
                layer: layer.clone(),
                from: transform_point(position, rotation, side, origin, point(from)),
                to: transform_point(position, rotation, side, origin, point(to)),
                center: transform_point(position, rotation, side, origin, point(center)),
                direction: resolve_arc_direction(side, dir),
                width_um: *width_um,
            }
        }
        Graphic::Polygon {
            id,
            layer,
            rings,
            filled,
            width_um,
        } => {
            let mut world_rings: Vec<Vec<Point>> = Vec::with_capacity(rings.len());
            for (i, ring) in rings.iter().enumerate() {
                let mut world = transform_ring(
                    position,
                    rotation,
                    side,
                    origin,
                    &ring.iter().map(point).collect::<Vec<_>>(),
                );
                let ccw = crate::geometry::is_ccw(&world);
                if (i == 0 && !ccw) || (i != 0 && ccw) {
                    world.reverse();
                }
                world_rings.push(world);
            }
            ResolvedGraphic::Polygon {
                id: id.clone(),
                layer: layer.clone(),
                rings: world_rings,
                filled: *filled,
                width_um: *width_um,
            }
        }
        Graphic::Rect {
            id,
            layer,
            center,
            size,
            rotation_mdeg,
            filled,
            width_um,
        } => ResolvedGraphic::Rect {
            id: id.clone(),
            layer: layer.clone(),
            center: transform_point(position, rotation, side, origin, point(center)),
            size: Size::new(size.w_um, size.h_um),
            rotation_mdeg: orientation(rotation, side, *rotation_mdeg),
            filled: *filled,
            width_um: *width_um,
        },
        Graphic::Circle {
            id,
            layer,
            center,
            radius_um,
            filled,
            width_um,
        } => ResolvedGraphic::Circle {
            id: id.clone(),
            layer: layer.clone(),
            center: transform_point(position, rotation, side, origin, point(center)),
            radius_um: *radius_um,
            filled: *filled,
            width_um: *width_um,
        },
        Graphic::Text {
            id,
            layer,
            at,
            text,
            font_size,
            stroke_width_um,
            rotation_mdeg,
            mirrored,
            horizontal_justify,
            vertical_justify,
        } => ResolvedGraphic::Text {
            id: id.clone(),
            layer: layer.clone(),
            at: transform_point(position, rotation, side, origin, point(at)),
            text: text.clone(),
            font_size: Size::new(font_size.w_um, font_size.h_um),
            stroke_width_um: *stroke_width_um,
            rotation_mdeg: orientation(rotation, side, *rotation_mdeg),
            mirrored: *mirrored ^ (side == Side::Back),
            horizontal_justify: match horizontal_justify {
                HorizontalJustify::Left => "left".to_string(),
                HorizontalJustify::Center => "center".to_string(),
                HorizontalJustify::Right => "right".to_string(),
            },
            vertical_justify: match vertical_justify {
                VerticalJustify::Bottom => "bottom".to_string(),
                VerticalJustify::Middle => "middle".to_string(),
                VerticalJustify::Top => "top".to_string(),
            },
        },
    }
}

/// Resolve a placed footprint.
pub fn resolve_footprint(
    fp: &Footprint,
    part_id: &str,
    placement: &Placement,
    stackup: &[String],
) -> Result<ResolvedFootprint, ResolveError> {
    let side = side_of(placement)?;
    let position = point(&placement.position);
    let rotation = placement.rotation_mdeg;
    let origin = point(&fp.origin);

    let mut pads = Vec::with_capacity(fp.pads.len());
    for pad in &fp.pads {
        let center = transform_point(position, rotation, side, origin, point(&pad.at));
        let orient = orientation(rotation, side, pad.rotation_mdeg);

        // Resolve layer-shape overrides to physical layers, rejecting collisions.
        let mut overrides: Vec<(String, PadShape)> = Vec::new();
        for ov in &pad.layer_shape_overrides {
            let physical = resolve_layer(&ov.layer, side);
            if overrides.iter().any(|(l, _)| *l == physical) {
                return Err(err(
                    "RESOLVE_OVERRIDE_COLLISION",
                    "/layer_shape_overrides",
                    format!("two overrides resolve to `{physical}`"),
                ));
            }
            overrides.push((physical, ov.shape.clone()));
        }

        // Copper apertures.
        let mut copper = Vec::new();
        let copper_layers: Vec<String> = match &pad.copper {
            Some(PadCopper::Surface { layer }) => vec![resolve_layer(layer, side)],
            Some(PadCopper::Span {
                from_layer,
                to_layer,
            }) => expand_pth_span(from_layer, to_layer, stackup),
            None => Vec::new(),
        };
        for layer in &copper_layers {
            if let Some(ap) = aperture(
                pad, layer, 0, center, orient, position, rotation, side, origin, &overrides,
            ) {
                copper.push(ap);
            }
        }

        // Mask apertures.
        let mut mask = Vec::new();
        for layer in &pad.mask_layers {
            let physical = resolve_layer(layer, side);
            if let Some(ap) = aperture(
                pad,
                &physical,
                pad.mask_expansion_um,
                center,
                orient,
                position,
                rotation,
                side,
                origin,
                &overrides,
            ) {
                mask.push(ap);
            }
        }

        // Paste apertures.
        let mut paste = Vec::new();
        for layer in &pad.paste_layers {
            let physical = resolve_layer(layer, side);
            if let Some(ap) = aperture(
                pad,
                &physical,
                pad.paste_expansion_um,
                center,
                orient,
                position,
                rotation,
                side,
                origin,
                &overrides,
            ) {
                paste.push(ap);
            }
        }

        let plated = pad.kind == "pth";
        let drill = resolve_drill(pad, plated, position, rotation, side, origin);

        let copper_bounds = copper
            .iter()
            .map(|a| a.bounds)
            .fold(Bounds::empty(), |acc, b| acc.union(&b));
        let copper_bounds = if copper.is_empty() {
            None
        } else {
            Some(copper_bounds)
        };

        let mut overall = Bounds::empty();
        for a in copper.iter().chain(mask.iter()).chain(paste.iter()) {
            overall = overall.union(&a.bounds);
        }
        if let Some(d) = &drill {
            overall = overall.union(&d.bounds);
        }

        pads.push(ResolvedPad {
            number: pad.number.clone(),
            kind: pad.kind.clone(),
            center,
            orientation_mdeg: orient,
            copper,
            mask,
            paste,
            drill,
            zone_connect: pad.zone_connect.clone(),
            thermal: pad.thermal.clone(),
            copper_bounds,
            overall_bounds: overall,
        });
    }

    let graphics: Vec<ResolvedGraphic> = fp
        .graphics
        .iter()
        .map(|g| resolve_graphic(g, position, rotation, side, origin))
        .collect();
    let mut graphics = graphics;
    graphics.sort_by(|a, b| a.id().cmp(b.id()));

    let courtyard = fp.courtyard.as_ref().map(|c| {
        let mut rings = Vec::with_capacity(c.rings.len());
        for (i, ring) in c.rings.iter().enumerate() {
            let mut world = transform_ring(
                position,
                rotation,
                side,
                origin,
                &ring.iter().map(point).collect::<Vec<_>>(),
            );
            let ccw = crate::geometry::is_ccw(&world);
            if (i == 0 && !ccw) || (i != 0 && ccw) {
                world.reverse();
            }
            rings.push(world);
        }
        let bounds = crate::geometry::polygon_bounds(&rings);
        ResolvedCourtyard {
            layer: if side == Side::Front {
                "F.CrtYd".to_string()
            } else {
                "B.CrtYd".to_string()
            },
            rings,
            bounds,
        }
    });

    let body_bounds = pads
        .iter()
        .map(|p| p.overall_bounds)
        .chain(graphics.iter().map(|g| g.bounds()))
        .fold(Bounds::empty(), |acc, b| acc.union(&b));

    let render_bounds = match &courtyard {
        Some(c) => body_bounds.union(&c.bounds),
        None => body_bounds,
    };

    Ok(ResolvedFootprint {
        part_id: part_id.to_string(),
        footprint_id: fp.id.clone(),
        pads: {
            let mut pads = pads;
            pads.sort_by(|a, b| a.number.cmp(&b.number));
            pads
        },
        graphics,
        courtyard,
        body_bounds,
        render_bounds,
    })
}
