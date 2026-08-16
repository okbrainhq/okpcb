//! The deterministic operation reducer.
//!
//! [`reduce_batch`] applies an [`OperationEnvelope`] to a base
//! [`ProjectSnapshot`], producing a candidate snapshot, its revisions, and one
//! result item per operation. It performs **no I/O**, reads **no clock,
//! environment, random source, lease, or asset store**, and mutates only a
//! private clone — never the `base` snapshot.

use okpcb_contracts::wire::{
    MAX_REVISION, Operation, OperationEnvelope, OperationItemResult, ProjectSnapshot,
};

use crate::operation_support::is_phase2_enabled;
use crate::reduce_error::ReduceError;

/// The outcome of reducing one envelope against one base snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct ReducedBatch {
    pub snapshot: ProjectSnapshot,
    pub previous_revision: u64,
    pub revision: u64,
    pub item_results: Vec<OperationItemResult>,
}

/// Reduce `envelope` against `base`, returning the candidate snapshot and item
/// results. The candidate revision is set only after every operation succeeds.
pub fn reduce_batch(
    base: &ProjectSnapshot,
    envelope: &OperationEnvelope,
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

    for (index, op) in envelope.operations.iter().enumerate() {
        debug_assert!(
            is_phase2_enabled(op) == matches!(op, Operation::SetProjectName { .. }),
            "support matrix must agree with the reducer match"
        );
        match op {
            Operation::SetProjectName { name } => {
                // The contracts layer has already validated `name`; assign the
                // exact string without trimming or case-normalizing.
                snapshot.name = name.clone();
                item_results.push(OperationItemResult {
                    index: index as u64,
                    op_type: op.kind().to_string(),
                    object_ids: vec![project_id.clone()],
                });
            }
            other => {
                return Err(ReduceError::UnsupportedOperation {
                    index,
                    op_type: other.kind().to_string(),
                });
            }
        }
    }

    let previous_revision = base.revision;
    let revision = previous_revision + 1;
    snapshot.revision = revision;

    Ok(ReducedBatch {
        snapshot,
        previous_revision,
        revision,
        item_results,
    })
}
