//! Test-only intentional-misimplementation targets.
//!
//! Each mutant wraps the production [`CoreTarget`] but introduces exactly one
//! bug in one capability. The mutation-sentinel test asserts each mutant is
//! killed by its designated fixture.
#![allow(dead_code)]

use okpcb_conformance::target::{Capability, ConformanceTarget, CoreTarget, TargetError};
use okpcb_core::layer::Side;
use okpcb_core::transform::{Q, cos_coef, rotate, sin_coef};
use okpcb_core::units::Point;
use serde_json::Value;

fn req_point(v: &Value) -> Result<Point, TargetError> {
    let obj = v
        .as_object()
        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
    let x = obj
        .get("x_um")
        .and_then(Value::as_i64)
        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
    let y = obj
        .get("y_um")
        .and_then(Value::as_i64)
        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
    Ok(Point::new(x, y))
}

fn fields(map: &serde_json::Map<String, Value>) -> (Point, Vec<i64>, Side, Point) {
    let position = map
        .get("position")
        .map(|p| req_point(p).unwrap_or_default())
        .unwrap_or_default();
    let rotations: Vec<i64> = if let Some(r) = map.get("rotation").and_then(Value::as_i64) {
        vec![r]
    } else {
        map.get("rotations")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_i64).collect())
            .unwrap_or_default()
    };
    let side = map
        .get("side")
        .and_then(Value::as_str)
        .and_then(Side::parse)
        .unwrap_or(Side::Front);
    let origin = map
        .get("origin")
        .map(|p| req_point(p).unwrap_or_default())
        .unwrap_or_default();
    (position, rotations, side, origin)
}

fn points(map: &serde_json::Map<String, Value>) -> Vec<Point> {
    map.get("points")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|p| req_point(p).ok()).collect())
        .unwrap_or_default()
}

fn pts_json(points: Vec<Point>) -> Value {
    Value::Array(
        points
            .into_iter()
            .map(|p| serde_json::json!({ "x_um": p.x_um, "y_um": p.y_um }))
            .collect(),
    )
}

/// Mirrors local Y instead of X on back placements.
pub struct MirrorYTarget;
impl ConformanceTarget for MirrorYTarget {
    fn name(&self) -> &str {
        "mutant.mirror-y"
    }
    fn capabilities(&self) -> &[Capability] {
        &CoreTarget::SUPPORTED
    }
    fn execute(&self, id: &str, cap: Capability, input: &Value) -> Result<Value, TargetError> {
        if cap != Capability::TransformGeometry {
            return CoreTarget.execute(id, cap, input);
        }
        let map = input
            .as_object()
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
        let (position, rotations, side, origin) = fields(map);
        let pts = points(map);
        let mut out = Vec::new();
        for &rot in &rotations {
            for lp in &pts {
                let lx = lp.x_um - origin.x_um;
                let ly = lp.y_um - origin.y_um;
                let (mx, my) = match side {
                    Side::Front => (lx, ly),
                    Side::Back => (lx, -ly), // BUG: mirror Y instead of X
                };
                let r = rotate(rot, mx, my);
                out.push(Point::new(position.x_um + r.x_um, position.y_um + r.y_um));
            }
        }
        Ok(serde_json::json!({ "points": pts_json(out) }))
    }
}

/// Rotates before mirroring on back placements.
pub struct RotateBeforeMirrorTarget;
impl ConformanceTarget for RotateBeforeMirrorTarget {
    fn name(&self) -> &str {
        "mutant.rotate-before-mirror"
    }
    fn capabilities(&self) -> &[Capability] {
        &CoreTarget::SUPPORTED
    }
    fn execute(&self, id: &str, cap: Capability, input: &Value) -> Result<Value, TargetError> {
        if cap != Capability::TransformGeometry {
            return CoreTarget.execute(id, cap, input);
        }
        let map = input
            .as_object()
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
        let (position, rotations, side, origin) = fields(map);
        let pts = points(map);
        let mut out = Vec::new();
        for &rot in &rotations {
            for lp in &pts {
                let lx = lp.x_um - origin.x_um;
                let ly = lp.y_um - origin.y_um;
                let r = rotate(rot, lx, ly);
                match side {
                    Side::Front => {
                        out.push(Point::new(position.x_um + r.x_um, position.y_um + r.y_um))
                    }
                    // BUG: mirror the rotated result instead of mirroring first
                    Side::Back => {
                        out.push(Point::new(position.x_um - r.x_um, position.y_um + r.y_um))
                    }
                }
            }
        }
        Ok(serde_json::json!({ "points": pts_json(out) }))
    }
}

/// Truncates instead of round-half-away.
pub struct TruncateTarget;
impl ConformanceTarget for TruncateTarget {
    fn name(&self) -> &str {
        "mutant.truncate"
    }
    fn capabilities(&self) -> &[Capability] {
        &CoreTarget::SUPPORTED
    }
    fn execute(&self, id: &str, cap: Capability, input: &Value) -> Result<Value, TargetError> {
        if cap != Capability::TransformGeometry {
            return CoreTarget.execute(id, cap, input);
        }
        let map = input
            .as_object()
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
        let (position, rotations, side, origin) = fields(map);
        let pts = points(map);
        let mut out = Vec::new();
        for &rot in &rotations {
            for lp in &pts {
                let lx = lp.x_um - origin.x_um;
                let ly = lp.y_um - origin.y_um;
                let (mx, my) = match side {
                    Side::Front => (lx, ly),
                    Side::Back => (-lx, ly),
                };
                let c = cos_coef(rot) as i128;
                let s = sin_coef(rot) as i128;
                let rx = ((mx as i128) * c - (my as i128) * s) / Q; // BUG: truncate
                let ry = ((mx as i128) * s + (my as i128) * c) / Q; // BUG: truncate
                out.push(Point::new(
                    position.x_um + rx as i64,
                    position.y_um + ry as i64,
                ));
            }
        }
        Ok(serde_json::json!({ "points": pts_json(out) }))
    }
}

/// Normalizes negative angles with signed (truncating) remainder.
pub struct SignedRemainderTarget;
impl ConformanceTarget for SignedRemainderTarget {
    fn name(&self) -> &str {
        "mutant.signed-remainder"
    }
    fn capabilities(&self) -> &[Capability] {
        &CoreTarget::SUPPORTED
    }
    fn execute(&self, id: &str, cap: Capability, input: &Value) -> Result<Value, TargetError> {
        if cap != Capability::NormalizeAngle {
            return CoreTarget.execute(id, cap, input);
        }
        let angles = input
            .get("angles")
            .and_then(Value::as_array)
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
        let out: Vec<i64> = angles
            .iter()
            .map(|a| a.as_i64().unwrap_or(0) % 360_000) // BUG: Rust `%` truncates
            .collect();
        Ok(serde_json::json!({ "angles": out }))
    }
}

fn stackup(input: &Value) -> Vec<String> {
    input
        .get("stackup")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

fn selectors(input: &Value) -> Vec<String> {
    input
        .get("selectors")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default()
}

fn side(input: &Value) -> Side {
    input
        .get("side")
        .and_then(Value::as_str)
        .and_then(Side::parse)
        .unwrap_or(Side::Front)
}

/// Flips every absolute front/back layer.
pub struct FlipAbsoluteTarget;
impl ConformanceTarget for FlipAbsoluteTarget {
    fn name(&self) -> &str {
        "mutant.flip-absolute"
    }
    fn capabilities(&self) -> &[Capability] {
        &CoreTarget::SUPPORTED
    }
    fn execute(&self, id: &str, cap: Capability, input: &Value) -> Result<Value, TargetError> {
        if cap != Capability::ResolveLayers {
            return CoreTarget.execute(id, cap, input);
        }
        let side = side(input);
        let resolved: Vec<String> = selectors(input)
            .iter()
            .map(|s| {
                if let Some(rest) = s.strip_prefix("F.") {
                    format!("B.{rest}") // BUG
                } else if let Some(rest) = s.strip_prefix("B.") {
                    format!("F.{rest}") // BUG
                } else {
                    okpcb_core::layer::resolve_layer(s, side)
                }
            })
            .collect();
        let mut out = serde_json::json!({ "resolved": resolved });
        if let Some(span) = input.get("span") {
            let from = span.get("from").and_then(Value::as_str).unwrap_or("F.Cu");
            let to = span.get("to").and_then(Value::as_str).unwrap_or("B.Cu");
            out["span"] = serde_json::json!(okpcb_core::layer::expand_pth_span(
                from,
                to,
                &stackup(input)
            ));
        }
        Ok(out)
    }
}

/// Treats `*.Cu` as every copper layer.
pub struct RelativeAllCopperTarget;
impl ConformanceTarget for RelativeAllCopperTarget {
    fn name(&self) -> &str {
        "mutant.relative-all-copper"
    }
    fn capabilities(&self) -> &[Capability] {
        &CoreTarget::SUPPORTED
    }
    fn execute(&self, id: &str, cap: Capability, input: &Value) -> Result<Value, TargetError> {
        if cap != Capability::ResolveLayers {
            return CoreTarget.execute(id, cap, input);
        }
        let side = side(input);
        let stackup = stackup(input);
        let resolved: Vec<Value> = selectors(input)
            .iter()
            .map(|s| {
                if s == "*.Cu" {
                    serde_json::json!(stackup) // BUG: relative -> all copper
                } else {
                    serde_json::json!(okpcb_core::layer::resolve_layer(s, side))
                }
            })
            .collect();
        Ok(serde_json::json!({ "resolved": resolved }))
    }
}

/// Reverses a PTH physical span on back placement.
pub struct ReversePthSpanTarget;
impl ConformanceTarget for ReversePthSpanTarget {
    fn name(&self) -> &str {
        "mutant.reverse-pth-span"
    }
    fn capabilities(&self) -> &[Capability] {
        &CoreTarget::SUPPORTED
    }
    fn execute(&self, id: &str, cap: Capability, input: &Value) -> Result<Value, TargetError> {
        if cap != Capability::ResolveLayers {
            return CoreTarget.execute(id, cap, input);
        }
        let side = side(input);
        let resolved: Vec<String> = selectors(input)
            .iter()
            .map(|s| okpcb_core::layer::resolve_layer(s, side))
            .collect();
        let mut out = serde_json::json!({ "resolved": resolved });
        if input.get("span").is_some() {
            let mut expanded = okpcb_core::layer::expand_pth_span("F.Cu", "B.Cu", &stackup(input));
            if side == Side::Back {
                expanded.reverse(); // BUG: reverse physical span
            }
            out["span"] = serde_json::json!(expanded);
        }
        Ok(out)
    }
}
