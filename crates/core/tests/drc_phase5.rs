//! DRC engine tests.

mod common;
use common::phase5::*;

use okpcb_core::analysis::build::build_model;
use okpcb_core::checks::drc::evaluate_drc;

fn codes(
    snap: &okpcb_contracts::wire::ProjectSnapshot,
    assets: &okpcb_core::assets::catalog::AssetCatalog,
) -> Vec<String> {
    let model = build_model(snap, assets).expect("model");
    let drc = evaluate_drc(snap, &model);
    drc.errors.iter().map(|d| d.code.clone()).collect()
}

#[test]
fn track_width_rule() {
    let (mut snap, assets) = routing_demo();
    add_trace_op(
        &mut snap,
        "trace_thin",
        "net_1",
        "F.Cu",
        100,
        (10000, 50000),
        vec![(30000, 50000)],
        &assets,
    );
    assert!(codes(&snap, &assets).contains(&"DRC_TRACK_WIDTH".to_string()));
}

#[test]
fn same_net_clearance_is_exempt() {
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
    let c = codes(&snap, &assets);
    assert!(!c.contains(&"DRC_CLEARANCE".to_string()), "{c:?}");
}

#[test]
fn via_diameter_and_drill_rules() {
    let (mut snap, assets) = routing_demo();
    add_via_op(
        &mut snap,
        "via_small",
        "net_1",
        20000,
        55000,
        400,
        200,
        &assets,
    );
    let c = codes(&snap, &assets);
    assert!(c.contains(&"DRC_VIA_DIAMETER".to_string()), "{c:?}");
    assert!(c.contains(&"DRC_VIA_DRILL".to_string()), "{c:?}");
}
