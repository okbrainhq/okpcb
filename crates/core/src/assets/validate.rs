//! Asset semantic validation (plan §3.5).
//!
//! These checks enforce invariants JSON Schema cannot express. They are pure
//! and deterministic. Footprint validation is self-contained; part-type
//! validation additionally resolves the exact pinned footprints through an
//! [`AssetCatalog`].

use std::collections::BTreeSet;

use okpcb_contracts::wire::{Drill, Footprint, Pad, PadShape, PartType, PolygonUm, RingUm};

use crate::assets::binding::pad_is_conductive;
use crate::assets::catalog::AssetCatalog;

/// A semantic validation failure with a JSON Pointer to the offending field.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct AssetValidationError {
    pub path: String,
    pub message: String,
}

fn err(path: &str, message: impl Into<String>) -> AssetValidationError {
    AssetValidationError {
        path: path.to_string(),
        message: message.into(),
    }
}

fn validate_ring(ring: &RingUm, path: &str) -> Result<(), AssetValidationError> {
    if ring.len() < 3 {
        return Err(err(path, "a ring requires at least three distinct points"));
    }
    if ring.first() == ring.last() {
        return Err(err(
            path,
            "a ring must not repeat its first point as the closing point",
        ));
    }
    Ok(())
}

fn validate_polygon_rings(poly: &PolygonUm, path: &str) -> Result<(), AssetValidationError> {
    for (i, ring) in poly.rings.iter().enumerate() {
        validate_ring(ring, &format!("{path}/rings/{i}"))?;
    }
    Ok(())
}

fn validate_pad_shape(shape: &PadShape, path: &str) -> Result<(), AssetValidationError> {
    match shape {
        PadShape::Circle { diameter_um } => {
            if *diameter_um <= 0 {
                return Err(err(
                    &format!("{path}/diameter_um"),
                    "diameter must be positive",
                ));
            }
        }
        PadShape::Rect { .. } => {}
        PadShape::RoundRect { size, radius_um } => {
            if *radius_um <= 0 || *radius_um > (size.w_um.min(size.h_um)) / 2 {
                return Err(err(
                    &format!("{path}/radius_um"),
                    "roundrect radius must be positive and at most half the smaller side",
                ));
            }
        }
        PadShape::Oval { .. } => {}
        PadShape::Polygon { rings } => {
            if rings.is_empty() {
                return Err(err(
                    &format!("{path}/rings"),
                    "polygon requires an outer ring",
                ));
            }
            for (i, ring) in rings.iter().enumerate() {
                validate_ring(ring, &format!("{path}/rings/{i}"))?;
            }
        }
    }
    Ok(())
}

/// Validate an immutable footprint semantically.
pub fn validate_footprint(fp: &Footprint) -> Result<(), AssetValidationError> {
    // Unique pad numbers.
    let mut pad_numbers = BTreeSet::new();
    for (i, pad) in fp.pads.iter().enumerate() {
        if !pad_numbers.insert(pad.number.clone()) {
            return Err(err(
                &format!("/pads/{i}/number"),
                format!("duplicate pad number `{}`", pad.number),
            ));
        }
    }

    // Unique graphic ids.
    let mut graphic_ids = BTreeSet::new();
    for (i, graphic) in fp.graphics.iter().enumerate() {
        if !graphic_ids.insert(graphic.id().to_string()) {
            return Err(err(
                &format!("/graphics/{i}/id"),
                format!("duplicate graphic id `{}`", graphic.id()),
            ));
        }
    }

    for (i, pad) in fp.pads.iter().enumerate() {
        let base = format!("/pads/{i}");
        let kind = pad.kind.as_str();
        let drill_present = pad.drill.is_some();
        let paste_nonempty = !pad.paste_layers.is_empty();

        match kind {
            "smd" => {
                if pad.copper.is_none() {
                    return Err(err(
                        &format!("{base}/copper"),
                        "SMD pad requires surface copper",
                    ));
                }
                if drill_present {
                    return Err(err(
                        &format!("{base}/drill"),
                        "SMD pad must have a null drill",
                    ));
                }
            }
            "pth" => {
                if pad.copper.is_none() {
                    return Err(err(
                        &format!("{base}/copper"),
                        "PTH pad requires a spanning copper",
                    ));
                }
                if !drill_present {
                    return Err(err(&format!("{base}/drill"), "PTH pad requires a drill"));
                }
                if paste_nonempty {
                    return Err(err(
                        &format!("{base}/paste_layers"),
                        "PTH pad must have an empty paste array",
                    ));
                }
            }
            "npth" => {
                if pad.copper.is_some() {
                    return Err(err(
                        &format!("{base}/copper"),
                        "NPTH pad must have null copper",
                    ));
                }
                if !drill_present {
                    return Err(err(&format!("{base}/drill"), "NPTH pad requires a drill"));
                }
                if paste_nonempty {
                    return Err(err(
                        &format!("{base}/paste_layers"),
                        "NPTH pad must have an empty paste array",
                    ));
                }
            }
            other => {
                return Err(err(
                    &format!("{base}/kind"),
                    format!("unknown pad kind `{other}`"),
                ));
            }
        }

        // Slot length >= width.
        if let Some(Drill::Slot {
            length_um,
            width_um,
            ..
        }) = &pad.drill
            && length_um < width_um
        {
            return Err(err(
                &format!("{base}/drill"),
                "slot length must be at least its width",
            ));
        }

        // thermal is non-null exactly when zone_connect == "thermal".
        let thermal_present = pad.thermal.is_some();
        if (pad.zone_connect == "thermal") != thermal_present {
            return Err(err(
                &format!("{base}/thermal"),
                "`thermal` must be non-null exactly when `zone_connect == \"thermal\"`",
            ));
        }

        // Base shape semantic validation.
        validate_pad_shape(&pad.shape, &format!("{base}/shape"))?;

        // Layer-shape overrides are unique by layer; override shapes are valid.
        let mut layers = BTreeSet::new();
        for (j, ov) in pad.layer_shape_overrides.iter().enumerate() {
            if !layers.insert(ov.layer.clone()) {
                return Err(err(
                    &format!("{base}/layer_shape_overrides/{j}/layer"),
                    format!("duplicate layer-shape override for `{}`", ov.layer),
                ));
            }
            validate_pad_shape(
                &ov.shape,
                &format!("{base}/layer_shape_overrides/{j}/shape"),
            )?;
        }
    }

    // Courtyard rings satisfy the frozen local ring rules.
    if let Some(courtyard) = &fp.courtyard {
        validate_polygon_rings(courtyard, "/courtyard")?;
    }

    Ok(())
}

/// Validate an immutable part type semantically. The pinned footprints must
/// already exist in `catalog` with exact `{id, version, digest}`.
pub fn validate_part_type(
    pt: &PartType,
    catalog: &AssetCatalog,
) -> Result<(), AssetValidationError> {
    // Pin numbers unique.
    let mut pin_numbers = BTreeSet::new();
    for (i, pin) in pt.pins.iter().enumerate() {
        if !pin_numbers.insert(pin.number.clone()) {
            return Err(err(
                &format!("/pins/{i}/number"),
                format!("duplicate pin number `{}`", pin.number),
            ));
        }
    }

    // Symbol-unit ids unique; pin lists unique; every pin in exactly one unit.
    let mut unit_ids = BTreeSet::new();
    let mut pinned: BTreeSet<String> = BTreeSet::new();
    for (i, unit) in pt.symbol_units.iter().enumerate() {
        if !unit_ids.insert(unit.id.clone()) {
            return Err(err(
                &format!("/symbol_units/{i}/id"),
                format!("duplicate symbol unit id `{}`", unit.id),
            ));
        }
        let mut local = BTreeSet::new();
        for pin_number in &unit.pin_numbers {
            if !local.insert(pin_number.clone()) {
                return Err(err(
                    &format!("/symbol_units/{i}/pin_numbers"),
                    format!("duplicate pin `{pin_number}` in unit"),
                ));
            }
            if !pin_numbers.contains(pin_number) {
                return Err(err(
                    &format!("/symbol_units/{i}/pin_numbers"),
                    format!("unit references unknown pin `{pin_number}`"),
                ));
            }
            if !pinned.insert(pin_number.clone()) {
                return Err(err(
                    &format!("/symbol_units/{i}/pin_numbers"),
                    format!("pin `{pin_number}` occurs in more than one unit"),
                ));
            }
        }
    }
    if pinned.len() != pin_numbers.len() {
        return Err(err(
            "/symbol_units",
            "every pin must occur in exactly one symbol unit",
        ));
    }

    // Package-variant ids unique.
    let mut variant_ids = BTreeSet::new();
    for (i, variant) in pt.package_variants.iter().enumerate() {
        if !variant_ids.insert(variant.id.clone()) {
            return Err(err(
                &format!("/package_variants/{i}/id"),
                format!("duplicate package variant id `{}`", variant.id),
            ));
        }
    }

    // Each pinned footprint must resolve exactly.
    for (i, variant) in pt.package_variants.iter().enumerate() {
        let footprint = catalog
            .resolve_footprint(&variant.footprint)
            .ok_or_else(|| {
                err(
                    &format!("/package_variants/{i}/footprint"),
                    "referenced footprint does not resolve by id, version, and digest",
                )
            })?;

        // Map validation.
        let mut mapped_pins = BTreeSet::new();
        let mut mapped_pads: BTreeSet<String> = BTreeSet::new();
        for (j, map) in variant.pin_pad_map.iter().enumerate() {
            if !pin_numbers.contains(&map.pin_number) {
                return Err(err(
                    &format!("/package_variants/{i}/pin_pad_map/{j}/pin_number"),
                    format!("map references unknown pin `{}`", map.pin_number),
                ));
            }
            if !mapped_pins.insert(map.pin_number.clone()) {
                return Err(err(
                    &format!("/package_variants/{i}/pin_pad_map/{j}/pin_number"),
                    format!("pin `{}` is mapped more than once", map.pin_number),
                ));
            }
            for pad_number in &map.pad_numbers {
                if !mapped_pads.insert(pad_number.clone()) {
                    return Err(err(
                        &format!("/package_variants/{i}/pin_pad_map"),
                        format!("pad `{pad_number}` is mapped to more than one pin"),
                    ));
                }
                let pad: Option<&Pad> = footprint.pads.iter().find(|p| p.number == *pad_number);
                let Some(pad) = pad else {
                    return Err(err(
                        &format!("/package_variants/{i}/pin_pad_map/{j}/pad_numbers"),
                        format!("pad `{pad_number}` does not exist in the pinned footprint"),
                    ));
                };
                if !pad_is_conductive(pad) {
                    return Err(err(
                        &format!("/package_variants/{i}/pin_pad_map/{j}/pad_numbers"),
                        format!("non-conductive pad `{pad_number}` cannot be mapped to a pin"),
                    ));
                }
            }
        }
    }

    Ok(())
}
