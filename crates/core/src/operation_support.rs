//! Phase 4 operation support matrix.
//!
//! Twenty operations are executable in Phase 4: `set_project_name` (Phase 2),
//! the eleven circuit/asset operations (Phase 3), and the eight board-domain
//! operations (`set_outline`, `set_stackup`, `set_rules`, `place_part`,
//! `move_part`, `rotate_part`, `flip_part`, `unplace_part`). Every other
//! discriminator is recognized by the wire enum but deferred to a later phase;
//! the reducer rejects it as `SEMANTIC_INVALID` without persisting anything.

use okpcb_contracts::wire::Operation;

/// True only for operations the Phase 4 reducer can apply.
pub fn is_phase4_enabled(op: &Operation) -> bool {
    !op.is_deferred()
}

/// Backward-compatible alias for the Phase 3 support predicate.
pub fn is_phase3_enabled(op: &Operation) -> bool {
    is_phase4_enabled(op)
}
