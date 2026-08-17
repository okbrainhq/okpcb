//! Canonical immutable export input (plan §7).
//!
//! [`FabExportInput`] is the single derived datum consumed by every exporter. It
//! is built from a project snapshot plus its exact asset catalog under one read
//! transaction by the caller, then detached for CPU work. All collections are
//! sorted at this boundary so no downstream emitter relies on hash-map, SQLite,
//! or insertion order.

use std::collections::HashMap;

use okpcb_contracts::wire::{
    CircuitPart, ConductiveRegion, Footprint, Net, NetClass, PartType, ProjectSnapshot, RuleSet,
    Trace, Via,
};
use okpcb_core::assets::binding::find_package_variant;
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::board::operations::resolve_part_footprint;
use okpcb_core::board::outline::normalize_outline;
use okpcb_core::circuit::index::{find_part, pin_is_no_connected};
use okpcb_core::footprint::resolved::{ResolvedDrillKind, ResolvedFootprint, ResolvedGraphic};
use okpcb_core::footprint::resolver::resolve_footprint;
use okpcb_core::geometry::ResolvedShape;
use okpcb_core::units::Point;

use crate::error::FabError;
use crate::profile::JlcpcbV1;

/// One resolved part row (for BOM/CPL).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartRow {
    pub part_id: String,
    pub reference: String,
    pub value: String,
    pub footprint_name: String,
    pub lcsc_part: Option<String>,
    pub dnp: bool,
    pub rotation_offset_mdeg: i64,
}

/// One placement row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementRow {
    pub part_id: String,
    pub side: String,
    pub position: Point,
    pub rotation_mdeg: i64,
}

/// The logical binding of a physical pad.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PadBinding {
    pub pin_number: Option<String>,
    pub net_id: Option<String>,
    pub no_connect: bool,
}

/// The physical purpose of a resolved aperture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AperturePurpose {
    Copper,
    Mask,
    Paste,
}

/// One resolved aperture occurrence (copper, mask, or paste) on a physical layer.
#[derive(Debug, Clone, PartialEq)]
pub struct FabAperture {
    pub part_id: String,
    pub pad_number: String,
    pub pad_kind: String,
    pub layer: String,
    pub purpose: AperturePurpose,
    pub shape: ResolvedShape,
    pub center: Point,
    pub net_id: Option<String>,
    pub pin_number: Option<String>,
    pub no_connect: bool,
}

/// One resolved drill (round or slot, plated or non-plated).
#[derive(Debug, Clone, PartialEq)]
pub struct FabDrill {
    pub object_ref: String,
    pub plated: bool,
    pub round: Option<(Point, i64)>,
    pub slot: Option<SlotInfo>,
    pub net_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SlotInfo {
    pub center: Point,
    pub length_um: i64,
    pub width_um: i64,
    pub rotation_mdeg: i64,
    pub from: Point,
    pub to: Point,
}

/// The complete resolved export input.
pub struct FabExportInput {
    pub project_id: String,
    pub revision: u64,
    pub profile: JlcpcbV1,
    pub origin: Point,
    pub stackup: Vec<String>,
    pub rules: Option<RuleSet>,
    pub parts: Vec<PartRow>,
    pub placements: Vec<PlacementRow>,
    pub apertures: Vec<FabAperture>,
    pub drills: Vec<FabDrill>,
    pub graphics: Vec<ResolvedGraphic>,
    pub traces: Vec<Trace>,
    pub vias: Vec<Via>,
    pub regions: Vec<ConductiveRegion>,
    pub outline: okpcb_contracts::wire::BoardOutline,
    pub nets: Vec<Net>,
    pub net_classes: Vec<NetClass>,
}

/// Resolve the exact footprint name for a circuit part.
fn footprint_name(part: &CircuitPart, assets: &AssetCatalog) -> Result<String, FabError> {
    let part_type: PartType = assets
        .resolve_part_type(&part.part_type)
        .ok_or_else(|| FabError::corruption("part type does not resolve"))?;
    let variant = find_package_variant(&part_type, &part.package_variant_id)
        .ok_or_else(|| FabError::corruption("package variant does not resolve"))?;
    let footprint: Footprint = assets
        .resolve_footprint(&variant.footprint)
        .ok_or_else(|| FabError::corruption("footprint does not resolve"))?;
    Ok(footprint.name.clone())
}

/// Build the `(part_id, pad_number) -> PadBinding` map.
fn build_bindings(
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
            let no_connect = pin_is_no_connected(&snapshot.circuit, &part.id, &entry.pin_number);
            for pad_number in &entry.pad_numbers {
                map.insert(
                    (part.id.clone(), pad_number.clone()),
                    PadBinding {
                        pin_number: Some(entry.pin_number.clone()),
                        net_id: net_id.clone(),
                        no_connect,
                    },
                );
            }
        }
    }
    map
}

/// Build the canonical immutable export input.
pub fn build_export_input(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
) -> Result<FabExportInput, FabError> {
    if snapshot.fab.profile != JlcpcbV1::NAME {
        return Err(FabError::profile_invalid(&snapshot.fab.profile));
    }
    let origin = JlcpcbV1::origin_um(&snapshot.board.outline)
        .ok_or_else(|| FabError::profile_invalid("no single closed outer profile"))?;
    let outline = normalize_outline(&snapshot.board.outline)
        .map_err(|_| FabError::profile_invalid("outline is not valid"))?;
    let stackup = snapshot.board.stackup.layer_names();

    // Parts.
    let mut parts = Vec::with_capacity(snapshot.circuit.parts.len());
    for part in &snapshot.circuit.parts {
        let fab = snapshot
            .fab
            .parts
            .iter()
            .find(|f| f.part_id == part.id)
            .ok_or_else(|| FabError::corruption("missing fab row for part"))?;
        let name = footprint_name(part, assets)?;
        parts.push(PartRow {
            part_id: part.id.clone(),
            reference: part.reference.clone(),
            value: part.value.clone(),
            footprint_name: name,
            lcsc_part: fab.lcsc_part.clone(),
            dnp: fab.dnp,
            rotation_offset_mdeg: fab.rotation_offset_mdeg,
        });
    }
    parts.sort_by(|a, b| a.part_id.cmp(&b.part_id));

    // Placements (sorted by part_id).
    let mut placements: Vec<PlacementRow> = snapshot
        .board
        .placements
        .iter()
        .map(|p| PlacementRow {
            part_id: p.part_id.clone(),
            side: p.side.clone(),
            position: Point::new(p.position.x_um, p.position.y_um),
            rotation_mdeg: p.rotation_mdeg,
        })
        .collect();
    placements.sort_by(|a, b| a.part_id.cmp(&b.part_id));

    let bindings = build_bindings(snapshot, assets);

    // Resolve footprints and flatten apertures + drills + graphics.
    let mut apertures: Vec<FabAperture> = Vec::new();
    let mut drills: Vec<FabDrill> = Vec::new();
    let mut graphics: Vec<ResolvedGraphic> = Vec::new();

    for placement in &snapshot.board.placements {
        let Some(part) = find_part(snapshot, &placement.part_id) else {
            continue;
        };
        let footprint = resolve_part_footprint(part, assets)
            .map_err(|_| FabError::corruption("footprint does not resolve"))?;
        let resolved: ResolvedFootprint =
            resolve_footprint(&footprint, &placement.part_id, placement, &stackup)
                .map_err(|_| FabError::corruption("footprint resolve failed"))?;

        for pad in &resolved.pads {
            let binding = bindings
                .get(&(placement.part_id.clone(), pad.number.clone()))
                .cloned()
                .unwrap_or_default();

            for ap in &pad.copper {
                apertures.push(FabAperture {
                    part_id: placement.part_id.clone(),
                    pad_number: pad.number.clone(),
                    pad_kind: pad.kind.clone(),
                    layer: ap.layer.clone(),
                    purpose: AperturePurpose::Copper,
                    shape: ap.shape.clone(),
                    center: pad.center,
                    net_id: binding.net_id.clone(),
                    pin_number: binding.pin_number.clone(),
                    no_connect: binding.no_connect,
                });
            }
            for ap in &pad.mask {
                apertures.push(FabAperture {
                    part_id: placement.part_id.clone(),
                    pad_number: pad.number.clone(),
                    pad_kind: pad.kind.clone(),
                    layer: ap.layer.clone(),
                    purpose: AperturePurpose::Mask,
                    shape: ap.shape.clone(),
                    center: pad.center,
                    net_id: None,
                    pin_number: None,
                    no_connect: false,
                });
            }
            for ap in &pad.paste {
                apertures.push(FabAperture {
                    part_id: placement.part_id.clone(),
                    pad_number: pad.number.clone(),
                    pad_kind: pad.kind.clone(),
                    layer: ap.layer.clone(),
                    purpose: AperturePurpose::Paste,
                    shape: ap.shape.clone(),
                    center: pad.center,
                    net_id: None,
                    pin_number: None,
                    no_connect: false,
                });
            }

            if let Some(d) = &pad.drill {
                drills.push(drill_from_pad(
                    &placement.part_id,
                    &pad.number,
                    d,
                    binding.net_id.clone(),
                ));
            }
        }

        graphics.extend(resolved.graphics.iter().cloned());
    }

    // Via drills.
    for via in &snapshot.board.copper.vias {
        drills.push(FabDrill {
            object_ref: via.id.clone(),
            plated: true,
            round: Some((
                Point::new(via.position.x_um, via.position.y_um),
                via.drill_um,
            )),
            slot: None,
            net_id: Some(via.net_id.clone()),
        });
    }

    // Sort all flattened collections.
    apertures.sort_by(|a, b| {
        a.part_id
            .cmp(&b.part_id)
            .then_with(|| a.pad_number.cmp(&b.pad_number))
            .then_with(|| purpose_rank(a.purpose).cmp(&purpose_rank(b.purpose)))
            .then_with(|| a.layer.cmp(&b.layer))
    });
    drills.sort_by(|a, b| {
        a.plated
            .cmp(&b.plated)
            .then_with(|| a.object_ref.cmp(&b.object_ref))
            .then_with(|| drill_sort_key(a).cmp(&drill_sort_key(b)))
    });
    graphics.sort_by(|a, b| a.id().cmp(b.id()));

    let mut traces = snapshot.board.copper.traces.clone();
    traces.sort_by(|a, b| a.net_id.cmp(&b.net_id).then_with(|| a.id.cmp(&b.id)));
    let mut vias = snapshot.board.copper.vias.clone();
    vias.sort_by(|a, b| a.net_id.cmp(&b.net_id).then_with(|| a.id.cmp(&b.id)));
    let mut regions = snapshot.board.copper.regions.clone();
    regions.sort_by(|a, b| a.net_id.cmp(&b.net_id).then_with(|| a.id.cmp(&b.id)));

    let mut nets = snapshot.circuit.nets.clone();
    nets.sort_by(|a, b| a.id.cmp(&b.id));
    let mut net_classes = snapshot.circuit.net_classes.clone();
    net_classes.sort_by(|a, b| a.id.cmp(&b.id));

    Ok(FabExportInput {
        project_id: snapshot.id.clone(),
        revision: snapshot.revision,
        profile: JlcpcbV1,
        origin,
        stackup,
        rules: snapshot.board.rules.clone(),
        parts,
        placements,
        apertures,
        drills,
        graphics,
        traces,
        vias,
        regions,
        outline,
        nets,
        net_classes,
    })
}

fn purpose_rank(p: AperturePurpose) -> u8 {
    match p {
        AperturePurpose::Copper => 0,
        AperturePurpose::Mask => 1,
        AperturePurpose::Paste => 2,
    }
}

fn drill_sort_key(d: &FabDrill) -> (i64, i64) {
    if let Some((c, diam)) = &d.round {
        (c.x_um, c.y_um + diam)
    } else if let Some(s) = &d.slot {
        (s.from.x_um, s.from.y_um)
    } else {
        (0, 0)
    }
}

fn drill_from_pad(
    part_id: &str,
    pad_number: &str,
    drill: &okpcb_core::footprint::resolved::ResolvedDrill,
    net_id: Option<String>,
) -> FabDrill {
    let object_ref = okpcb_contracts::wire::pad_object_ref(part_id, pad_number);
    match &drill.kind {
        ResolvedDrillKind::Round {
            center,
            diameter_um,
        } => FabDrill {
            object_ref,
            plated: drill.plated,
            round: Some((*center, *diameter_um)),
            slot: None,
            net_id,
        },
        ResolvedDrillKind::Slot {
            center,
            length_um,
            width_um,
            rotation_mdeg,
            centerline_from,
            centerline_to,
        } => FabDrill {
            object_ref,
            plated: drill.plated,
            round: None,
            slot: Some(SlotInfo {
                center: *center,
                length_um: *length_um,
                width_um: *width_um,
                rotation_mdeg: *rotation_mdeg,
                from: *centerline_from,
                to: *centerline_to,
            }),
            net_id,
        },
    }
}
