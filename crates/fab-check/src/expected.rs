//! Independent expected-model build from raw project + assets (plan §11.6).
//!
//! Re-resolves package bindings, placement transforms, pads, drills, and the
//! manufacturing origin without importing `okpcb-core` or `okpcb-fab`.

use std::collections::HashMap;

use okpcb_contracts::wire::{
    ConductiveRegion, Drill, Footprint, Pad, PadCopper, PadShape, PartType, PinRef,
    ProjectSnapshot, Trace, Via,
};
use serde_json::Value;

use crate::error::CheckError;
use crate::transform::{Pt, Side, resolve_orientation, rotate, transform_point, transform_ring};

/// The derived manufacturing origin and profile constants.
pub fn manufacturing_origin(snapshot: &ProjectSnapshot) -> Result<Pt, CheckError> {
    let outer = snapshot
        .board
        .outline
        .contours
        .iter()
        .find(|c| c.kind == "outer")
        .ok_or_else(|| CheckError::new("FAB_PROFILE_INVALID", "no outer contour"))?;
    let mut min_x = i64::MAX;
    let mut min_y = i64::MAX;
    for p in flatten_contour(outer) {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
    }
    if min_x == i64::MAX {
        return Err(CheckError::new("FAB_PROFILE_INVALID", "empty outer"));
    }
    Ok(Pt::new(min_x, min_y))
}

/// Flatten an outline contour to a point list (arcs approximated as chords).
pub fn flatten_contour(c: &okpcb_contracts::wire::OutlineContour) -> Vec<Pt> {
    let mut pts = vec![Pt::new(c.start.x_um, c.start.y_um)];
    for seg in &c.segments {
        match seg {
            okpcb_contracts::wire::LineOrArcSegment::Line { to } => {
                pts.push(Pt::new(to.x_um, to.y_um));
            }
            okpcb_contracts::wire::LineOrArcSegment::Arc { to, .. } => {
                pts.push(Pt::new(to.x_um, to.y_um));
            }
        }
    }
    if pts.len() > 1 && pts.last() == pts.first() {
        pts.pop();
    }
    pts
}

/// One expected part (for BOM/CPL inverse checks).
#[derive(Debug, Clone)]
pub struct ExpectedPart {
    pub part_id: String,
    pub reference: String,
    pub value: String,
    pub footprint_name: String,
    pub lcsc: Option<String>,
    pub dnp: bool,
    pub rotation_offset_mdeg: i64,
    pub side: Option<String>,
    pub position: Option<Pt>,
    pub rotation_mdeg: Option<i64>,
}

/// One expected pad (copper occurrence).
#[derive(Debug, Clone)]
pub struct ExpectedPad {
    pub object_ref: String,
    pub part_id: String,
    pub pad_number: String,
    pub kind: String,
    pub pin_number: Option<String>,
    pub net_id: Option<String>,
    pub no_connect: bool,
    pub center: Pt,
    pub layers: Vec<String>,
    pub shape: ExpectedShape,
}

#[derive(Debug, Clone)]
pub enum ExpectedShape {
    Disk {
        radius: i64,
    },
    Rect {
        w: i64,
        h: i64,
        rotation: i64,
    },
    Oval {
        w: i64,
        h: i64,
        rotation: i64,
    },
    RoundRect {
        w: i64,
        h: i64,
        radius: i64,
        rotation: i64,
    },
    Polygon {
        rings: Vec<Vec<Pt>>,
    },
}

/// One expected drill.
#[derive(Debug, Clone)]
pub struct ExpectedDrill {
    pub object_ref: String,
    pub plated: bool,
    pub round: Option<(Pt, i64)>,
    pub slot: Option<(Pt, i64, i64, i64)>,
}

/// The complete expected manufacturing model.
#[derive(Debug, Clone)]
pub struct ExpectedModel {
    pub origin: Pt,
    pub parts: Vec<ExpectedPart>,
    pub pads: Vec<ExpectedPad>,
    pub drills: Vec<ExpectedDrill>,
    pub traces: Vec<Trace>,
    pub vias: Vec<Via>,
    pub regions: Vec<ConductiveRegion>,
}

fn resolve_layer(selector: &str, side: Side) -> String {
    match selector {
        "*.Cu" => {
            if side == Side::Front {
                "F.Cu".into()
            } else {
                "B.Cu".into()
            }
        }
        "*.Mask" => {
            if side == Side::Front {
                "F.Mask".into()
            } else {
                "B.Mask".into()
            }
        }
        "*.Paste" => {
            if side == Side::Front {
                "F.Paste".into()
            } else {
                "B.Paste".into()
            }
        }
        "*.SilkS" => {
            if side == Side::Front {
                "F.SilkS".into()
            } else {
                "B.SilkS".into()
            }
        }
        other => other.to_string(),
    }
}

fn pad_center(pad: &Pad, position: Pt, rotation: i64, side: Side, origin: Pt) -> Pt {
    transform_point(
        position,
        rotation,
        side,
        origin,
        Pt::new(pad.at.x_um, pad.at.y_um),
    )
}

/// Resolve a footprint by id+version+digest from raw asset JSON.
fn resolve_footprint(assets: &[Value], r: &okpcb_contracts::wire::AssetRef) -> Option<Footprint> {
    for a in assets {
        if a.get("id").and_then(Value::as_str) == Some(r.id.as_str())
            && a.get("version").and_then(Value::as_u64) == Some(r.version)
            && a.get("digest").and_then(Value::as_str) == Some(r.digest.as_str())
        {
            return serde_json::from_value(a.clone()).ok();
        }
    }
    None
}

fn resolve_part_type(assets: &[Value], r: &okpcb_contracts::wire::AssetRef) -> Option<PartType> {
    for a in assets {
        if a.get("id").and_then(Value::as_str) == Some(r.id.as_str())
            && a.get("version").and_then(Value::as_u64) == Some(r.version)
            && a.get("digest").and_then(Value::as_str) == Some(r.digest.as_str())
        {
            return serde_json::from_value(a.clone()).ok();
        }
    }
    None
}

/// Build the expected model from the raw snapshot and assets.
pub fn build_expected(
    snapshot: &ProjectSnapshot,
    assets: &[Value],
) -> Result<ExpectedModel, CheckError> {
    let origin = manufacturing_origin(snapshot)?;
    let stackup: Vec<String> = snapshot.board.stackup.layer_names();

    // Pin -> net map.
    let mut pin_net: HashMap<(String, String), String> = HashMap::new();
    for net in &snapshot.circuit.nets {
        for p in &net.pins {
            pin_net.insert((p.part_id.clone(), p.pin_number.clone()), net.id.clone());
        }
    }
    let no_connect: std::collections::HashSet<(String, String)> = snapshot
        .circuit
        .no_connects
        .iter()
        .map(|p| (p.part_id.clone(), p.pin_number.clone()))
        .collect();

    let mut parts = Vec::new();
    let mut pads: Vec<ExpectedPad> = Vec::new();
    let mut drills: Vec<ExpectedDrill> = Vec::new();

    for part in &snapshot.circuit.parts {
        let fab = snapshot.fab.parts.iter().find(|f| f.part_id == part.id);
        let Some(part_type) = resolve_part_type(assets, &part.part_type) else {
            continue;
        };
        let variant = part_type
            .package_variants
            .iter()
            .find(|v| v.id == part.package_variant_id);
        let Some(variant) = variant else {
            continue;
        };
        let footprint = resolve_footprint(assets, &variant.footprint);
        let Some(footprint) = footprint else {
            continue;
        };

        parts.push(ExpectedPart {
            part_id: part.id.clone(),
            reference: part.reference.clone(),
            value: part.value.clone(),
            footprint_name: footprint.name.clone(),
            lcsc: fab.and_then(|f| f.lcsc_part.clone()),
            dnp: fab.map(|f| f.dnp).unwrap_or(false),
            rotation_offset_mdeg: fab.map(|f| f.rotation_offset_mdeg).unwrap_or(0),
            side: snapshot
                .board
                .placements
                .iter()
                .find(|p| p.part_id == part.id)
                .map(|p| p.side.clone()),
            position: snapshot
                .board
                .placements
                .iter()
                .find(|p| p.part_id == part.id)
                .map(|p| Pt::new(p.position.x_um, p.position.y_um)),
            rotation_mdeg: snapshot
                .board
                .placements
                .iter()
                .find(|p| p.part_id == part.id)
                .map(|p| p.rotation_mdeg),
        });

        let Some(placement) = snapshot
            .board
            .placements
            .iter()
            .find(|p| p.part_id == part.id)
        else {
            continue;
        };
        let Some(side) = Side::parse(&placement.side) else {
            continue;
        };
        let position = Pt::new(placement.position.x_um, placement.position.y_um);
        let rotation = placement.rotation_mdeg;
        let f_origin = Pt::new(footprint.origin.x_um, footprint.origin.y_um);

        // Pad -> (pin, net) map.
        let mut pad_pin: HashMap<String, (Option<String>, Option<String>, bool)> = HashMap::new();
        for entry in &variant.pin_pad_map {
            let net = pin_net
                .get(&(part.id.clone(), entry.pin_number.clone()))
                .cloned();
            let nc = no_connect.contains(&(part.id.clone(), entry.pin_number.clone()));
            for pn in &entry.pad_numbers {
                pad_pin.insert(
                    pn.clone(),
                    (Some(entry.pin_number.clone()), net.clone(), nc),
                );
            }
        }

        for pad in &footprint.pads {
            let center = pad_center(pad, position, rotation, side, f_origin);
            let (pin_number, net_id, nc) = pad_pin
                .get(&pad.number)
                .cloned()
                .unwrap_or((None, None, false));

            let copper_layers: Vec<String> = match &pad.copper {
                Some(PadCopper::Surface { layer }) => vec![resolve_layer(layer, side)],
                Some(PadCopper::Span {
                    from_layer,
                    to_layer,
                }) => expand_span(from_layer, to_layer, &stackup),
                None => Vec::new(),
            };

            for layer in &copper_layers {
                let shape = expected_shape(pad, position, rotation, side, f_origin);
                pads.push(ExpectedPad {
                    object_ref: okpcb_contracts::wire::pad_object_ref(&part.id, &pad.number),
                    part_id: part.id.clone(),
                    pad_number: pad.number.clone(),
                    kind: pad.kind.clone(),
                    pin_number: pin_number.clone(),
                    net_id: net_id.clone(),
                    no_connect: nc,
                    center,
                    layers: vec![layer.clone()],
                    shape,
                });
            }

            if let Some(drill) = &pad.drill {
                drills.push(expected_drill(
                    part, pad, drill, position, rotation, side, f_origin, net_id,
                ));
            }
        }
    }

    // Via drills.
    for via in &snapshot.board.copper.vias {
        drills.push(ExpectedDrill {
            object_ref: via.id.clone(),
            plated: true,
            round: Some((Pt::new(via.position.x_um, via.position.y_um), via.drill_um)),
            slot: None,
        });
    }

    pads.sort_by(|a, b| {
        a.object_ref
            .cmp(&b.object_ref)
            .then_with(|| a.layers[0].cmp(&b.layers[0]))
    });
    drills.sort_by(|a, b| a.object_ref.cmp(&b.object_ref));
    parts.sort_by(|a, b| a.reference.cmp(&b.reference));

    Ok(ExpectedModel {
        origin,
        parts,
        pads,
        drills,
        traces: snapshot.board.copper.traces.clone(),
        vias: snapshot.board.copper.vias.clone(),
        regions: snapshot.board.copper.regions.clone(),
    })
}

fn expand_span(from: &str, to: &str, stackup: &[String]) -> Vec<String> {
    let s = stackup.iter().position(|l| l == from);
    let e = stackup.iter().position(|l| l == to);
    match (s, e) {
        (Some(a), Some(b)) => {
            let (lo, hi) = (a.min(b), a.max(b));
            stackup[lo..=hi].to_vec()
        }
        _ => Vec::new(),
    }
}

/// Materialize a pad's shape in board coordinates.
fn expected_shape(pad: &Pad, position: Pt, rotation: i64, side: Side, origin: Pt) -> ExpectedShape {
    let center = pad_center(pad, position, rotation, side, origin);
    let orient = resolve_orientation(rotation, side, pad.rotation_mdeg);
    match &pad.shape {
        PadShape::Circle { diameter_um } => ExpectedShape::Disk {
            radius: (diameter_um + 1) / 2,
        },
        PadShape::Rect { size } => ExpectedShape::Rect {
            w: size.w_um,
            h: size.h_um,
            rotation: orient,
        },
        PadShape::Oval { size } => ExpectedShape::Oval {
            w: size.w_um,
            h: size.h_um,
            rotation: orient,
        },
        PadShape::RoundRect { size, radius_um } => ExpectedShape::RoundRect {
            w: size.w_um,
            h: size.h_um,
            radius: *radius_um,
            rotation: orient,
        },
        PadShape::Polygon { rings } => {
            let mut out = Vec::new();
            for ring in rings {
                let local: Vec<Pt> = ring.iter().map(|p| Pt::new(p.x_um, p.y_um)).collect();
                out.push(transform_ring(position, rotation, side, origin, &local));
            }
            let _ = center;
            ExpectedShape::Polygon { rings: out }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn expected_drill(
    part: &okpcb_contracts::wire::CircuitPart,
    pad: &Pad,
    drill: &Drill,
    position: Pt,
    rotation: i64,
    side: Side,
    origin: Pt,
    net_id: Option<String>,
) -> ExpectedDrill {
    let _ = net_id;
    let center_fp = {
        let r = rotate(
            pad.rotation_mdeg,
            drill_offset(drill).x,
            drill_offset(drill).y,
        );
        Pt::new(pad.at.x_um + r.x, pad.at.y_um + r.y)
    };
    let center = transform_point(position, rotation, side, origin, center_fp);
    match drill {
        Drill::Round { diameter_um, .. } => ExpectedDrill {
            object_ref: okpcb_contracts::wire::pad_object_ref(&part.id, &pad.number),
            plated: pad.kind == "pth",
            round: Some((center, *diameter_um)),
            slot: None,
        },
        Drill::Slot {
            length_um,
            width_um,
            rotation_mdeg,
            ..
        } => {
            let orient = resolve_orientation(rotation, side, pad.rotation_mdeg + rotation_mdeg);
            ExpectedDrill {
                object_ref: okpcb_contracts::wire::pad_object_ref(&part.id, &pad.number),
                plated: pad.kind == "pth",
                round: None,
                slot: Some((center, *length_um, *width_um, orient)),
            }
        }
    }
}

fn drill_offset(d: &Drill) -> Pt {
    match d {
        Drill::Round { offset, .. } => Pt::new(offset.x_um, offset.y_um),
        Drill::Slot { offset, .. } => Pt::new(offset.x_um, offset.y_um),
    }
}

/// The side adjustment and rotation formula (checker-owned).
pub fn assembly_rotation(rotation: i64, side: &str, offset: i64) -> i64 {
    let adj = if side == "B" { 180_000 } else { 0 };
    ((rotation + adj + offset) % 360_000 + 360_000) % 360_000
}

/// The reference list for a given pin (one-to-many resolved to pad numbers).
pub fn required_pin_pads(
    snapshot: &ProjectSnapshot,
    assets: &[Value],
) -> Vec<(PinRef, Vec<String>)> {
    let mut out = Vec::new();
    for net in &snapshot.circuit.nets {
        for pin in &net.pins {
            let mut pads = Vec::new();
            if let Some(part) = snapshot.circuit.parts.iter().find(|p| p.id == pin.part_id)
                && let Some(pt) = resolve_part_type(assets, &part.part_type)
                && let Some(variant) = pt
                    .package_variants
                    .iter()
                    .find(|v| v.id == part.package_variant_id)
            {
                for entry in &variant.pin_pad_map {
                    if entry.pin_number == pin.pin_number {
                        pads = entry.pad_numbers.clone();
                    }
                }
            }
            out.push((pin.clone(), pads));
        }
    }
    out
}
