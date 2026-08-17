//! The deterministic operation reducer.
//!
//! [`reduce_batch`] applies an [`OperationEnvelope`] to a base
//! [`ProjectSnapshot`] using an immutable [`AssetCatalog`], producing a
//! candidate snapshot, its revisions, one result item per operation, and a
//! [`ChangeSet`] of affected collections. It performs **no I/O**, reads **no
//! clock, environment, random source, lease, or asset store**, and mutates only
//! a private clone — never the `base` snapshot.

use std::collections::BTreeSet;

use okpcb_contracts::wire::{
    MAX_REVISION, Operation, OperationEnvelope, OperationItemResult, ProjectSnapshot,
};

use crate::assets::catalog::AssetCatalog;
use crate::circuit::operations::{self, OpFailure};
use crate::reduce_error::ReduceError;

/// The sorted sets of affected collections for one reduced batch. This is the
/// future incremental-check seam; Phase 4 still performs full recomputation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeSet {
    pub parts: BTreeSet<String>,
    pub nets: BTreeSet<String>,
    pub net_classes: BTreeSet<String>,
    pub pin_refs: BTreeSet<String>,
    pub migrations: BTreeSet<String>,
    pub project_metadata: bool,
    pub outline_changed: bool,
    pub stackup_changed: bool,
    pub rules_changed: bool,
    pub placed_parts: BTreeSet<String>,
    pub moved_parts: BTreeSet<String>,
    pub rotated_parts: BTreeSet<String>,
    pub flipped_parts: BTreeSet<String>,
    pub unplaced_parts: BTreeSet<String>,
    pub geometry_affected_parts: BTreeSet<String>,
    pub added_traces: BTreeSet<String>,
    pub updated_traces: BTreeSet<String>,
    pub removed_traces: BTreeSet<String>,
    pub added_vias: BTreeSet<String>,
    pub updated_vias: BTreeSet<String>,
    pub removed_vias: BTreeSet<String>,
    pub added_zone_intents: BTreeSet<String>,
    pub updated_zone_intents: BTreeSet<String>,
    pub removed_zone_intents: BTreeSet<String>,
    pub added_regions: BTreeSet<String>,
    pub updated_regions: BTreeSet<String>,
    pub removed_regions: BTreeSet<String>,
}

/// The outcome of reducing one envelope against one base snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct ReducedBatch {
    pub snapshot: ProjectSnapshot,
    pub previous_revision: u64,
    pub revision: u64,
    pub item_results: Vec<OperationItemResult>,
    pub changes: ChangeSet,
}

fn semantic(index: usize, failure: OpFailure) -> ReduceError {
    ReduceError::Semantic {
        index,
        path: failure.path,
        message: failure.message,
    }
}

/// Reduce `envelope` against `base`, returning the candidate snapshot, item
/// results, and change set. The candidate revision is set only after every
/// operation succeeds.
pub fn reduce_batch(
    base: &ProjectSnapshot,
    envelope: &OperationEnvelope,
    assets: &AssetCatalog,
) -> Result<ReducedBatch, ReduceError> {
    if envelope.expected_revision != base.revision {
        return Err(ReduceError::RevisionConflict {
            expected: envelope.expected_revision,
            current: base.revision,
        });
    }
    if base.revision >= MAX_REVISION {
        return Err(ReduceError::RevisionOverflow {
            current: base.revision,
        });
    }

    let mut snapshot = base.clone();
    let project_id = base.id.clone();
    let mut item_results = Vec::with_capacity(envelope.operations.len());
    let mut changes = ChangeSet::default();

    for (index, op) in envelope.operations.iter().enumerate() {
        let object_ids = match op {
            Operation::SetProjectName { name } => {
                snapshot.name = name.clone();
                changes.project_metadata = true;
                vec![project_id.clone()]
            }
            Operation::AddPart { part } => {
                let ids = operations::add_part(&mut snapshot, part, assets)
                    .map_err(|e| semantic(index, e))?;
                changes.parts.insert(part.id.clone());
                ids
            }
            Operation::UpdatePart {
                part_id,
                reference,
                value,
            } => {
                let ids = operations::update_part(&mut snapshot, part_id, reference, value)
                    .map_err(|e| semantic(index, e))?;
                changes.parts.insert(part_id.clone());
                ids
            }
            Operation::RemovePart { part_id } => {
                let ids = operations::remove_part(&mut snapshot, part_id)
                    .map_err(|e| semantic(index, e))?;
                changes.parts.insert(part_id.clone());
                ids
            }
            Operation::MigratePartAsset {
                part_id,
                part_type,
                package_variant_id,
            } => {
                let ids = operations::migrate_part_asset(
                    &mut snapshot,
                    part_id,
                    part_type,
                    package_variant_id,
                    assets,
                )
                .map_err(|e| semantic(index, e))?;
                changes.parts.insert(part_id.clone());
                changes.migrations.insert(part_id.clone());
                ids
            }
            Operation::AddNet { net } => {
                for pin in &net.pins {
                    changes
                        .pin_refs
                        .insert(format!("{}:{}", pin.part_id, pin.pin_number));
                }
                let ids = operations::add_net(&mut snapshot, net, assets)
                    .map_err(|e| semantic(index, e))?;
                changes.nets.insert(net.id.clone());
                ids
            }
            Operation::UpdateNet { net } => {
                for pin in &net.pins {
                    changes
                        .pin_refs
                        .insert(format!("{}:{}", pin.part_id, pin.pin_number));
                }
                let ids = operations::update_net(&mut snapshot, net, assets)
                    .map_err(|e| semantic(index, e))?;
                changes.nets.insert(net.id.clone());
                ids
            }
            Operation::RemoveNet { net_id } => {
                let ids = operations::remove_net(&mut snapshot, net_id)
                    .map_err(|e| semantic(index, e))?;
                changes.nets.insert(net_id.clone());
                ids
            }
            Operation::SetNoConnect { pin, present } => {
                let ids = operations::set_no_connect(&mut snapshot, pin, *present)
                    .map_err(|e| semantic(index, e))?;
                changes
                    .pin_refs
                    .insert(format!("{}:{}", pin.part_id, pin.pin_number));
                ids
            }
            Operation::AddNetClass { net_class } => {
                let ids = operations::add_net_class(&mut snapshot, net_class)
                    .map_err(|e| semantic(index, e))?;
                changes.net_classes.insert(net_class.id.clone());
                ids
            }
            Operation::UpdateNetClass { net_class } => {
                let ids = operations::update_net_class(&mut snapshot, net_class)
                    .map_err(|e| semantic(index, e))?;
                changes.net_classes.insert(net_class.id.clone());
                ids
            }
            Operation::RemoveNetClass { net_class_id } => {
                let ids = operations::remove_net_class(&mut snapshot, net_class_id)
                    .map_err(|e| semantic(index, e))?;
                changes.net_classes.insert(net_class_id.clone());
                ids
            }
            Operation::SetOutline { outline } => {
                let ids = crate::board::operations::set_outline(&mut snapshot, outline)
                    .map_err(|e| semantic(index, e))?;
                changes.outline_changed = true;
                changes
                    .geometry_affected_parts
                    .extend(snapshot.board.placements.iter().map(|p| p.part_id.clone()));
                ids
            }
            Operation::SetStackup { stackup } => {
                let ids = crate::board::operations::set_stackup(&mut snapshot, stackup, assets)
                    .map_err(|e| semantic(index, e))?;
                changes.stackup_changed = true;
                changes
                    .geometry_affected_parts
                    .extend(snapshot.board.placements.iter().map(|p| p.part_id.clone()));
                ids
            }
            Operation::SetRules { rules } => {
                let ids = crate::board::operations::set_rules(&mut snapshot, rules)
                    .map_err(|e| semantic(index, e))?;
                changes.rules_changed = true;
                ids
            }
            Operation::PlacePart {
                part_id,
                position,
                rotation_mdeg,
                side,
            } => {
                let ids = crate::board::operations::place_part(
                    &mut snapshot,
                    part_id,
                    position,
                    *rotation_mdeg,
                    side,
                    assets,
                )
                .map_err(|e| semantic(index, e))?;
                changes.placed_parts.insert(part_id.clone());
                changes.geometry_affected_parts.insert(part_id.clone());
                ids
            }
            Operation::MovePart { part_id, position } => {
                let ids =
                    crate::board::operations::move_part(&mut snapshot, part_id, position, assets)
                        .map_err(|e| semantic(index, e))?;
                changes.moved_parts.insert(part_id.clone());
                changes.geometry_affected_parts.insert(part_id.clone());
                ids
            }
            Operation::RotatePart {
                part_id,
                rotation_mdeg,
            } => {
                let ids = crate::board::operations::rotate_part(
                    &mut snapshot,
                    part_id,
                    *rotation_mdeg,
                    assets,
                )
                .map_err(|e| semantic(index, e))?;
                changes.rotated_parts.insert(part_id.clone());
                changes.geometry_affected_parts.insert(part_id.clone());
                ids
            }
            Operation::FlipPart { part_id, side } => {
                let ids = crate::board::operations::flip_part(&mut snapshot, part_id, side, assets)
                    .map_err(|e| semantic(index, e))?;
                changes.flipped_parts.insert(part_id.clone());
                changes.geometry_affected_parts.insert(part_id.clone());
                ids
            }
            Operation::UnplacePart { part_id } => {
                let ids = crate::board::operations::unplace_part(&mut snapshot, part_id)
                    .map_err(|e| semantic(index, e))?;
                changes.unplaced_parts.insert(part_id.clone());
                changes.geometry_affected_parts.insert(part_id.clone());
                ids
            }
            Operation::AddTrace { trace } => {
                let ids = crate::copper::add_trace(&mut snapshot, trace)
                    .map_err(|e| semantic(index, e))?;
                changes.added_traces.insert(trace.id.clone());
                ids
            }
            Operation::UpdateTrace { trace } => {
                let ids = crate::copper::update_trace(&mut snapshot, trace)
                    .map_err(|e| semantic(index, e))?;
                changes.updated_traces.insert(trace.id.clone());
                ids
            }
            Operation::RemoveTrace { trace_id } => {
                let ids = crate::copper::remove_trace(&mut snapshot, trace_id)
                    .map_err(|e| semantic(index, e))?;
                changes.removed_traces.insert(trace_id.clone());
                ids
            }
            Operation::AddVia { via } => {
                let ids =
                    crate::copper::add_via(&mut snapshot, via).map_err(|e| semantic(index, e))?;
                changes.added_vias.insert(via.id.clone());
                ids
            }
            Operation::UpdateVia { via } => {
                let ids = crate::copper::update_via(&mut snapshot, via)
                    .map_err(|e| semantic(index, e))?;
                changes.updated_vias.insert(via.id.clone());
                ids
            }
            Operation::RemoveVia { via_id } => {
                let ids = crate::copper::remove_via(&mut snapshot, via_id)
                    .map_err(|e| semantic(index, e))?;
                changes.removed_vias.insert(via_id.clone());
                ids
            }
            Operation::AddZoneIntent { zone_intent } => {
                let ids = crate::copper::add_zone_intent(&mut snapshot, zone_intent)
                    .map_err(|e| semantic(index, e))?;
                changes.added_zone_intents.insert(zone_intent.id.clone());
                ids
            }
            Operation::UpdateZoneIntent { zone_intent } => {
                let ids = crate::copper::update_zone_intent(&mut snapshot, zone_intent)
                    .map_err(|e| semantic(index, e))?;
                changes.updated_zone_intents.insert(zone_intent.id.clone());
                ids
            }
            Operation::RemoveZoneIntent { zone_intent_id } => {
                let ids = crate::copper::remove_zone_intent(&mut snapshot, zone_intent_id)
                    .map_err(|e| semantic(index, e))?;
                changes.removed_zone_intents.insert(zone_intent_id.clone());
                ids
            }
            Operation::AddRegion { region } => {
                let ids = crate::copper::add_region(&mut snapshot, region)
                    .map_err(|e| semantic(index, e))?;
                changes.added_regions.insert(region.id.clone());
                ids
            }
            Operation::UpdateRegion { region } => {
                let ids = crate::copper::update_region(&mut snapshot, region)
                    .map_err(|e| semantic(index, e))?;
                changes.updated_regions.insert(region.id.clone());
                ids
            }
            Operation::RemoveRegion { region_id } => {
                let ids = crate::copper::remove_region(&mut snapshot, region_id)
                    .map_err(|e| semantic(index, e))?;
                changes.removed_regions.insert(region_id.clone());
                ids
            }
            Operation::SetFabPart { fab_part } => {
                let fab_part: okpcb_contracts::wire::FabPart =
                    serde_json::from_value(fab_part.clone()).map_err(|e| {
                        semantic(
                            index,
                            OpFailure {
                                path: "/fab_part".to_string(),
                                message: format!("invalid fab part payload: {e}"),
                            },
                        )
                    })?;
                let ids = crate::fab::set_fab_part(&mut snapshot, &fab_part)
                    .map_err(|e| semantic(index, e))?;
                changes.parts.insert(fab_part.part_id.clone());
                ids
            }
            Operation::SetFabProfile { profile } => {
                crate::fab::set_fab_profile(&mut snapshot, profile)
                    .map_err(|e| semantic(index, e))?
            }
        };

        item_results.push(OperationItemResult {
            index: index as u64,
            op_type: op.kind().to_string(),
            object_ids,
        });
    }

    let previous_revision = base.revision;
    let revision = previous_revision + 1;
    snapshot.revision = revision;

    Ok(ReducedBatch {
        snapshot,
        previous_revision,
        revision,
        item_results,
        changes,
    })
}
