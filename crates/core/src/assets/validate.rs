//! Asset semantic validation (plan §3.5).
//!
//! These checks enforce invariants JSON Schema cannot express. They are pure
//! and deterministic. Footprint validation is self-contained; part-type
//! validation additionally resolves the exact pinned footprints through an
//! [`AssetCatalog`].

use std::collections::BTreeSet;

use okpcb_contracts::wire::Footprint;
use okpcb_contracts::wire::PartType;
use serde_json::Value;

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

fn pad_str<'a>(pad: &'a Value, key: &str) -> Option<&'a str> {
    pad.get(key).and_then(Value::as_str)
}

fn pad_kind(pad: &Value) -> Option<&str> {
    pad_str(pad, "kind")
}

/// Validate an immutable footprint semantically.
pub fn validate_footprint(fp: &Footprint) -> Result<(), AssetValidationError> {
    // Unique pad numbers.
    let mut pad_numbers = BTreeSet::new();
    for (i, pad) in fp.pads.iter().enumerate() {
        let number = pad_str(pad, "number").unwrap_or("");
        if !pad_numbers.insert(number.to_string()) {
            return Err(err(
                &format!("/pads/{i}/number"),
                format!("duplicate pad number `{number}`"),
            ));
        }
    }

    // Unique graphic ids.
    let mut graphic_ids = BTreeSet::new();
    for (i, graphic) in fp.graphics.iter().enumerate() {
        let id = graphic.get("id").and_then(Value::as_str).unwrap_or("");
        if !graphic_ids.insert(id.to_string()) {
            return Err(err(
                &format!("/graphics/{i}/id"),
                format!("duplicate graphic id `{id}`"),
            ));
        }
    }

    for (i, pad) in fp.pads.iter().enumerate() {
        let kind = pad_kind(pad).unwrap_or("");
        let copper = pad.get("copper");
        let drill = pad.get("drill");
        let paste = pad.get("paste_layers").and_then(Value::as_array);
        let zone_connect = pad_str(pad, "zone_connect").unwrap_or("");
        let thermal = pad.get("thermal");
        let base = format!("/pads/{i}");

        match kind {
            "smd" => {
                if copper.is_none_or(|c| c.is_null()) {
                    return Err(err(
                        &format!("{base}/copper"),
                        "SMD pad requires surface copper",
                    ));
                }
                if drill.is_some_and(|d| !d.is_null()) {
                    return Err(err(
                        &format!("{base}/drill"),
                        "SMD pad must have a null drill",
                    ));
                }
            }
            "pth" => {
                if copper.is_none_or(|c| c.is_null()) {
                    return Err(err(
                        &format!("{base}/copper"),
                        "PTH pad requires a spanning copper",
                    ));
                }
                if drill.is_none_or(|d| d.is_null()) {
                    return Err(err(&format!("{base}/drill"), "PTH pad requires a drill"));
                }
                if paste.is_some_and(|p| !p.is_empty()) {
                    return Err(err(
                        &format!("{base}/paste_layers"),
                        "PTH pad must have an empty paste array",
                    ));
                }
            }
            "npth" => {
                if copper.is_some_and(|c| !c.is_null()) {
                    return Err(err(
                        &format!("{base}/copper"),
                        "NPTH pad must have null copper",
                    ));
                }
                if drill.is_none_or(|d| d.is_null()) {
                    return Err(err(&format!("{base}/drill"), "NPTH pad requires a drill"));
                }
                if paste.is_some_and(|p| !p.is_empty()) {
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
        if let Some(drill_obj) = drill.and_then(Value::as_object)
            && drill_obj.get("kind").and_then(Value::as_str) == Some("slot")
        {
            let length = drill_obj.get("length_um").and_then(Value::as_i64);
            let width = drill_obj.get("width_um").and_then(Value::as_i64);
            if let (Some(l), Some(w)) = (length, width)
                && l < w
            {
                return Err(err(
                    &format!("{base}/drill"),
                    "slot length must be at least its width",
                ));
            }
        }

        // thermal is non-null exactly when zone_connect == "thermal".
        let thermal_present = thermal.is_some_and(|t| !t.is_null());
        if (zone_connect == "thermal") != thermal_present {
            return Err(err(
                &format!("{base}/thermal"),
                "`thermal` must be non-null exactly when `zone_connect == \"thermal\"`",
            ));
        }

        // Layer-shape overrides are unique by layer.
        if let Some(overrides) = pad.get("layer_shape_overrides").and_then(Value::as_array) {
            let mut layers = BTreeSet::new();
            for (j, ov) in overrides.iter().enumerate() {
                let layer = ov.get("layer").and_then(Value::as_str).unwrap_or("");
                if !layers.insert(layer.to_string()) {
                    return Err(err(
                        &format!("{base}/layer_shape_overrides/{j}/layer"),
                        format!("duplicate layer-shape override for `{layer}`"),
                    ));
                }
            }
        }
    }

    // Polygon/courtyard rings satisfy the frozen local ring rules (≥3 distinct
    // points, no repeated closing point).
    if let Some(courtyard) = &fp.courtyard {
        validate_polygon_rings(courtyard, "/courtyard")?;
    }

    Ok(())
}

fn validate_polygon_rings(poly: &Value, path: &str) -> Result<(), AssetValidationError> {
    let rings = poly
        .get("rings")
        .and_then(Value::as_array)
        .ok_or_else(|| err(path, "polygon is missing `rings`"))?;
    for (i, ring) in rings.iter().enumerate() {
        let pts = ring.as_array().ok_or_else(|| {
            err(
                &format!("{path}/rings/{i}"),
                "ring must be an array of points",
            )
        })?;
        if pts.len() < 3 {
            return Err(err(
                &format!("{path}/rings/{i}"),
                "a ring requires at least three distinct points",
            ));
        }
        if pts.first() == pts.last() {
            return Err(err(
                &format!("{path}/rings/{i}"),
                "a ring must not repeat its first point as the closing point",
            ));
        }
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
                let pad = footprint
                    .pads
                    .iter()
                    .find(|p| p.get("number").and_then(Value::as_str) == Some(pad_number.as_str()))
                    .ok_or_else(|| {
                        err(
                            &format!("/package_variants/{i}/pin_pad_map/{j}/pad_numbers"),
                            format!("pad `{pad_number}` does not exist in the pinned footprint"),
                        )
                    })?;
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
