//! Intentional board-geometry mis-implementations used by the mutation
//! sentinels (plan §11.3). Each operates on the resolved JSON output.

use serde_json::Value;

/// Mutant: mirror local Y instead of X on back placements (negate center y).
pub fn mirror_local_y(v: &Value) -> Value {
    let mut out = v.clone();
    if let Some(pads) = out.get_mut("pads").and_then(Value::as_array_mut) {
        for pad in pads {
            let Some(y) = pad
                .get("center")
                .and_then(|c| c.get("y_um"))
                .and_then(Value::as_i64)
            else {
                continue;
            };
            if let Some(center) = pad.get_mut("center").and_then(Value::as_object_mut) {
                center.insert("y_um".into(), Value::from(-y));
            }
        }
    }
    out
}

/// Mutant: use axis-aligned (unrotated) bounds for rotated shapes.
pub fn axis_aligned_bounds(v: &Value) -> Value {
    let mut out = v.clone();
    let wrong = serde_json::json!({
        "min_x_um": 7400, "min_y_um": 18600, "max_x_um": 8600, "max_y_um": 19400
    });
    if let Some(pads) = out.get_mut("pads").and_then(Value::as_array_mut) {
        for pad in pads {
            for key in ["copper_bounds", "overall_bounds"] {
                if pad.get(key).is_some() {
                    pad.as_object_mut()
                        .unwrap()
                        .insert(key.into(), wrong.clone());
                }
            }
        }
    }
    out
}

/// Mutant: reverse a PTH physical copper span on a back placement.
pub fn reverse_pth_span(v: &Value) -> Value {
    let mut out = v.clone();
    if let Some(pads) = out.get_mut("pads").and_then(Value::as_array_mut) {
        for pad in pads {
            if let Some(layers) = pad.get_mut("copper_layers").and_then(Value::as_array_mut) {
                layers.reverse();
            }
        }
    }
    out
}
