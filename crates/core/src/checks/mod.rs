//! ERC, placement, DRC, route, and fab checks.

pub mod diagnostic;
pub mod drc;
pub mod envelope;
pub mod erc;
pub mod placement;

pub use envelope::compute_checks;
pub use erc::{evaluate_erc, evaluate_erc_full};
pub use placement::evaluate_placement;
