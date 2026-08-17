//! Operation support matrix.
//!
//! Phase 6 enables every v1 operation: `set_project_name` (Phase 2), the eleven
//! circuit/asset operations (Phase 3), the eight board-domain operations
//! (Phase 4), the copper operations (Phase 5), and the two fab operations
//! (`set_fab_part`, `set_fab_profile`). No discriminator is deferred.

use okpcb_contracts::wire::Operation;

/// True only for operations the reducer can apply (all of them in Phase 6).
pub fn is_phase6_enabled(op: &Operation) -> bool {
    !op.is_deferred()
}

/// True only for operations the Phase 4 reducer can apply (Phase 5/6 are strict
/// supersets, so this remains accurate for the Phase 4 suite).
pub fn is_phase4_enabled(op: &Operation) -> bool {
    !op.is_deferred()
}

/// Backward-compatible alias for the Phase 3 support predicate.
pub fn is_phase3_enabled(op: &Operation) -> bool {
    is_phase4_enabled(op)
}
