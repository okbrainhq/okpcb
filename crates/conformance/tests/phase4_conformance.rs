//! Phase 4 conformance suite integration test.

mod support;

use okpcb_conformance::phase4::{discover, runner};

use support::phase4_fixtures_dir;

#[test]
fn phase4_fixtures_run_green() {
    let set = discover::load(&phase4_fixtures_dir()).expect("load");
    let report = runner::run(&set).expect("run");
    assert!(
        report.is_green(),
        "{}",
        report
            .results
            .iter()
            .filter(|r| r.status == okpcb_conformance::report::Status::Failed)
            .map(|r| format!("  {}: {}", r.id, r.message.clone().unwrap_or_default()))
            .collect::<Vec<_>>()
            .join("\n")
    );
}
