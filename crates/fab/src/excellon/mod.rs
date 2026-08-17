//! Excellon 2 drill/slot emitter (plan §9).

pub mod emit;
pub mod tool;

pub use emit::emit_excellon_members;

/// The ordered Excellon members: PTH first, then NPTH (each iff nonempty).
pub fn member_suffixes() -> [&'static str; 2] {
    ["PTH.drl", "NPTH.drl"]
}
