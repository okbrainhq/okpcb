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
/// future incremental-check seam; Phase 3 still performs full ERC recomputation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChangeSet {
    pub parts: BTreeSet<String>,
    pub nets: BTreeSet<String>,
    pub net_classes: BTreeSet<String>,
    pub pin_refs: BTreeSet<String>,
    pub migrations: BTreeSet<String>,
    pub project_metadata: bool,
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
            other => {
                return Err(ReduceError::UnsupportedOperation {
                    index,
                    op_type: other.kind().to_string(),
                });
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
