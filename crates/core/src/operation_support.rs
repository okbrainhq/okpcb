//! Phase 2 operation support matrix.
//!
//! Exactly one frozen operation is executable in Phase 2:
//! [`Operation::SetProjectName`]. Every other discriminator is recognized by
//! the wire enum but deferred to a later phase; the reducer rejects it as
//! `SEMANTIC_INVALID` without persisting anything.

use okpcb_contracts::wire::Operation;

/// True only for operations the Phase 2 reducer can apply.
pub fn is_phase2_enabled(op: &Operation) -> bool {
    matches!(op, Operation::SetProjectName { .. })
}
