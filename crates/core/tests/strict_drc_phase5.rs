//! Strict-DRC error-ID delta at the core level.

mod common;
use common::phase5::*;

use okpcb_core::analysis::build::build_model;
use okpcb_core::checks::drc::evaluate_drc;

fn drc_error_ids(
    snap: &okpcb_contracts::wire::ProjectSnapshot,
    assets: &okpcb_core::assets::catalog::AssetCatalog,
) -> std::collections::BTreeSet<String> {
    let model = build_model(snap, assets).expect("model");
    let drc = evaluate_drc(snap, &model);
    drc.errors.iter().map(|d| d.id.clone()).collect()
}

#[test]
fn new_drc_error_is_identifiable() {
    let (mut snap, assets) = routing_demo();
    let pre = drc_error_ids(&snap, &assets);
    assert!(pre.is_empty(), "clean board has no DRC errors: {pre:?}");

    // Add a 100 um trace (below the 200 um minimum).
    add_trace_op(
        &mut snap,
        "thin",
        "net_1",
        "F.Cu",
        100,
        (10000, 60000),
        vec![(20000, 60000)],
        &assets,
    );
    let post = drc_error_ids(&snap, &assets);
    let new_errors: Vec<_> = post.difference(&pre).collect();
    assert!(!new_errors.is_empty(), "new DRC error must appear");
}
