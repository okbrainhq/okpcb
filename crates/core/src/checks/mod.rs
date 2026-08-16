//! ERC, placement, DRC, route, and fab checks.

pub mod diagnostic;
pub mod envelope;
pub mod erc;

pub use envelope::compute_checks;
pub use erc::{evaluate_erc, evaluate_erc_full};
