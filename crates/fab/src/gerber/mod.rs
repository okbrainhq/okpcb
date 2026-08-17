//! Gerber layer lowering and ZIP orchestration (plan §8).

pub mod aperture;
pub mod emit;
pub mod font;
pub mod layers;

use std::collections::HashMap;

use okpcb_contracts::wire::{ArcDirection, ConductiveRegion, LineOrArcSegment};
use okpcb_core::angle::normalize_angle_mdeg;
use okpcb_core::geometry::ResolvedShape;
use okpcb_core::transform;
use okpcb_core::units::Point;

use crate::archive::{ZipMember, build_zip};
use crate::error::FabError;
use crate::gerber::aperture::{AperFunction, Aperture, ShapeSpec, canonical_ring};
use crate::gerber::emit::{Arc, FileHeader, Flash, Line, Object, Region, serialize_file};
use crate::gerber::font::{GRID_H, GRID_W, glyph};
use crate::gerber::layers::{Inclusion, layer_table, member_name, stem};
use crate::manifest::ArtifactManifest;
use crate::profile::JlcpcbV1;
use crate::snapshot::{AperturePurpose, FabExportInput};

fn to_fab(p: Point, origin: Point) -> Point {
    JlcpcbV1::board_to_fab(p, origin)
}

fn circle(func: AperFunction, diameter_um: i64) -> Aperture {
    Aperture {
        function: func,
        spec: ShapeSpec::Circle { diameter_um },
    }
}

/// Lower a resolved shape into an aperture plus flash transform (rotation, mirror).
fn aperture_from_shape(
    shape: &ResolvedShape,
    func: AperFunction,
    center: Point,
) -> (Aperture, i64, bool) {
    match shape {
        ResolvedShape::Circle { diameter_um, .. } => (circle(func, *diameter_um), 0, false),
        ResolvedShape::Rect {
            size,
            rotation_mdeg,
            ..
        } => (
            Aperture {
                function: func,
                spec: ShapeSpec::Rect {
                    w_um: size.w_um,
                    h_um: size.h_um,
                },
            },
            normalize_angle_mdeg(*rotation_mdeg),
            false,
        ),
        ResolvedShape::Oval {
            size,
            rotation_mdeg,
            ..
        } => (
            Aperture {
                function: func,
                spec: ShapeSpec::Oval {
                    w_um: size.w_um,
                    h_um: size.h_um,
                },
            },
            normalize_angle_mdeg(*rotation_mdeg),
            false,
        ),
        ResolvedShape::RoundRect {
            size,
            radius_um,
            rotation_mdeg,
            ..
        } => (
            Aperture {
                function: func,
                spec: ShapeSpec::RoundRect {
                    w_um: size.w_um,
                    h_um: size.h_um,
                    radius_um: *radius_um,
                },
            },
            normalize_angle_mdeg(*rotation_mdeg),
            false,
        ),
        ResolvedShape::Polygon { rings } => {
            let canon: Vec<Vec<(i64, i64)>> =
                rings.iter().map(|r| canonical_ring(r, center)).collect();
            (
                Aperture {
                    function: func,
                    spec: ShapeSpec::Polygon { rings: canon },
                },
                0,
                false,
            )
        }
    }
}

/// Whether a point lies inside-or-on a ring (integer ray casting).
fn point_in_ring(p: Point, ring: &[Point]) -> bool {
    let n = ring.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let pi = ring[i];
        let pj = ring[j];
        if (pi.y_um > p.y_um) != (pj.y_um > p.y_um) {
            let x_int = (pj.x_um as i128 - pi.x_um as i128) * (p.y_um as i128 - pi.y_um as i128)
                / (pj.y_um as i128 - pi.y_um as i128)
                + pi.x_um as i128;
            if (p.x_um as i128) < x_int {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

fn region_depth(region: &ConductiveRegion, all: &[&ConductiveRegion]) -> usize {
    let Some(first) = region.rings.first().and_then(|r| r.first()) else {
        return 0;
    };
    let p = Point::new(first.x_um, first.y_um);
    all.iter()
        .filter(|other| other.id != region.id)
        .filter(|other| {
            other
                .rings
                .first()
                .map(|outer| {
                    let ring: Vec<Point> =
                        outer.iter().map(|q| Point::new(q.x_um, q.y_um)).collect();
                    point_in_ring(p, &ring)
                })
                .unwrap_or(false)
        })
        .count()
}

/// Lower one conductive region into a dark-outer/clear-holes `Region` object.
fn lower_region(r: &ConductiveRegion, origin: Point) -> Object {
    let contours: Vec<(bool, Vec<Point>)> = r
        .rings
        .iter()
        .enumerate()
        .map(|(i, ring)| {
            let points: Vec<Point> = ring
                .iter()
                .map(|q| to_fab(Point::new(q.x_um, q.y_um), origin))
                .collect();
            (i == 0, points)
        })
        .collect();
    Object::Region(Region {
        contours,
        net: Some(r.net_id.clone()),
    })
}

/// Lower a trace into line/arc stroke objects.
fn lower_trace(trace: &okpcb_contracts::wire::Trace, origin: Point) -> Vec<Object> {
    let mut out = Vec::new();
    let mut current = to_fab(Point::new(trace.start.x_um, trace.start.y_um), origin);
    let aperture = circle(AperFunction::Conductor, trace.width_um);
    for seg in &trace.path {
        match seg {
            LineOrArcSegment::Line { to } => {
                let to = to_fab(Point::new(to.x_um, to.y_um), origin);
                out.push(Object::Line(Line {
                    aperture: aperture.clone(),
                    from: current,
                    to,
                    net: Some(trace.net_id.clone()),
                }));
                current = to;
            }
            LineOrArcSegment::Arc {
                to,
                center,
                direction,
            } => {
                let to_p = to_fab(Point::new(to.x_um, to.y_um), origin);
                let center_p = to_fab(Point::new(center.x_um, center.y_um), origin);
                let cw = *direction == ArcDirection::Cw;
                if current == to_p {
                    // Full circle: split at the antipode into two 180-degree arcs.
                    let antipode = Point::new(
                        2 * center_p.x_um - current.x_um,
                        2 * center_p.y_um - current.y_um,
                    );
                    out.push(Object::Arc(Arc {
                        aperture: aperture.clone(),
                        from: current,
                        to: antipode,
                        center: center_p,
                        cw,
                        net: Some(trace.net_id.clone()),
                    }));
                    out.push(Object::Arc(Arc {
                        aperture: aperture.clone(),
                        from: antipode,
                        to: current,
                        center: center_p,
                        cw,
                        net: Some(trace.net_id.clone()),
                    }));
                    current = to_p;
                } else {
                    out.push(Object::Arc(Arc {
                        aperture: aperture.clone(),
                        from: current,
                        to: to_p,
                        center: center_p,
                        cw,
                        net: Some(trace.net_id.clone()),
                    }));
                    current = to_p;
                }
            }
        }
    }
    out
}

/// Build the copper objects for one copper layer.
fn copper_objects(input: &FabExportInput, layer: &str) -> Vec<Object> {
    let mut out = Vec::new();

    // 1. Regions, depth-ascending.
    let regions: Vec<&ConductiveRegion> =
        input.regions.iter().filter(|r| r.layer == layer).collect();
    let mut indexed: Vec<(usize, &ConductiveRegion)> = regions
        .iter()
        .map(|r| (region_depth(r, &regions), *r))
        .collect();
    indexed.sort_by_key(|(d, r)| (*d, r.id.clone()));
    for (_, r) in indexed {
        out.push(lower_region(r, input.origin));
    }

    // 2. Traces.
    for trace in input.traces.iter().filter(|t| t.layer == layer) {
        out.extend(lower_trace(trace, input.origin));
    }

    // 3. Pad copper flashes.
    let refs = reference_map(input);
    for ap in input
        .apertures
        .iter()
        .filter(|a| a.layer == layer && a.purpose == AperturePurpose::Copper)
    {
        let func = if ap.pad_kind == "smd" {
            AperFunction::SmdPad
        } else {
            AperFunction::ComponentPad
        };
        let (aperture, rotation, mirror) = aperture_from_shape(&ap.shape, func, ap.center);
        let fab = to_fab(ap.center, input.origin);
        let reference = refs.get(&ap.part_id).cloned();
        let number = ap.pin_number.clone().unwrap_or_else(|| {
            if ap.no_connect {
                "N/C".to_string()
            } else {
                String::new()
            }
        });
        let pin = reference.map(|r| (r, number));
        out.push(Object::Flash(Flash {
            x_um: fab.x_um,
            y_um: fab.y_um,
            aperture,
            rotation_mdeg: rotation,
            mirror,
            net: ap.net_id.clone(),
            pin,
        }));
    }

    // 4. Via annulus flashes.
    for via in input
        .vias
        .iter()
        .filter(|v| v.span.iter().any(|l| l == layer))
    {
        let aperture = circle(AperFunction::ViaPad, via.diameter_um);
        let fab = to_fab(
            Point::new(via.position.x_um, via.position.y_um),
            input.origin,
        );
        out.push(Object::Flash(Flash {
            x_um: fab.x_um,
            y_um: fab.y_um,
            aperture,
            rotation_mdeg: 0,
            mirror: false,
            net: Some(via.net_id.clone()),
            pin: None,
        }));
    }

    out
}

fn reference_map(input: &FabExportInput) -> HashMap<String, String> {
    input
        .parts
        .iter()
        .map(|p| (p.part_id.clone(), p.reference.clone()))
        .collect()
}

/// Build opening objects for a mask or paste layer.
fn opening_objects(input: &FabExportInput, layer: &str, purpose: AperturePurpose) -> Vec<Object> {
    input
        .apertures
        .iter()
        .filter(|a| a.layer == layer && a.purpose == purpose)
        .map(|ap| {
            let (aperture, rotation, mirror) =
                aperture_from_shape(&ap.shape, AperFunction::Material, ap.center);
            let fab = to_fab(ap.center, input.origin);
            Object::Flash(Flash {
                x_um: fab.x_um,
                y_um: fab.y_um,
                aperture,
                rotation_mdeg: rotation,
                mirror,
                net: None,
                pin: None,
            })
        })
        .collect()
}

/// Build silk objects for a silk layer from resolved graphics.
fn silk_objects(input: &FabExportInput, layer: &str) -> Result<Vec<Object>, FabError> {
    let mut out = Vec::new();
    for g in input.graphics.iter().filter(|g| g.layer() == layer) {
        out.extend(lower_graphic(g, input.origin)?);
    }
    Ok(out)
}

/// Lower a resolved graphic into manufacturing objects.
fn lower_graphic(
    g: &okpcb_core::footprint::resolved::ResolvedGraphic,
    origin: Point,
) -> Result<Vec<Object>, FabError> {
    use okpcb_core::footprint::resolved::ResolvedGraphic;
    let mat = |d: i64| circle(AperFunction::Material, d);
    let mut out = Vec::new();
    match g {
        ResolvedGraphic::Line {
            from, to, width_um, ..
        } => {
            out.push(Object::Line(Line {
                aperture: mat(*width_um),
                from: to_fab(*from, origin),
                to: to_fab(*to, origin),
                net: None,
            }));
        }
        ResolvedGraphic::Arc {
            from,
            to,
            center,
            direction,
            width_um,
            ..
        } => {
            out.push(Object::Arc(Arc {
                aperture: mat(*width_um),
                from: to_fab(*from, origin),
                to: to_fab(*to, origin),
                center: to_fab(*center, origin),
                cw: *direction == transform::ArcDirection::Clockwise,
                net: None,
            }));
        }
        ResolvedGraphic::Polygon {
            rings,
            filled,
            width_um,
            ..
        } => {
            if *filled {
                let contours = rings
                    .iter()
                    .enumerate()
                    .map(|(i, r)| (i == 0, r.iter().map(|p| to_fab(*p, origin)).collect()))
                    .collect();
                out.push(Object::Region(Region {
                    contours,
                    net: None,
                }));
            } else {
                let w = width_um.unwrap_or(100);
                out.extend(polygon_strokes(rings, w, origin));
            }
        }
        ResolvedGraphic::Rect {
            center,
            size,
            rotation_mdeg,
            filled,
            width_um,
            ..
        } => {
            if *filled {
                out.push(Object::Flash(Flash {
                    x_um: (center.x_um - origin.x_um),
                    y_um: (center.y_um - origin.y_um),
                    aperture: Aperture {
                        function: AperFunction::Material,
                        spec: ShapeSpec::Rect {
                            w_um: size.w_um,
                            h_um: size.h_um,
                        },
                    },
                    rotation_mdeg: normalize_angle_mdeg(*rotation_mdeg),
                    mirror: false,
                    net: None,
                    pin: None,
                }));
            } else {
                let w = width_um.unwrap_or(100);
                out.extend(rect_strokes(*center, *size, *rotation_mdeg, w, origin));
            }
        }
        ResolvedGraphic::Circle {
            center,
            radius_um,
            filled,
            width_um,
            ..
        } => {
            if *filled {
                out.push(Object::Flash(Flash {
                    x_um: center.x_um - origin.x_um,
                    y_um: center.y_um - origin.y_um,
                    aperture: circle(AperFunction::Material, 2 * radius_um),
                    rotation_mdeg: 0,
                    mirror: false,
                    net: None,
                    pin: None,
                }));
            } else {
                let w = width_um.unwrap_or(100);
                out.extend(circle_strokes(*center, *radius_um, w, origin));
            }
        }
        ResolvedGraphic::Text {
            at,
            text,
            font_size,
            stroke_width_um,
            rotation_mdeg,
            mirrored,
            ..
        } => {
            out.extend(text_strokes(
                *at,
                text,
                font_size.w_um,
                font_size.h_um,
                *stroke_width_um,
                *rotation_mdeg,
                *mirrored,
                origin,
            )?);
        }
    }
    Ok(out)
}

fn polygon_strokes(rings: &[Vec<Point>], width: i64, origin: Point) -> Vec<Object> {
    let mut out = Vec::new();
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let a = ring[i];
            let b = ring[(i + 1) % n];
            out.push(Object::Line(Line {
                aperture: circle(AperFunction::Material, width),
                from: to_fab(a, origin),
                to: to_fab(b, origin),
                net: None,
            }));
        }
    }
    out
}

fn rect_strokes(
    center: Point,
    size: okpcb_core::units::Size,
    rotation: i64,
    width: i64,
    origin: Point,
) -> Vec<Object> {
    let corners = okpcb_core::geometry::shape2d::rect_corners(
        okpcb_core::geometry::shape2d::d2(center.x_um, center.y_um),
        size.w_um,
        size.h_um,
        rotation,
    );
    // Convert doubled corners back to um.
    let pts: Vec<Point> = corners
        .iter()
        .map(|c| Point::new(c.x_um / 2, c.y_um / 2))
        .collect();
    let mut out = Vec::new();
    for i in 0..4 {
        let a = pts[i];
        let b = pts[(i + 1) % 4];
        out.push(Object::Line(Line {
            aperture: circle(AperFunction::Material, width),
            from: to_fab(a, origin),
            to: to_fab(b, origin),
            net: None,
        }));
    }
    out
}

fn circle_strokes(center: Point, radius: i64, width: i64, origin: Point) -> Vec<Object> {
    let c = to_fab(center, origin);
    let top = Point::new(c.x_um, c.y_um + radius);
    let bottom = Point::new(c.x_um, c.y_um - radius);
    let aperture = circle(AperFunction::Material, width);
    // Two 180-degree arcs (CCW from top to bottom, then bottom to top).
    vec![
        Object::Arc(Arc {
            aperture: aperture.clone(),
            from: top,
            to: bottom,
            center: c,
            cw: false,
            net: None,
        }),
        Object::Arc(Arc {
            aperture,
            from: bottom,
            to: top,
            center: c,
            cw: false,
            net: None,
        }),
    ]
}

#[allow(clippy::too_many_arguments)]
fn text_strokes(
    at: Point,
    text: &str,
    w_um: i64,
    h_um: i64,
    stroke_width: i64,
    rotation: i64,
    mirrored: bool,
    origin: Point,
) -> Result<Vec<Object>, FabError> {
    let mut out = Vec::new();
    let scale = (h_um / GRID_H).max(1);
    let advance = (GRID_W + 1) * scale;
    let total_w = text.chars().count() as i64 * advance;

    let mut cursor_x = 0i64;
    for ch in text.chars() {
        let segs = glyph(ch)
            .ok_or_else(|| FabError::unsupported_text(&format!("`{ch}` (U+{:04X})", ch as u32)))?;
        for ((x1, y1), (x2, y2)) in segs {
            // Grid -> um, mirrored flag flips local x.
            let (lx1, ly1) = if mirrored {
                (GRID_W - x1, y1)
            } else {
                (x1, y1)
            };
            let (lx2, ly2) = if mirrored {
                (GRID_W - x2, y2)
            } else {
                (x2, y2)
            };
            let p1_local = Point::new(cursor_x + lx1 * scale, ly1 * scale);
            let p2_local = Point::new(cursor_x + lx2 * scale, ly2 * scale);
            let r1 = transform::rotate(rotation, p1_local.x_um, p1_local.y_um);
            let r2 = transform::rotate(rotation, p2_local.x_um, p2_local.y_um);
            let a = Point::new(at.x_um + r1.x_um, at.y_um + r1.y_um);
            let b = Point::new(at.x_um + r2.x_um, at.y_um + r2.y_um);
            out.push(Object::Line(Line {
                aperture: circle(AperFunction::Material, stroke_width),
                from: to_fab(a, origin),
                to: to_fab(b, origin),
                net: None,
            }));
        }
        cursor_x += advance;
    }
    let _ = w_um;
    let _ = total_w;
    Ok(out)
}

/// Build the profile objects from the normalized outline.
fn profile_objects(input: &FabExportInput) -> Vec<Object> {
    let aperture = circle(AperFunction::Profile, 0);
    let mut out = Vec::new();
    for contour in &input.outline.contours {
        let mut current = to_fab(
            Point::new(contour.start.x_um, contour.start.y_um),
            input.origin,
        );
        for seg in &contour.segments {
            match seg {
                LineOrArcSegment::Line { to } => {
                    let to = to_fab(Point::new(to.x_um, to.y_um), input.origin);
                    out.push(Object::Line(Line {
                        aperture: aperture.clone(),
                        from: current,
                        to,
                        net: None,
                    }));
                    current = to;
                }
                LineOrArcSegment::Arc {
                    to,
                    center,
                    direction,
                } => {
                    let to_p = to_fab(Point::new(to.x_um, to.y_um), input.origin);
                    let center_p = to_fab(Point::new(center.x_um, center.y_um), input.origin);
                    out.push(Object::Arc(Arc {
                        aperture: aperture.clone(),
                        from: current,
                        to: to_p,
                        center: center_p,
                        cw: *direction == ArcDirection::Cw,
                        net: None,
                    }));
                    current = to_p;
                }
            }
        }
    }
    out
}

/// Emit all Gerber members (name, text) in fixed semantic order.
pub fn emit_gerber_members(input: &FabExportInput) -> Result<Vec<(String, String)>, FabError> {
    let stem = stem(&input.project_id, input.revision);
    let same_coordinates = format!("{}-jlcpcb", stem);
    let version = env!("CARGO_PKG_VERSION");

    let mut members: Vec<(String, String)> = Vec::new();
    for spec in layer_table(&input.stackup) {
        let objects: Vec<Object> = match spec.layer.as_str() {
            "F.Cu" | "In1.Cu" | "In2.Cu" | "B.Cu" => copper_objects(input, &spec.layer),
            "F.Mask" | "B.Mask" => opening_objects(input, &spec.layer, AperturePurpose::Mask),
            "F.Paste" | "B.Paste" => opening_objects(input, &spec.layer, AperturePurpose::Paste),
            "F.SilkS" | "B.SilkS" => silk_objects(input, &spec.layer)?,
            "Edge.Cuts" => profile_objects(input),
            _ => Vec::new(),
        };

        if spec.inclusion == Inclusion::NonEmpty && objects.is_empty() {
            continue;
        }

        let text = serialize_file(
            &objects,
            &FileHeader {
                same_coordinates: same_coordinates.clone(),
                file_function: spec.function.clone(),
                polarity: spec.polarity,
            },
            version,
        )?;
        members.push((member_name(&stem, &spec.suffix), text));
    }
    Ok(members)
}

/// Emit the deterministic Gerber ZIP bytes plus its ordered manifest.
///
/// The archive contains the ordered Gerber members (§8.2) followed by the
/// Excellon PTH/NPTH drill members (§9.1), matching the frozen member order.
pub fn emit_gerber_zip(input: &FabExportInput) -> Result<(Vec<u8>, ArtifactManifest), FabError> {
    let mut members = emit_gerber_members(input)?;
    let drill_members = crate::excellon::emit_excellon_members(input)?;
    members.extend(drill_members);

    let mut manifest = ArtifactManifest::new();
    let zip_members: Vec<ZipMember> = members
        .into_iter()
        .map(|(name, text)| {
            let bytes = text.into_bytes();
            manifest.push(&name, &bytes);
            ZipMember { name, bytes }
        })
        .collect();
    let zip = build_zip(&zip_members)?;
    Ok((zip, manifest))
}
