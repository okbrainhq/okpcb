//! `okpcb-phase3-conformance` CLI — Phase 3 ERC and wiring-SVG conformance.

use std::collections::HashSet;
use std::path::PathBuf;

use okpcb_conformance::phase3::case::Phase3Capability;
use okpcb_conformance::phase3::{discover, runner};
use okpcb_conformance::report::{FixtureResult, Report, Status};
use okpcb_contracts::catalog::Catalog;

const USAGE: &str = "\
okpcb-phase3-conformance — OKPCB Phase 3 conformance harness

USAGE:
  okpcb-phase3-conformance validate  --fixtures <dir> [--report <path>]
  okpcb-phase3-conformance self-test --fixtures <dir> [--report <path>]
  okpcb-phase3-conformance run       --target phase3 --fixtures <dir>
                                     [--require <erc|wiring_svg>]... [--report <path>]
";

struct Cli {
    mode: String,
    fixtures: Option<PathBuf>,
    required: HashSet<Phase3Capability>,
    report: Option<PathBuf>,
}

fn parse_args(args: &[String]) -> Result<Cli, String> {
    if args.iter().any(|a| a == "-h" || a == "--help") || args.len() < 2 {
        return Err(USAGE.to_string());
    }
    let mut cli = Cli {
        mode: args[1].clone(),
        fixtures: None,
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
                let t = args.get(i).ok_or("--target needs a name")?;
                if t != "phase3" {
                    return Err(format!("unknown target `{t}` (only `phase3` is available)"));
                }
            }
            "--require" => {
                i += 1;
                let c = args.get(i).ok_or("--require needs a capability")?;
                let c = Phase3Capability::parse(c)
                    .ok_or_else(|| format!("unknown capability `{c}`"))?;
                cli.required.insert(c);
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

fn emit_report(report: &Report, cli: &Cli) -> Result<(), String> {
    if let Some(path) = &cli.report {
        let json = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn load(cli: &Cli) -> Result<discover::Phase3FixtureSet, String> {
    let dir = cli
        .fixtures
        .as_ref()
        .ok_or_else(|| "--fixtures is required".to_string())?;
    discover::load(dir).map_err(|e| e.to_string())
}

fn cmd_validate(cli: &Cli) -> Result<Report, String> {
    let set = load(cli)?;
    let catalog = Catalog::load().map_err(|e| e.to_string())?;
    runner::validate(&set, &catalog).map_err(|e| e.to_string())?;
    let mut report = Report::new("validate", None);
    for f in &set.fixtures {
        report.push(FixtureResult {
            id: f.case.id.clone(),
            capability: f.case.kind.to_string(),
            status: Status::Passed,
            message: None,
            required_by_build_item: 3,
            catalogued_only: false,
        });
    }
    Ok(report)
}

fn cmd_run(cli: &Cli) -> Result<Report, String> {
    let set = load(cli)?;
    let report = runner::run(&set).map_err(|e| e.to_string())?;
    if !report.is_green() {
        return Err(format!(
            "run failed:\n{}",
            report
                .results
                .iter()
                .filter(|r| r.status == Status::Failed)
                .map(|r| format!("  {}: {}", r.id, r.message.clone().unwrap_or_default()))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    Ok(report)
}

fn cmd_self_test(cli: &Cli) -> Result<Report, String> {
    let set = load(cli)?;
    let catalog = Catalog::load().map_err(|e| e.to_string())?;
    runner::validate(&set, &catalog).map_err(|e| e.to_string())?;
    cmd_run(cli)
}

fn print_report(report: &Report) {
    println!(
        "{}",
        serde_json::to_string_pretty(report).unwrap_or_else(|_| "{}".to_string())
    );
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
