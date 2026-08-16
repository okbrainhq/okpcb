//! `okpcb-conformance` CLI.

use std::collections::HashSet;
use std::path::PathBuf;

use okpcb_conformance::discover;
use okpcb_conformance::report::{FixtureResult, Report, Status};
use okpcb_conformance::runner;
use okpcb_conformance::target::{Capability, ConformanceTarget, CoreTarget, TargetError};
use okpcb_contracts::catalog::Catalog;
use serde_json::Value;

const USAGE: &str = "\
okpcb-conformance — OKPCB v1 conformance fixture harness

USAGE:
  okpcb-conformance validate  --fixtures <dir> [--report <path>]
  okpcb-conformance self-test --fixtures <dir> [--report <path>]
  okpcb-conformance run       --target core --fixtures <dir>
                             [--require-capability <cap>]... [--report <path>]
  okpcb-conformance run       --actual-dir <dir> --fixtures <dir> [--report <path>]

MODES:
  validate   Schema-validate the manifest, every fixture input, and every
             expected result offline.
  self-test  Validate, then run the Phase 1 core target plus controlled
             intentional mutants to prove the harness detects failures.
  run        Execute fixtures against a target (or independently produced
             `<fixture-id>.actual.json` files) and compare results exactly.
";

struct Cli {
    mode: String,
    fixtures: Option<PathBuf>,
    target: Option<String>,
    actual_dir: Option<PathBuf>,
    required: HashSet<Capability>,
    report: Option<PathBuf>,
}

fn parse_args(args: &[String]) -> Result<Cli, String> {
    if args.iter().any(|a| a == "-h" || a == "--help") || args.len() < 2 {
        return Err(USAGE.to_string());
    }
    let mut cli = Cli {
        mode: args[1].clone(),
        fixtures: None,
        target: None,
        actual_dir: None,
        required: HashSet::new(),
        report: None,
    };
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--fixtures" => {
                i += 1;
                cli.fixtures = Some(PathBuf::from(args.get(i).ok_or("--fixtures needs a path")?));
            }
            "--target" => {
                i += 1;
                cli.target = Some(args.get(i).ok_or("--target needs a name")?.clone());
            }
            "--actual-dir" => {
                i += 1;
                cli.actual_dir = Some(PathBuf::from(
                    args.get(i).ok_or("--actual-dir needs a path")?,
                ));
            }
            "--require-capability" => {
                i += 1;
                let cap = args.get(i).ok_or("--require-capability needs a name")?;
                let cap =
                    Capability::parse(cap).ok_or_else(|| format!("unknown capability `{cap}`"))?;
                cli.required.insert(cap);
            }
            "--report" => {
                i += 1;
                cli.report = Some(PathBuf::from(args.get(i).ok_or("--report needs a path")?));
            }
            other => return Err(format!("unknown argument `{other}`\n\n{USAGE}")),
        }
        i += 1;
    }
    Ok(cli)
}

fn load_fixtures(cli: &Cli) -> Result<discover::FixtureSet, String> {
    let dir = cli
        .fixtures
        .as_ref()
        .ok_or_else(|| "--fixtures is required".to_string())?;
    discover::load(dir).map_err(|e| e.to_string())
}

fn emit_report(report: &Report, cli: &Cli) -> Result<(), String> {
    if let Some(path) = &cli.report {
        let json = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn cmd_validate(cli: &Cli) -> Result<Report, String> {
    let set = load_fixtures(cli)?;
    let catalog = Catalog::load().map_err(|e| e.to_string())?;
    runner::validate(&set, &catalog).map_err(|e| e.to_string())?;
    let mut report = Report::new("validate", None);
    for f in &set.fixtures {
        report.push(FixtureResult {
            id: f.id().to_string(),
            capability: f.capability().to_string(),
            status: Status::Passed,
            message: None,
            required_by_build_item: f.case.required_by_build_item,
            catalogued_only: false,
        });
    }
    Ok(report)
}

fn cmd_self_test(cli: &Cli) -> Result<Report, String> {
    let set = load_fixtures(cli)?;
    let catalog = Catalog::load().map_err(|e| e.to_string())?;
    runner::validate(&set, &catalog).map_err(|e| e.to_string())?;

    // Controlled passing outputs: the Phase 1 core target must pass every
    // fixture it supports.
    let core = CoreTarget;
    let supported: HashSet<Capability> = core.capabilities().iter().copied().collect();
    let pass_report = runner::run(&set, &core, &supported).map_err(|e| e.to_string())?;
    if !pass_report.is_green() {
        return Err(format!(
            "self-test: core target failed fixtures it supports:\n{}",
            format_failures(&pass_report)
        ));
    }

    // Intentional mutants: each must cause the harness to fail on at least one
    // designated fixture.
    let mutants: Vec<(&str, Box<dyn ConformanceTarget>, &str)> = vec![
        (
            "mirror-local-y",
            Box::new(MirrorYTarget),
            "transform.back.cardinals",
        ),
        (
            "rotate-before-mirror",
            Box::new(RotateBeforeMirrorTarget),
            "transform.nonzero-origin-order",
        ),
        (
            "truncate-rounding",
            Box::new(TruncateTarget),
            "transform.round-half-away",
        ),
        (
            "signed-remainder-angle",
            Box::new(SignedRemainderTarget),
            "transform.angle-normalization",
        ),
        (
            "flip-absolute-layer",
            Box::new(FlipAbsoluteTarget),
            "layers.absolute.back-unchanged",
        ),
        (
            "relative-is-all-copper",
            Box::new(RelativeAllCopperTarget),
            "layers.relative.front",
        ),
        (
            "reverse-pth-span",
            Box::new(ReversePthSpanTarget),
            "layers.pth-span.back-unchanged",
        ),
    ];

    let mut report = Report::new("self-test", None);
    for (name, mutant, designated) in mutants {
        let mutant_report =
            runner::run(&set, mutant.as_ref(), &supported).map_err(|e| e.to_string())?;
        let killed = mutant_report
            .results
            .iter()
            .any(|r| r.status == Status::Failed && r.id == designated);
        report.push(FixtureResult {
            id: format!("mutant.{name}"),
            capability: "self-test".to_string(),
            status: if killed {
                Status::Passed
            } else {
                Status::Failed
            },
            message: Some(if killed {
                format!("killed by `{designated}`")
            } else {
                format!("not killed by `{designated}`")
            }),
            required_by_build_item: 1,
            catalogued_only: false,
        });
    }

    if !report.is_green() {
        return Err(format!(
            "self-test: a mutant escaped detection:\n{}",
            format_failures(&report)
        ));
    }
    Ok(report)
}

fn cmd_run(cli: &Cli) -> Result<Report, String> {
    let set = load_fixtures(cli)?;
    if let Some(actual_dir) = &cli.actual_dir {
        return run_actual_dir(&set, actual_dir);
    }

    let target_name = cli.target.as_deref().unwrap_or("core");
    let target: Box<dyn ConformanceTarget> = match target_name {
        "core" => Box::new(CoreTarget),
        other => {
            return Err(format!(
                "unknown target `{other}` (only `core` is available)"
            ));
        }
    };
    let report = runner::run(&set, target.as_ref(), &cli.required).map_err(|e| e.to_string())?;
    if !report.is_green() {
        return Err(format!("run failed:\n{}", format_failures(&report)));
    }
    Ok(report)
}

fn run_actual_dir(
    set: &discover::FixtureSet,
    actual_dir: &std::path::Path,
) -> Result<Report, String> {
    let mut report = Report::new("run", Some("actual-dir"));
    for f in &set.fixtures {
        if !f.is_positive() {
            report.push(FixtureResult {
                id: f.id().to_string(),
                capability: f.capability().to_string(),
                status: Status::Skipped,
                message: Some("rejection fixtures have no actual-output file".to_string()),
                required_by_build_item: f.case.required_by_build_item,
                catalogued_only: true,
            });
            continue;
        }
        let path = actual_dir.join(format!("{}.actual.json", f.id()));
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read actual output for `{}`: {e}", f.id()))?;
        let actual: Value = serde_json::from_str(&text)
            .map_err(|e| format!("failed to parse actual output for `{}`: {e}", f.id()))?;
        let expected = f
            .case
            .expect
            .value
            .as_ref()
            .ok_or_else(|| format!("positive fixture `{}` missing expected value", f.id()))?;
        let status = match okpcb_conformance::compare::compare(&actual, expected) {
            Ok(()) => (Status::Passed, None),
            Err(diff) => (Status::Failed, Some(diff)),
        };
        report.push(FixtureResult {
            id: f.id().to_string(),
            capability: f.capability().to_string(),
            status: status.0,
            message: status.1,
            required_by_build_item: f.case.required_by_build_item,
            catalogued_only: false,
        });
    }
    Ok(report)
}

fn format_failures(report: &Report) -> String {
    report
        .results
        .iter()
        .filter(|r| r.status == Status::Failed)
        .map(|r| format!("  {}: {}", r.id, r.message.clone().unwrap_or_default()))
        .collect::<Vec<_>>()
        .join("\n")
}

fn print_report(report: &Report) {
    let json = serde_json::to_string_pretty(report).unwrap_or_else(|_| "{}".to_string());
    println!("{json}");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cli = match parse_args(&args) {
        Ok(cli) => cli,
        Err(msg) => {
            eprintln!("{msg}");
            std::process::exit(2);
        }
    };

    let result = match cli.mode.as_str() {
        "validate" => cmd_validate(&cli),
        "self-test" => cmd_self_test(&cli),
        "run" => cmd_run(&cli),
        other => Err(format!("unknown mode `{other}`\n\n{USAGE}")),
    };

    match result {
        Ok(report) => {
            if let Err(e) = emit_report(&report, &cli) {
                eprintln!("warning: {e}");
            }
            print_report(&report);
        }
        Err(msg) => {
            eprintln!("error: {msg}");
            std::process::exit(1);
        }
    }
}

// ---------------------------------------------------------------------------
// Intentional-misimplementation targets used by `self-test`.
// ---------------------------------------------------------------------------

use okpcb_core::layer::Side;
use okpcb_core::transform::{Q, cos_coef, rotate, sin_coef};
use okpcb_core::units::Point;

fn req_point(v: Option<&Value>) -> Result<Point, TargetError> {
    let obj = v
        .and_then(Value::as_object)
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

fn input_points(map: &serde_json::Map<String, Value>) -> Vec<Point> {
    map.get("points")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|p| req_point(Some(p)).ok()).collect())
        .unwrap_or_default()
}

fn transform_fields(map: &serde_json::Map<String, Value>) -> (Point, i64, Side, Point) {
    let position = req_point(map.get("position")).unwrap_or(Point::new(0, 0));
    let rotation = map.get("rotation").and_then(Value::as_i64).unwrap_or(0);
    let side = map
        .get("side")
        .and_then(Value::as_str)
        .and_then(Side::parse)
        .unwrap_or(Side::Front);
    let origin = map
        .get("origin")
        .map(|p| req_point(Some(p)).unwrap_or(Point::new(0, 0)))
        .unwrap_or(Point::new(0, 0));
    (position, rotation, side, origin)
}

fn points_json(points: Vec<Point>) -> Value {
    Value::Array(
        points
            .into_iter()
            .map(|p| serde_json::json!({ "x_um": p.x_um, "y_um": p.y_um }))
            .collect(),
    )
}

/// Mirrors local Y instead of X on back placements.
struct MirrorYTarget;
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
        let (position, rotation, side, origin) = transform_fields(map);
        let points = input_points(map);
        let world = points
            .into_iter()
            .map(|lp| {
                let lx = lp.x_um - origin.x_um;
                let ly = lp.y_um - origin.y_um;
                let (mx, my) = match side {
                    Side::Front => (lx, ly),
                    Side::Back => (lx, -ly), // wrong: mirror Y instead of X
                };
                let r = rotate(rotation, mx, my);
                Point::new(position.x_um + r.x_um, position.y_um + r.y_um)
            })
            .collect();
        Ok(serde_json::json!({ "points": points_json(world) }))
    }
}

/// Rotates before mirroring on back placements.
struct RotateBeforeMirrorTarget;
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
        let (position, rotation, side, origin) = transform_fields(map);
        let points = input_points(map);
        let world = points
            .into_iter()
            .map(|lp| {
                let lx = lp.x_um - origin.x_um;
                let ly = lp.y_um - origin.y_um;
                let r = rotate(rotation, lx, ly);
                match side {
                    Side::Front => Point::new(position.x_um + r.x_um, position.y_um + r.y_um),
                    // wrong: mirror after rotation instead of before
                    Side::Back => Point::new(position.x_um - r.x_um, position.y_um + r.y_um),
                }
            })
            .collect();
        Ok(serde_json::json!({ "points": points_json(world) }))
    }
}

/// Truncates instead of round-half-away.
struct TruncateTarget;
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
        let (position, rotation, side, origin) = transform_fields(map);
        let points = input_points(map);
        let world = points
            .into_iter()
            .map(|lp| {
                let lx = lp.x_um - origin.x_um;
                let ly = lp.y_um - origin.y_um;
                let (mx, my) = match side {
                    Side::Front => (lx, ly),
                    Side::Back => (-lx, ly),
                };
                let c = cos_coef(rotation) as i128;
                let s = sin_coef(rotation) as i128;
                let rx_num = (mx as i128) * c - (my as i128) * s;
                let ry_num = (mx as i128) * s + (my as i128) * c;
                // wrong: truncate toward zero instead of round-half-away
                let rx = rx_num / Q;
                let ry = ry_num / Q;
                Point::new(position.x_um + rx as i64, position.y_um + ry as i64)
            })
            .collect();
        Ok(serde_json::json!({ "points": points_json(world) }))
    }
}

/// Normalizes negative angles with signed (truncating) remainder.
struct SignedRemainderTarget;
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
            .map(|a| {
                let a = a.as_i64().unwrap_or(0);
                a % 360_000 // wrong: Rust `%` truncates toward zero
            })
            .collect();
        Ok(serde_json::json!({ "angles": out }))
    }
}

fn stackup_of(input: &Value) -> Vec<String> {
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

fn selectors_of(input: &Value) -> Vec<String> {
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

fn side_of(input: &Value) -> Side {
    input
        .get("side")
        .and_then(Value::as_str)
        .and_then(Side::parse)
        .unwrap_or(Side::Front)
}

/// Flips every absolute front/back layer.
struct FlipAbsoluteTarget;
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
        let side = side_of(input);
        let selectors = selectors_of(input);
        let resolved: Vec<String> = selectors
            .iter()
            .map(|s| {
                if let Some(rest) = s.strip_prefix("F.") {
                    format!("B.{rest}") // wrong: flips absolute front to back
                } else if let Some(rest) = s.strip_prefix("B.") {
                    format!("F.{rest}") // wrong: flips absolute back to front
                } else {
                    okpcb_core::layer::resolve_layer(s, side)
                }
            })
            .collect();
        let mut out = serde_json::json!({ "resolved": resolved });
        if let Some(span) = input.get("span") {
            let from = span.get("from").and_then(Value::as_str).unwrap_or("F.Cu");
            let to = span.get("to").and_then(Value::as_str).unwrap_or("B.Cu");
            let stackup = stackup_of(input);
            out["span"] = serde_json::json!(okpcb_core::layer::expand_pth_span(from, to, &stackup));
        }
        Ok(out)
    }
}

/// Treats `*.Cu` as every copper layer.
struct RelativeAllCopperTarget;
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
        let side = side_of(input);
        let selectors = selectors_of(input);
        let stackup = stackup_of(input);
        let resolved: Vec<Value> = selectors
            .iter()
            .map(|s| {
                if s == "*.Cu" {
                    serde_json::json!(stackup) // wrong: relative -> all copper
                } else {
                    serde_json::json!(okpcb_core::layer::resolve_layer(s, side))
                }
            })
            .collect();
        Ok(serde_json::json!({ "resolved": resolved }))
    }
}

/// Reverses a PTH physical span on back placement.
struct ReversePthSpanTarget;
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
        let side = side_of(input);
        let selectors = selectors_of(input);
        let stackup = stackup_of(input);
        let resolved: Vec<String> = selectors
            .iter()
            .map(|s| okpcb_core::layer::resolve_layer(s, side))
            .collect();
        let mut out = serde_json::json!({ "resolved": resolved });
        if input.get("span").is_some() {
            let mut expanded = okpcb_core::layer::expand_pth_span("F.Cu", "B.Cu", &stackup);
            if side == Side::Back {
                expanded.reverse(); // wrong: reverses the physical span
            }
            out["span"] = serde_json::json!(expanded);
        }
        Ok(out)
    }
}
