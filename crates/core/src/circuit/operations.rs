//! Circuit and asset operation logic (plan §5).
//!
//! Each function mutates a private snapshot clone and returns the affected
//! object ids, or an [`OpFailure`] that the reducer wraps with the operation
//! index. Failures always roll back the whole batch via the reducer's private
//! clone.

use okpcb_contracts::wire::circuit::{CircuitPart, Net, NetClass};
use okpcb_contracts::wire::common::pin_object_ref;
use okpcb_contracts::wire::project::FabPart;
use okpcb_contracts::wire::{Footprint, PartType, PinRef, ProjectSnapshot};

use crate::assets::binding::{conductive_pads, find_package_variant};
use crate::assets::catalog::AssetCatalog;
use crate::circuit::index::{
    find_net, find_net_by_name, find_part, find_part_by_reference, find_part_index, net_for_pin,
    part_has_placement, pin_is_no_connected, sort_circuit,
};
use crate::circuit::invariants::{net_class_is_valid, reference_is_valid};

/// A non-fatal operation failure with a JSON Pointer relative to the operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpFailure {
    pub path: String,
    pub message: String,
}

fn fail(path: &str, message: impl Into<String>) -> OpFailure {
    OpFailure {
        path: path.to_string(),
        message: message.into(),
    }
}

struct ResolvedPart {
    part_type: PartType,
    footprint: Footprint,
}

fn resolve_part(part: &CircuitPart, assets: &AssetCatalog) -> Result<ResolvedPart, OpFailure> {
    let part_type = assets.resolve_part_type(&part.part_type).ok_or_else(|| {
        fail(
            "/part_type",
            "part type does not resolve by id, version, and digest",
        )
    })?;
    let variant = find_package_variant(&part_type, &part.package_variant_id).ok_or_else(|| {
        fail(
            "/package_variant_id",
            "selected package variant does not exist",
        )
    })?;
    let footprint = assets
        .resolve_footprint(&variant.footprint)
        .ok_or_else(|| fail("/package_variant_id", "pinned footprint does not resolve"))?;
    Ok(ResolvedPart {
        part_type,
        footprint,
    })
}

/// A pin must exist on the part type and resolve to at least one conductive pad.
fn pin_resolves(
    resolved: &ResolvedPart,
    part: &CircuitPart,
    pin_number: &str,
    path: &str,
) -> Result<(), OpFailure> {
    if !resolved
        .part_type
        .pins
        .iter()
        .any(|p| p.number == pin_number)
    {
        return Err(fail(path, format!("unknown pin `{pin_number}` on part")));
    }
    let pads = conductive_pads(
        &resolved.part_type,
        &resolved.footprint,
        &part.package_variant_id,
        pin_number,
    );
    match pads {
        Some(pads) if !pads.is_empty() => Ok(()),
        _ => Err(fail(
            path,
            format!("pin `{pin_number}` does not resolve to a conductive pad"),
        )),
    }
}

pub fn add_part(
    snapshot: &mut ProjectSnapshot,
    part: &CircuitPart,
    assets: &AssetCatalog,
) -> Result<Vec<String>, OpFailure> {
    if find_part(snapshot, &part.id).is_some() {
        return Err(fail(
            "/part/id",
            format!("part `{}` already exists", part.id),
        ));
    }
    if !reference_is_valid(&part.reference) {
        return Err(fail("/part/reference", "invalid reference designator"));
    }
    // References are unique (case-sensitive); a duplicate is a blocking error.
    if let Some(existing) = find_part_by_reference(snapshot, &part.reference) {
        return Err(fail(
            "/part/reference",
            format!(
                "duplicate reference `{}` (already used by `{}`)",
                part.reference, existing.id
            ),
        ));
    }
    if part_has_placement(snapshot, &part.id) {
        return Err(fail("/part/id", "a placement already uses this part id"));
    }
    // Resolve the exact asset and selected binding.
    let _ = resolve_part(part, assets)?;

    snapshot.circuit.parts.push(part.clone());
    snapshot.fab.parts.push(FabPart {
        part_id: part.id.clone(),
        lcsc_part: None,
        dnp: false,
        rotation_offset_mdeg: 0,
    });
    sort_circuit(&mut snapshot.circuit);
    snapshot.fab.parts.sort_by(|a, b| a.part_id.cmp(&b.part_id));

    Ok(vec![part.id.clone()])
}

pub fn update_part(
    snapshot: &mut ProjectSnapshot,
    part_id: &str,
    reference: &str,
    value: &str,
) -> Result<Vec<String>, OpFailure> {
    if find_part(snapshot, part_id).is_none() {
        return Err(fail("/part_id", format!("part `{part_id}` does not exist")));
    }
    if !reference_is_valid(reference) {
        return Err(fail("/reference", "invalid reference designator"));
    }
    if let Some(existing) = find_part_by_reference(snapshot, reference)
        && existing.id != part_id
    {
        return Err(fail(
            "/reference",
            format!(
                "duplicate reference `{reference}` (already used by `{}`)",
                existing.id
            ),
        ));
    }

    if let Some(part) = snapshot.circuit.parts.iter_mut().find(|p| p.id == part_id) {
        part.reference = reference.to_string();
        part.value = value.to_string();
    }
    Ok(vec![part_id.to_string()])
}

pub fn remove_part(
    snapshot: &mut ProjectSnapshot,
    part_id: &str,
) -> Result<Vec<String>, OpFailure> {
    if find_part(snapshot, part_id).is_none() {
        return Err(fail("/part_id", format!("part `{part_id}` does not exist")));
    }
    // No net endpoint may reference the part.
    for net in &snapshot.circuit.nets {
        if net.pins.iter().any(|p| p.part_id == part_id) {
            return Err(fail(
                "/part_id",
                format!("part `{part_id}` is an endpoint of net `{}`", net.id),
            ));
        }
    }
    // No no-connect may reference the part.
    if snapshot
        .circuit
        .no_connects
        .iter()
        .any(|p| p.part_id == part_id)
    {
        return Err(fail(
            "/part_id",
            format!("part `{part_id}` has a declared no-connect"),
        ));
    }
    if part_has_placement(snapshot, part_id) {
        return Err(fail("/part_id", "part has a board placement"));
    }

    if let Some(idx) = find_part_index(snapshot, part_id) {
        snapshot.circuit.parts.remove(idx);
    }
    snapshot.fab.parts.retain(|p| p.part_id != part_id);

    Ok(vec![part_id.to_string()])
}

pub fn migrate_part_asset(
    snapshot: &mut ProjectSnapshot,
    part_id: &str,
    part_type_ref: &okpcb_contracts::wire::AssetRef,
    package_variant_id: &str,
    assets: &AssetCatalog,
) -> Result<Vec<String>, OpFailure> {
    let Some(part) = snapshot.circuit.parts.iter().find(|p| p.id == part_id) else {
        return Err(fail("/part_id", format!("part `{part_id}` does not exist")));
    };

    // New assets resolve exactly.
    let new_part_type = assets.resolve_part_type(part_type_ref).ok_or_else(|| {
        fail(
            "/part_type",
            "part type does not resolve by id, version, and digest",
        )
    })?;
    let new_variant =
        find_package_variant(&new_part_type, package_variant_id).ok_or_else(|| {
            fail(
                "/package_variant_id",
                "selected package variant does not exist",
            )
        })?;
    let new_footprint = assets
        .resolve_footprint(&new_variant.footprint)
        .ok_or_else(|| fail("/package_variant_id", "pinned footprint does not resolve"))?;
    let resolved = ResolvedPart {
        part_type: new_part_type,
        footprint: new_footprint,
    };

    // Every currently netted pin must still exist and resolve.
    for net in &snapshot.circuit.nets {
        for pin in net.pins.iter().filter(|p| p.part_id == part_id) {
            pin_resolves(
                &resolved,
                &CircuitPart {
                    id: part.id.clone(),
                    reference: part.reference.clone(),
                    value: part.value.clone(),
                    part_type: part_type_ref.clone(),
                    package_variant_id: package_variant_id.to_string(),
                },
                &pin.pin_number,
                "/part_type",
            )?;
        }
    }
    // Every current no-connect pin must still exist.
    for pin in snapshot
        .circuit
        .no_connects
        .iter()
        .filter(|p| p.part_id == part_id)
    {
        if !resolved
            .part_type
            .pins
            .iter()
            .any(|p| p.number == pin.pin_number)
        {
            return Err(fail(
                "/part_type",
                format!("no-connect pin `{}` no longer exists", pin.pin_number),
            ));
        }
    }

    // Replace only asset and binding references.
    if let Some(part_mut) = snapshot.circuit.parts.iter_mut().find(|p| p.id == part_id) {
        part_mut.part_type = part_type_ref.clone();
        part_mut.package_variant_id = package_variant_id.to_string();
    }

    Ok(vec![part_id.to_string()])
}

pub fn add_net(
    snapshot: &mut ProjectSnapshot,
    net: &Net,
    assets: &AssetCatalog,
) -> Result<Vec<String>, OpFailure> {
    validate_net(snapshot, net, None, assets)?;
    snapshot.circuit.nets.push(net.clone());
    sort_circuit(&mut snapshot.circuit);
    Ok(vec![net.id.clone()])
}

pub fn update_net(
    snapshot: &mut ProjectSnapshot,
    net: &Net,
    assets: &AssetCatalog,
) -> Result<Vec<String>, OpFailure> {
    // The net must already exist under the same id (full replacement).
    if find_net(snapshot, &net.id).is_none() {
        return Err(fail("/net/id", format!("net `{}` does not exist", net.id)));
    }
    validate_net(snapshot, net, Some(&net.id), assets)?;
    if let Some(idx) = snapshot.circuit.nets.iter().position(|n| n.id == net.id) {
        snapshot.circuit.nets[idx] = net.clone();
    }
    Ok(vec![net.id.clone()])
}

/// Shared net precondition check. `excluding_net_id` is the id of the net being
/// replaced (its own endpoints are ignored during ownership checks).
fn validate_net(
    snapshot: &ProjectSnapshot,
    net: &Net,
    excluding_net_id: Option<&str>,
    assets: &AssetCatalog,
) -> Result<(), OpFailure> {
    if find_net(snapshot, &net.id).is_some() && excluding_net_id != Some(net.id.as_str()) {
        return Err(fail("/net/id", format!("net `{}` already exists", net.id)));
    }
    if let Some(existing) = find_net_by_name(snapshot, &net.name)
        && existing.id != net.id
    {
        return Err(fail(
            "/net/name",
            format!(
                "net name `{}` is already used by `{}`",
                net.name, existing.id
            ),
        ));
    }
    if snapshot
        .circuit
        .net_classes
        .iter()
        .all(|c| c.id != net.net_class_id)
    {
        return Err(fail(
            "/net/net_class_id",
            format!("net class `{}` does not exist", net.net_class_id),
        ));
    }
    // Endpoints unique.
    let mut seen = std::collections::BTreeSet::new();
    for (i, pin) in net.pins.iter().enumerate() {
        if !seen.insert((pin.part_id.clone(), pin.pin_number.clone())) {
            return Err(fail(&format!("/net/pins/{i}"), "duplicate endpoint in net"));
        }
    }
    for (i, pin) in net.pins.iter().enumerate() {
        let path = format!("/net/pins/{i}");
        // Endpoint ownership (excluding the net being replaced).
        if let Some(owner) = net_for_pin(snapshot, pin)
            && Some(owner.as_str()) != excluding_net_id
        {
            return Err(fail(
                &path,
                format!("endpoint already belongs to net `{owner}`"),
            ));
        }
        if pin_is_no_connected(&snapshot.circuit, &pin.part_id, &pin.pin_number) {
            return Err(fail(&path, "endpoint is declared no-connect"));
        }
        let part = find_part(snapshot, &pin.part_id)
            .ok_or_else(|| fail(&path, format!("part `{}` does not exist", pin.part_id)))?;
        let resolved = resolve_part(part, assets)?;
        pin_resolves(&resolved, part, &pin.pin_number, &path)?;
    }
    Ok(())
}

pub fn remove_net(snapshot: &mut ProjectSnapshot, net_id: &str) -> Result<Vec<String>, OpFailure> {
    if find_net(snapshot, net_id).is_none() {
        return Err(fail("/net_id", format!("net `{net_id}` does not exist")));
    }
    if crate::copper::copper_references_net(snapshot, net_id) {
        return Err(fail(
            "/net_id",
            format!("net `{net_id}` is still referenced by copper"),
        ));
    }
    snapshot.circuit.nets.retain(|n| n.id != net_id);
    Ok(vec![net_id.to_string()])
}

pub fn set_no_connect(
    snapshot: &mut ProjectSnapshot,
    pin: &PinRef,
    present: bool,
) -> Result<Vec<String>, OpFailure> {
    if find_part(snapshot, &pin.part_id).is_none() {
        return Err(fail(
            "/pin",
            format!("part `{}` does not exist", pin.part_id),
        ));
    }
    let object_ref = pin_object_ref(&pin.part_id, &pin.pin_number);

    let already = pin_is_no_connected(&snapshot.circuit, &pin.part_id, &pin.pin_number);
    match (present, already) {
        (true, false) => {
            if net_for_pin(snapshot, pin).is_some() {
                return Err(fail(
                    "/pin",
                    "pin is already netted and cannot be no-connected",
                ));
            }
            snapshot.circuit.no_connects.push(pin.clone());
            snapshot.circuit.no_connects.sort_by(|a, b| {
                a.part_id
                    .cmp(&b.part_id)
                    .then_with(|| a.pin_number.cmp(&b.pin_number))
            });
        }
        (false, true) => {
            snapshot
                .circuit
                .no_connects
                .retain(|p| !(p.part_id == pin.part_id && p.pin_number == pin.pin_number));
        }
        // Idempotent set/unset: no state change.
        _ => {}
    }

    Ok(vec![object_ref])
}

pub fn add_net_class(
    snapshot: &mut ProjectSnapshot,
    net_class: &NetClass,
) -> Result<Vec<String>, OpFailure> {
    if snapshot
        .circuit
        .net_classes
        .iter()
        .any(|c| c.id == net_class.id)
    {
        return Err(fail(
            "/net_class/id",
            format!("net class `{}` already exists", net_class.id),
        ));
    }
    if !net_class_is_valid(net_class) {
        return Err(fail(
            "/net_class",
            "via diameter must exceed drill and layer preferences must be unique",
        ));
    }
    snapshot.circuit.net_classes.push(net_class.clone());
    sort_circuit(&mut snapshot.circuit);
    Ok(vec![net_class.id.clone()])
}

pub fn update_net_class(
    snapshot: &mut ProjectSnapshot,
    net_class: &NetClass,
) -> Result<Vec<String>, OpFailure> {
    if snapshot
        .circuit
        .net_classes
        .iter()
        .all(|c| c.id != net_class.id)
    {
        return Err(fail(
            "/net_class/id",
            format!("net class `{}` does not exist", net_class.id),
        ));
    }
    if !net_class_is_valid(net_class) {
        return Err(fail(
            "/net_class",
            "via diameter must exceed drill and layer preferences must be unique",
        ));
    }
    if let Some(c) = snapshot
        .circuit
        .net_classes
        .iter_mut()
        .find(|c| c.id == net_class.id)
    {
        *c = net_class.clone();
    }
    Ok(vec![net_class.id.clone()])
}

pub fn remove_net_class(
    snapshot: &mut ProjectSnapshot,
    net_class_id: &str,
) -> Result<Vec<String>, OpFailure> {
    if snapshot
        .circuit
        .net_classes
        .iter()
        .all(|c| c.id != net_class_id)
    {
        return Err(fail(
            "/net_class_id",
            format!("net class `{net_class_id}` does not exist"),
        ));
    }
    if snapshot
        .circuit
        .nets
        .iter()
        .any(|n| n.net_class_id == net_class_id)
    {
        return Err(fail(
            "/net_class_id",
            format!("net class `{net_class_id}` is still referenced by a net"),
        ));
    }
    snapshot
        .circuit
        .net_classes
        .retain(|c| c.id != net_class_id);
    Ok(vec![net_class_id.to_string()])
}
