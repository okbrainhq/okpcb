//! Conformance target trait and the Phase 1 core capability adapter.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use okpcb_core::angle::normalize_angle_mdeg;
use okpcb_core::layer::{Side, expand_pth_span, resolve_layer};
use okpcb_core::transform::{
    ArcDirection, resolve_arc_direction, resolve_orientation, rewind_outer_ccw, transform_point,
    transform_ring,
};
use okpcb_core::units::Point;

/// The nine v1 conformance capabilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    NormalizeAngle,
    TransformGeometry,
    ResolveLayers,
    ResolveFootprint,
    ResolveBinding,
    Connectivity,
    NormalizeOutline,
    SchemaValidation,
    ExportRoundtrip,
}

impl Capability {
    /// The canonical snake_case token used in fixtures and the manifest.
    pub fn as_str(self) -> &'static str {
        match self {
            Capability::NormalizeAngle => "normalize_angle",
            Capability::TransformGeometry => "transform_geometry",
            Capability::ResolveLayers => "resolve_layers",
            Capability::ResolveFootprint => "resolve_footprint",
            Capability::ResolveBinding => "resolve_binding",
            Capability::Connectivity => "connectivity",
            Capability::NormalizeOutline => "normalize_outline",
            Capability::SchemaValidation => "schema_validation",
            Capability::ExportRoundtrip => "export_roundtrip",
        }
    }
}

impl Capability {
    /// Parse a capability token (exact snake_case literals).
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "normalize_angle" => Some(Capability::NormalizeAngle),
            "transform_geometry" => Some(Capability::TransformGeometry),
            "resolve_layers" => Some(Capability::ResolveLayers),
            "resolve_footprint" => Some(Capability::ResolveFootprint),
            "resolve_binding" => Some(Capability::ResolveBinding),
            "connectivity" => Some(Capability::Connectivity),
            "normalize_outline" => Some(Capability::NormalizeOutline),
            "schema_validation" => Some(Capability::SchemaValidation),
            "export_roundtrip" => Some(Capability::ExportRoundtrip),
            _ => None,
        }
    }

    /// All capabilities in canonical order.
    pub const ALL: [Capability; 9] = [
        Capability::NormalizeAngle,
        Capability::TransformGeometry,
        Capability::ResolveLayers,
        Capability::ResolveFootprint,
        Capability::ResolveBinding,
        Capability::Connectivity,
        Capability::NormalizeOutline,
        Capability::SchemaValidation,
        Capability::ExportRoundtrip,
    ];
}

impl std::fmt::Display for Capability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A structured error returned by a target, matched against a fixture's
/// expected error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetError {
    pub stage: String,
    pub code: String,
    pub path: Option<String>,
}

impl TargetError {
    pub fn new(stage: &str, code: &str, path: Option<String>) -> Self {
        Self {
            stage: stage.to_string(),
            code: code.to_string(),
            path,
        }
    }
}

/// The result of executing a capability: either a deterministic JSON value or
/// a structured error.
pub type ExecuteResult = Result<Value, TargetError>;

/// A capability target that the harness can drive.
pub trait ConformanceTarget {
    /// Human/automation-facing target name.
    fn name(&self) -> &str;

    /// Capabilities this target supports.
    fn capabilities(&self) -> &[Capability];

    /// Execute one capability for one fixture. Must be deterministic.
    fn execute(&self, fixture_id: &str, capability: Capability, input: &Value) -> ExecuteResult;
}

// ---------------------------------------------------------------------------
// JSON helpers
// ---------------------------------------------------------------------------

fn field_i64(obj: &serde_json::Map<String, Value>, key: &str) -> Result<i64, TargetError> {
    obj.get(key)
        .and_then(Value::as_i64)
        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", Some(format!("/{key}"))))
}

fn point(value: &Value) -> Result<Point, TargetError> {
    let obj = value
        .as_object()
        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
    Ok(Point::new(field_i64(obj, "x_um")?, field_i64(obj, "y_um")?))
}

fn optional_point(map: &serde_json::Map<String, Value>, key: &str) -> Result<Point, TargetError> {
    match map.get(key) {
        Some(v) => point(v),
        None => Ok(Point::new(0, 0)),
    }
}

fn side(value: &Value) -> Result<Side, TargetError> {
    value
        .as_str()
        .and_then(Side::parse)
        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))
}

fn string_list(value: &Value) -> Result<Vec<String>, TargetError> {
    value
        .as_array()
        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))
        })
        .collect()
}

fn i64_list(value: &Value) -> Result<Vec<i64>, TargetError> {
    value
        .as_array()
        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?
        .iter()
        .map(|v| {
            v.as_i64()
                .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))
        })
        .collect()
}

fn ring(value: &Value) -> Result<Vec<Point>, TargetError> {
    value
        .as_array()
        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?
        .iter()
        .map(point)
        .collect()
}

fn point_json(p: Point) -> Value {
    serde_json::json!({ "x_um": p.x_um, "y_um": p.y_um })
}

// ---------------------------------------------------------------------------
// Phase 1 core target
// ---------------------------------------------------------------------------

/// The Phase 1 production target: `normalize_angle`, `transform_geometry`, and
/// `resolve_layers` only.
#[derive(Debug, Clone, Default)]
pub struct CoreTarget;

impl CoreTarget {
    pub const SUPPORTED: [Capability; 4] = [
        Capability::NormalizeAngle,
        Capability::TransformGeometry,
        Capability::ResolveLayers,
        Capability::ResolveBinding,
    ];

    fn normalize_angle(input: &Value) -> ExecuteResult {
        let map = input
            .as_object()
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
        let angles = map
            .get("angles")
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", Some("/angles".into())))?;
        let normalized = i64_list(angles)?
            .into_iter()
            .map(normalize_angle_mdeg)
            .collect::<Vec<_>>();
        Ok(serde_json::json!({ "angles": normalized }))
    }

    fn transform_geometry(input: &Value) -> ExecuteResult {
        let map = input
            .as_object()
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
        let position = map.get("position").ok_or_else(|| {
            TargetError::new("schema", "SCHEMA_INVALID", Some("/position".into()))
        })?;
        let position = point(position)?;
        let rotations: Vec<i64> = if let Some(r) = map.get("rotation").and_then(Value::as_i64) {
            vec![r]
        } else if let Some(arr) = map.get("rotations") {
            i64_list(arr)?
        } else {
            return Err(TargetError::new(
                "schema",
                "SCHEMA_INVALID",
                Some("/rotation".into()),
            ));
        };
        let rotation = rotations[0];
        let side_val = map
            .get("side")
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", Some("/side".into())))?;
        let side = side(side_val)?;
        let origin = optional_point(map, "origin")?;

        let mut out = serde_json::Map::new();

        if let Some(points) = map.get("points") {
            let pts = points
                .as_array()
                .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
            let mut world = Vec::new();
            for &rot in &rotations {
                for p in pts {
                    let lp = point(p)?;
                    world.push(point_json(transform_point(position, rot, side, origin, lp)));
                }
            }
            out.insert("points".to_string(), Value::Array(world));
        }

        if let Some(orientations) = map.get("orientations") {
            let resolved = i64_list(orientations)?
                .into_iter()
                .map(|a| resolve_orientation(rotation, side, a))
                .collect::<Vec<_>>();
            out.insert("orientations".to_string(), serde_json::json!(resolved));
        }

        if let Some(rings) = map.get("rings") {
            let resolved = rings
                .as_array()
                .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?
                .iter()
                .map(|r| {
                    let transformed = transform_ring(position, rotation, side, origin, &ring(r)?);
                    Ok(rewind_outer_ccw(&transformed))
                })
                .collect::<Result<Vec<_>, TargetError>>()?;
            let rings_json: Vec<Value> = resolved
                .into_iter()
                .map(|r| Value::Array(r.into_iter().map(point_json).collect()))
                .collect();
            out.insert("rings".to_string(), Value::Array(rings_json));
        }

        if let Some(arcs) = map.get("arcs") {
            let resolved = string_list(arcs)?
                .into_iter()
                .map(|a| {
                    ArcDirection::parse(&a)
                        .map(|d| resolve_arc_direction(side, d).as_str().to_string())
                        .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))
                })
                .collect::<Result<Vec<_>, _>>()?;
            out.insert("arcs".to_string(), serde_json::json!(resolved));
        }

        Ok(Value::Object(out))
    }

    fn resolve_layers(input: &Value) -> ExecuteResult {
        let map = input
            .as_object()
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
        let side_val = map
            .get("side")
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", Some("/side".into())))?;
        let side = side(side_val)?;
        let stackup = map
            .get("stackup")
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", Some("/stackup".into())))?;
        let stackup = string_list(stackup)?;
        let selectors = map.get("selectors").ok_or_else(|| {
            TargetError::new("schema", "SCHEMA_INVALID", Some("/selectors".into()))
        })?;
        let selectors = string_list(selectors)?;

        let resolved = selectors
            .iter()
            .map(|s| resolve_layer(s, side))
            .collect::<Vec<_>>();

        let mut out = serde_json::Map::new();
        out.insert("resolved".to_string(), serde_json::json!(resolved));

        if let Some(span) = map.get("span") {
            let span_obj = span
                .as_object()
                .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
            let from = span_obj
                .get("from")
                .and_then(Value::as_str)
                .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
            let to = span_obj
                .get("to")
                .and_then(Value::as_str)
                .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
            out.insert(
                "span".to_string(),
                serde_json::json!(expand_pth_span(from, to, &stackup)),
            );
        }

        Ok(Value::Object(out))
    }

    fn resolve_binding(input: &Value) -> ExecuteResult {
        use okpcb_contracts::wire::{CircuitPart, Footprint, Net, PartType};

        let map = input
            .as_object()
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", None))?;
        let part_type: PartType = map
            .get("part_type")
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", Some("/part_type".into())))
            .and_then(|v| {
                serde_json::from_value(v.clone()).map_err(|_| {
                    TargetError::new("schema", "SCHEMA_INVALID", Some("/part_type".into()))
                })
            })?;
        let footprint: Footprint = map
            .get("footprint")
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", Some("/footprint".into())))
            .and_then(|v| {
                serde_json::from_value(v.clone()).map_err(|_| {
                    TargetError::new("schema", "SCHEMA_INVALID", Some("/footprint".into()))
                })
            })?;
        let circuit_part: CircuitPart = map
            .get("circuit_part")
            .ok_or_else(|| {
                TargetError::new("schema", "SCHEMA_INVALID", Some("/circuit_part".into()))
            })
            .and_then(|v| {
                serde_json::from_value(v.clone()).map_err(|_| {
                    TargetError::new("schema", "SCHEMA_INVALID", Some("/circuit_part".into()))
                })
            })?;
        let net: Net = map
            .get("net")
            .ok_or_else(|| TargetError::new("schema", "SCHEMA_INVALID", Some("/net".into())))
            .and_then(|v| {
                serde_json::from_value(v.clone())
                    .map_err(|_| TargetError::new("schema", "SCHEMA_INVALID", Some("/net".into())))
            })?;

        match okpcb_core::assets::binding::resolve_binding(
            &part_type,
            &footprint,
            &circuit_part,
            &net,
        ) {
            Ok(resolved) => {
                let endpoints: Vec<Value> = resolved
                    .endpoints
                    .iter()
                    .map(|e| {
                        serde_json::json!({
                            "pin_number": e.pin_number,
                            "pad_numbers": e.pad_numbers,
                            "net_id": e.net_id,
                        })
                    })
                    .collect();
                Ok(serde_json::json!({
                    "endpoints": endpoints,
                    "mechanical_pads": resolved.mechanical_pads,
                }))
            }
            Err(e) => Err(TargetError::new("semantic", e.code(), Some(e.path()))),
        }
    }
}

impl ConformanceTarget for CoreTarget {
    fn name(&self) -> &str {
        "core"
    }

    fn capabilities(&self) -> &[Capability] {
        &Self::SUPPORTED
    }

    fn execute(&self, _fixture_id: &str, capability: Capability, input: &Value) -> ExecuteResult {
        match capability {
            Capability::NormalizeAngle => Self::normalize_angle(input),
            Capability::TransformGeometry => Self::transform_geometry(input),
            Capability::ResolveLayers => Self::resolve_layers(input),
            Capability::ResolveBinding => Self::resolve_binding(input),
            other => Err(TargetError::new(
                "semantic",
                "CAPABILITY_UNSUPPORTED",
                Some(format!("/capability/{other}")),
            )),
        }
    }
}
