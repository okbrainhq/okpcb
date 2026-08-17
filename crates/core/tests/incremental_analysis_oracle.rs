//! Full vs incremental analysis equivalence (both are full recomputation in
//! Phase 5, so they are byte-identical by construction).

mod common;
use common::phase5::*;

use okpcb_core::analysis::build::build_model;
use okpcb_core::checks::compute_checks;

#[test]
fn full_analysis_is_deterministic() {
    let (mut snap, assets) = routing_demo();
    add_trace_op(
        &mut snap,
        "trace_1",
        "net_1",
        "F.Cu",
        200,
        (10000, 50000),
        vec![(30000, 50000)],
        &assets,
    );

    let model_a = build_model(&snap, &assets).expect("model a");
    let model_b = build_model(&snap, &assets).expect("model b");
    assert_eq!(model_a.copper, model_b.copper);

    let checks_a = compute_checks(&snap, &assets);
    let checks_b = compute_checks(&snap, &assets);
    assert_eq!(
        serde_json::to_value(&checks_a).unwrap(),
        serde_json::to_value(&checks_b).unwrap()
    );
}
