//! Phase 3 operation support matrix.
//!
//! Twelve operations are executable in Phase 3: `set_project_name` (Phase 2)
//! plus the eleven circuit/asset operations. Every other discriminator is
//! recognized by the wire enum but deferred to a later phase; the reducer
//! rejects it as `SEMANTIC_INVALID` without persisting anything.

use okpcb_contracts::wire::Operation;

/// True only for operations the Phase 3 reducer can apply.
pub fn is_phase3_enabled(op: &Operation) -> bool {
    !op.is_deferred()
}
