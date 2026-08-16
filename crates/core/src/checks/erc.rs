//! Electrical Rule Check (ERC) engine (plan §6).
//!
//! Full deterministic evaluation. Phase 3 performs full recomputation; the
//! incremental hook [`evaluate_erc`] delegates to [`evaluate_erc_full`].

use std::collections::BTreeMap;

use okpcb_contracts::wire::common::pin_object_ref;
use okpcb_contracts::wire::{CheckSection, Diagnostic, PartType, ProjectSnapshot};

use crate::assets::binding::conductive_pads;
use crate::assets::catalog::AssetCatalog;
use crate::checks::diagnostic::{build_diagnostic, count};
use crate::circuit::index::{find_part, pin_is_no_connected};

fn pin_type_of<'a>(part_type: &'a PartType, pin_number: &str) -> Option<&'a str> {
    part_type
        .pins
        .iter()
        .find(|p| p.number == pin_number)
        .map(|p| p.pin_type.as_str())
}

/// Full ERC evaluation over the snapshot and exact asset catalog.
pub fn evaluate_erc_full(snapshot: &ProjectSnapshot, assets: &AssetCatalog) -> CheckSection {
    let mut errors: Vec<Diagnostic> = Vec::new();

    // --- Per-part, per-pin checks -----------------------------------------
    for part in &snapshot.circuit.parts {
        let Some(part_type) = assets.resolve_part_type(&part.part_type) else {
            // A part whose asset does not resolve is a data-integrity fault that
            // the reducer prevents; ERC cannot reason about its pins.
            continue;
        };

        for pin in &part_type.pins {
            let object_ref = pin_object_ref(&part.id, &pin.number);

            // 1. Undeclared open.
            let netted = snapshot.circuit.nets.iter().any(|n| {
                n.pins
                    .iter()
                    .any(|p| p.part_id == part.id && p.pin_number == pin.number)
            });
            let no_connected = pin_is_no_connected(&snapshot.circuit, &part.id, &pin.number);
            if !netted && !no_connected {
                errors.push(build_diagnostic(
                    "ERC_PIN_UNDECLARED_OPEN",
                    std::slice::from_ref(&object_ref),
                    &[],
                    format!(
                        "pin {}.{} is neither netted nor declared no-connect",
                        part.reference, pin.number
                    ),
                ));
            }

            // 2. Unresolved pin/pad mapping (a no-connect does not suppress this).
            let footprint = part_type
                .package_variants
                .iter()
                .find(|v| v.id == part.package_variant_id)
                .and_then(|v| assets.resolve_footprint(&v.footprint));
            let Some(footprint) = footprint else {
                continue;
            };
            let pads = conductive_pads(
                &part_type,
                &footprint,
                &part.package_variant_id,
                &pin.number,
            );
            if !matches!(&pads, Some(pads) if !pads.is_empty()) {
                errors.push(build_diagnostic(
                    "ERC_PIN_PAD_UNRESOLVED",
                    &[object_ref],
                    &[count("conductive_pad_count", 0)],
                    format!(
                        "pin {}.{} has no mapping to a conductive pad",
                        part.reference, pin.number
                    ),
                ));
            }
        }
    }

    // --- Per-net checks ---------------------------------------------------
    for net in &snapshot.circuit.nets {
        let endpoint_count = net.pins.len();
        let mut pin_refs: Vec<String> = net
            .pins
            .iter()
            .map(|p| pin_object_ref(&p.part_id, &p.pin_number))
            .collect();
        pin_refs.sort();
        let mut objects = vec![net.id.clone()];
        objects.extend(pin_refs);

        // Single-pin net.
        if endpoint_count == 1 {
            errors.push(build_diagnostic(
                "ERC_NET_SINGLE_PIN",
                std::slice::from_ref(&net.id),
                &[count("endpoint_count", 1)],
                format!("net `{}` has exactly one endpoint", net.name),
            ));
        }

        // Driver / power classification across the net's endpoints.
        let mut strong = 0usize;
        let mut power_out = 0usize;
        let mut power_in = 0usize;
        for pin in &net.pins {
            let Some(part) = find_part(snapshot, &pin.part_id) else {
                continue;
            };
            let Some(part_type) = assets.resolve_part_type(&part.part_type) else {
                continue;
            };
            let Some(t) = pin_type_of(&part_type, &pin.pin_number) else {
                continue;
            };
            match t {
                "output" => strong += 1,
                "power_out" => {
                    strong += 1;
                    power_out += 1;
                }
                "power_in" => power_in += 1,
                _ => {}
            }
        }

        if strong >= 2 {
            if strong == power_out {
                errors.push(build_diagnostic(
                    "ERC_POWER_OUTPUT_CONFLICT",
                    &objects,
                    &[count("driver_count", strong as i64)],
                    format!("net `{}` has multiple power outputs", net.name),
                ));
            } else {
                errors.push(build_diagnostic(
                    "ERC_OUTPUT_OUTPUT_CONFLICT",
                    &objects,
                    &[count("driver_count", strong as i64)],
                    format!("net `{}` has multiple strong drivers", net.name),
                ));
            }
        }

        if power_in > 0 && power_out == 0 {
            errors.push(build_diagnostic(
                "ERC_POWER_INPUT_UNDRIVEN",
                &objects,
                &[
                    count("power_input_count", power_in as i64),
                    count("power_output_count", 0),
                ],
                format!("net `{}` has a power input but no power output", net.name),
            ));
        }
    }

    // --- Duplicate references --------------------------------------------
    let mut by_reference: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for part in &snapshot.circuit.parts {
        by_reference
            .entry(part.reference.as_str())
            .or_default()
            .push(part.id.as_str());
    }
    for (reference, part_ids) in by_reference {
        if part_ids.len() >= 2 {
            let mut ids: Vec<String> = part_ids.iter().map(|s| s.to_string()).collect();
            ids.sort();
            errors.push(build_diagnostic(
                "ERC_DUPLICATE_REFERENCE",
                &ids,
                &[count("part_count", ids.len() as i64)],
                format!("reference `{reference}` is used by {} parts", ids.len()),
            ));
        }
    }

    errors.sort_by(|a, b| a.id.cmp(&b.id));
    let status = if errors.is_empty() { "pass" } else { "fail" };
    CheckSection {
        status: status.to_string(),
        errors,
        warnings: Vec::new(),
    }
}

/// Incremental ERC hook. Phase 3 delegates to full evaluation; `previous`,
/// `before`, `after`, and `changes` are accepted for the future incremental seam.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_erc(
    _previous: Option<&CheckSection>,
    _before: &ProjectSnapshot,
    after: &ProjectSnapshot,
    assets: &AssetCatalog,
    _changes: &crate::reducer::ChangeSet,
) -> CheckSection {
    evaluate_erc_full(after, assets)
}

/// Compute the diagnostic delta between two ERC sections by diagnostic id.
pub fn erc_delta(
    before: &CheckSection,
    after: &CheckSection,
) -> okpcb_contracts::wire::DiagnosticDelta {
    let before_ids: std::collections::BTreeSet<&str> =
        before.errors.iter().map(|d| d.id.as_str()).collect();
    let after_ids: std::collections::BTreeSet<&str> =
        after.errors.iter().map(|d| d.id.as_str()).collect();

    let mut added: Vec<Diagnostic> = after
        .errors
        .iter()
        .filter(|d| !before_ids.contains(d.id.as_str()))
        .cloned()
        .collect();
    added.sort_by(|a, b| a.id.cmp(&b.id));

    let mut removed: Vec<String> = before
        .errors
        .iter()
        .filter(|d| !after_ids.contains(d.id.as_str()))
        .map(|d| d.id.clone())
        .collect();
    removed.sort();

    okpcb_contracts::wire::DiagnosticDelta { added, removed }
}
