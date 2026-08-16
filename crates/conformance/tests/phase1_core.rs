//! The Phase 1 core target passes all supported capabilities and skips (never
//! silently) the catalogued later capabilities.

mod support;

use std::collections::HashSet;

use okpcb_conformance::report::Status;
use okpcb_conformance::target::{Capability, ConformanceTarget, CoreTarget};
use okpcb_conformance::{discover, runner};
use support::fixtures_dir;

#[test]
fn core_target_passes_phase1_capabilities() {
    let set = discover::load(&fixtures_dir()).expect("load");
    let core = CoreTarget;
    let required: HashSet<Capability> = core.capabilities().iter().copied().collect();
    let report = runner::run(&set, &core, &required).expect("run");
    assert!(report.is_green(), "core target must pass: {report:?}");

    let supported = report
        .results
        .iter()
        .filter(|r| r.status == Status::Passed)
        .count();
    assert_eq!(supported, 16, "16 Phase 1 + binding fixtures must pass");

    let skipped = report
        .results
        .iter()
        .filter(|r| r.status == Status::Skipped)
        .count();
    assert_eq!(skipped, 48, "48 later fixtures must be catalogued");
}

#[test]
fn required_capability_missing_fails() {
    let set = discover::load(&fixtures_dir()).expect("load");
    let core = CoreTarget;
    // `resolve_footprint` is catalogued but not implemented by core; requiring
    // it must fail rather than skip.
    let mut required = HashSet::new();
    required.insert(Capability::ResolveFootprint);
    let result = runner::run(&set, &core, &required);
    assert!(
        result.is_err(),
        "missing capability must fail when required"
    );
}
