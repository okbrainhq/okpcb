//! Pin/pad binding resolution.
//!
//! Pure resolution of logical pins to physical pads through a package binding.
//! Pad-number equality with pin number is never inferred; a pad is electrically
//! conductive exactly when it declares copper (SMD/PTH), and NPTH/mechanical
//! pads remain unmapped.

use okpcb_contracts::wire::{CircuitPart, Footprint, Net, PackageBinding, PartType};
use serde_json::Value;

/// The resolved pads for one logical pin on a net.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedEndpoint {
    pub pin_number: String,
    pub pad_numbers: Vec<String>,
    pub net_id: String,
}

/// The result of resolving one package binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedBinding {
    pub endpoints: Vec<ResolvedEndpoint>,
    pub mechanical_pads: Vec<String>,
}

/// A structured binding-resolution failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingError {
    /// The selected package variant does not exist on the part type.
    VariantNotFound { variant_id: String },
    /// A net pin has no mapping entry in the selected binding.
    PinUnresolved { pin_index: usize },
    /// A pad is mapped to more than one logical pin.
    PadAmbiguous { variant_index: usize },
    /// A mapped pad is not present in the pinned footprint.
    PadMissing {
        pin_number: String,
        pad_number: String,
    },
}

impl BindingError {
    /// The stable error code for this failure.
    pub fn code(&self) -> &'static str {
        match self {
            BindingError::VariantNotFound { .. } => "BINDING_VARIANT_UNKNOWN",
            BindingError::PinUnresolved { .. } => "BINDING_PIN_UNRESOLVED",
            BindingError::PadAmbiguous { .. } => "BINDING_PAD_AMBIGUOUS",
            BindingError::PadMissing { .. } => "BINDING_PAD_MISSING",
        }
    }

    /// The JSON Pointer locating this failure within the frozen input shape.
    pub fn path(&self) -> String {
        match self {
            BindingError::VariantNotFound { .. } => "/package_variant_id".to_string(),
            BindingError::PinUnresolved { pin_index } => format!("/net/pins/{pin_index}"),
            BindingError::PadAmbiguous { variant_index } => {
                format!("/part_type/package_variants/{variant_index}/pin_pad_map")
            }
            BindingError::PadMissing { pin_number, .. } => {
                format!("/part_type/package_variants/0/pin_pad_map/{pin_number}")
            }
        }
    }
}

/// Find a package variant by its stable id.
pub fn find_package_variant<'a>(part_type: &'a PartType, id: &str) -> Option<&'a PackageBinding> {
    part_type.package_variants.iter().find(|v| v.id == id)
}

/// True when a footprint pad is electrically conductive (declares copper).
pub fn pad_is_conductive(pad: &Value) -> bool {
    pad.get("copper").is_some_and(|c| !c.is_null())
}

/// True when a footprint pad is mechanical (NPTH / no copper).
pub fn pad_is_mechanical(pad: &Value) -> bool {
    !pad_is_conductive(pad)
}

fn pad_num(pad: &Value) -> Option<&str> {
    pad.get("number").and_then(Value::as_str)
}

/// Resolve the conductive pad numbers mapped to a logical pin through the
/// selected package variant. Returns `None` when the pin has no mapping entry.
pub fn conductive_pads(
    part_type: &PartType,
    footprint: &Footprint,
    package_variant_id: &str,
    pin_number: &str,
) -> Option<Vec<String>> {
    let variant = find_package_variant(part_type, package_variant_id)?;
    let map = variant
        .pin_pad_map
        .iter()
        .find(|m| m.pin_number == pin_number)?;
    let mut pads = Vec::new();
    for mapped_pad in &map.pad_numbers {
        if let Some(pad) = footprint
            .pads
            .iter()
            .find(|p| pad_num(p) == Some(mapped_pad.as_str()))
            && pad_is_conductive(pad)
        {
            pads.push(mapped_pad.clone());
        }
    }
    Some(pads)
}

/// Resolve the endpoints of `net` through the selected package binding of
/// `circuit_part`, plus the mechanical (unmapped, non-conductive) pads of the
/// pinned footprint. This is the production `resolve_binding` contract.
pub fn resolve_binding(
    part_type: &PartType,
    footprint: &Footprint,
    circuit_part: &CircuitPart,
    net: &Net,
) -> Result<ResolvedBinding, BindingError> {
    let variant_index = part_type
        .package_variants
        .iter()
        .position(|v| v.id == circuit_part.package_variant_id)
        .ok_or_else(|| BindingError::VariantNotFound {
            variant_id: circuit_part.package_variant_id.clone(),
        })?;
    let variant = &part_type.package_variants[variant_index];

    // A pad may map to at most one logical pin.
    for (i, left) in variant.pin_pad_map.iter().enumerate() {
        for right in variant.pin_pad_map.iter().skip(i + 1) {
            for pad_number in &left.pad_numbers {
                if right.pad_numbers.contains(pad_number) {
                    return Err(BindingError::PadAmbiguous { variant_index });
                }
            }
        }
    }

    // Every net pin must have a mapping entry.
    let mut endpoints = Vec::with_capacity(net.pins.len());
    for (pin_index, pin_ref) in net.pins.iter().enumerate() {
        if pin_ref.part_id != circuit_part.id {
            // A pin on a different part is not resolved by this binding; it is
            // simply not part of this single-part resolution.
            continue;
        }
        let map = variant
            .pin_pad_map
            .iter()
            .find(|m| m.pin_number == pin_ref.pin_number)
            .ok_or(BindingError::PinUnresolved { pin_index })?;

        // Every mapped pad must exist in the pinned footprint.
        for mapped_pad in &map.pad_numbers {
            let present = footprint
                .pads
                .iter()
                .any(|p| pad_num(p) == Some(mapped_pad.as_str()));
            if !present {
                return Err(BindingError::PadMissing {
                    pin_number: pin_ref.pin_number.clone(),
                    pad_number: mapped_pad.clone(),
                });
            }
        }

        endpoints.push(ResolvedEndpoint {
            pin_number: pin_ref.pin_number.clone(),
            pad_numbers: map.pad_numbers.clone(),
            net_id: net.id.clone(),
        });
    }

    // Mechanical pads: footprint pads that are non-conductive and not mapped to
    // any logical pin.
    let mapped: Vec<&str> = variant
        .pin_pad_map
        .iter()
        .flat_map(|m| m.pad_numbers.iter().map(String::as_str))
        .collect();
    let mut mechanical_pads: Vec<String> = footprint
        .pads
        .iter()
        .filter(|p| pad_is_mechanical(p))
        .filter_map(|p| pad_num(p).map(str::to_string))
        .filter(|n| !mapped.contains(&n.as_str()))
        .collect();
    mechanical_pads.sort();
    mechanical_pads.dedup();

    Ok(ResolvedBinding {
        endpoints,
        mechanical_pads,
    })
}
