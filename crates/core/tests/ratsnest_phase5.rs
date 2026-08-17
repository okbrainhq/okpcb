//! Ratsnest (minimum inter-component forest) tests.

mod common;
use common::phase5::*;

use okpcb_core::analysis::build::build_model;
use okpcb_core::routing::ratsnest::compute_ratsnest;

#[test]
fn open_net_produces_one_airwire() {
    let (snap, assets) = routing_demo();
    let model = build_model(&snap, &assets).expect("model");
    let airwires = compute_ratsnest(&snap, &assets, &model);
    assert_eq!(airwires.len(), 1);
    assert_eq!(airwires[0].net_id, "net_1");
    assert_eq!(airwires[0].length_um, 20000);
}

#[test]
fn complete_net_has_no_airwires() {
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
    let model = build_model(&snap, &assets).expect("model");
    let airwires = compute_ratsnest(&snap, &assets, &model);
    assert!(airwires.is_empty());
}
