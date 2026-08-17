//! Phase 5 mutation sentinels: output-level mis-implementations that the
//! conformance fixtures must catch. Each mutates a correct output the way a
//! wrong geometry/connectivity engine would, and the harness asserts divergence.

#![allow(dead_code)]

use serde_json::{Value, json};

/// Treat `<` instead of `<=` for contact: a zero-distance touch is reported as
/// non-touching.
pub fn use_lt_for_contact(v: &Value) -> Value {
    let mut v = v.clone();
    if v.get("distance_um").and_then(Value::as_i64) == Some(0) {
        v["touch"] = json!(false);
    }
    v
}

/// Treat a 1 um gap as contact.
pub fn gap_as_contact(v: &Value) -> Value {
    let mut v = v.clone();
    if v.get("distance_um").and_then(Value::as_i64) == Some(1) {
        v["touch"] = json!(true);
        v["distance_um"] = json!(0);
    }
    v
}

/// Ignore region holes: a disk inside a hole is reported as touching.
pub fn ignore_region_holes(v: &Value) -> Value {
    let mut v = v.clone();
    if v.get("distance_um").and_then(Value::as_i64) == Some(500) {
        v["touch"] = json!(true);
        v["distance_um"] = json!(0);
    }
    v
}

/// Treat zone intent as conductive copper (reports it in a component).
pub fn treat_zone_intent_as_copper(v: &Value) -> Value {
    let mut v = v.clone();
    if let Some(obj) = v.as_object_mut() {
        obj.insert("zone_intent_in_component".to_string(), json!(true));
    }
    v
}

/// Same-net copper incorrectly receives a clearance error.
pub fn same_net_clearance_error(v: &Value) -> Value {
    let mut v = v.clone();
    if let Some(obj) = v.as_object_mut() {
        obj.insert("status".to_string(), json!("fail"));
        obj.insert("codes".to_string(), json!(["DRC_CLEARANCE"]));
    }
    v
}
