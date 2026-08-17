//! Phase 6 malformed-file rejection suite.

mod support;

use okpcb_conformance::phase6::{discover, runner};
use okpcb_conformance::report::Status;

use support::phase6_fixtures_dir;

#[test]
fn malformed_fixture_is_rejected() {
    let set = discover::load(&phase6_fixtures_dir()).expect("load");
    let report = runner::run(&set).expect("run");
    // The malformed_rejection case must pass (i.e. reject the malformed input).
    let malformed = report
        .results
        .iter()
        .find(|r| r.capability == "malformed_rejection")
        .expect("malformed fixture");
    assert_eq!(malformed.status, Status::Passed, "{:?}", malformed.message);
}
