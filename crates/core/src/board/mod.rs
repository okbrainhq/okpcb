//! Board domain: outline, stackup, placement operations, and bounds.

pub mod operations;
pub mod outline;
pub mod stackup;

pub use operations::{
    flip_part, move_part, place_part, resolve_part_footprint, rotate_part, set_outline, set_rules,
    set_stackup, unplace_part,
};
pub use outline::{OutlineError, normalize_outline, outline_bounds};
