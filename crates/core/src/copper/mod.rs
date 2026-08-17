//! Copper domain: reducer operations, polygon normalization, and resolved
//! geometry (traces, vias, zone intents, conductive regions).

pub mod normalize;
pub mod operations;
pub mod resolved;

pub use operations::{
    add_region, add_trace, add_via, add_zone_intent, copper_layers_in_use, copper_references_layer,
    copper_references_net, remove_region, remove_trace, remove_via, remove_zone_intent,
    update_region, update_trace, update_via, update_zone_intent,
};
