//! Phase 3 conformance suite integration test (plan §9).

mod support;

use okpcb_conformance::phase3::{discover, runner};
use okpcb_contracts::catalog::Catalog;

use support::phase3_fixtures_dir;

#[test]
fn phase3_fixtures_validate() {
    let set = discover::load(&phase3_fixtures_dir()).expect("load");
    let catalog = Catalog::load().expect("catalog");
    runner::validate(&set, &catalog).expect("validate");
    assert_eq!(set.len(), 9);
}

#[test]
fn phase3_fixtures_run_green() {
    let set = discover::load(&phase3_fixtures_dir()).expect("load");
    let report = runner::run(&set).expect("run");
    assert!(report.is_green(), "{}", format_failures(&report));
}

fn format_failures(report: &okpcb_conformance::report::Report) -> String {
    report
        .results
        .iter()
        .filter(|r| r.status == okpcb_conformance::report::Status::Failed)
        .map(|r| format!("  {}: {}", r.id, r.message.clone().unwrap_or_default()))
        .collect::<Vec<_>>()
        .join("\n")
}
