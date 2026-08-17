//! Zone intent vs. explicit region semantics.

mod common;
use common::phase5::*;

use okpcb_core::analysis::build::build_model;
use okpcb_core::connectivity::connectivity_response;

#[test]
fn zone_intent_never_connects() {
    let (mut snap, assets) = routing_demo();
    let zone = okpcb_contracts::wire::ZoneIntent {
        id: "zone_1".to_string(),
        net_id: "net_1".to_string(),
        layer: "F.Cu".to_string(),
        boundary: okpcb_contracts::wire::PolygonUm {
            rings: vec![vec![
                okpcb_contracts::wire::PointUm {
                    x_um: 9000,
                    y_um: 49000,
                },
                okpcb_contracts::wire::PointUm {
                    x_um: 31000,
                    y_um: 49000,
                },
                okpcb_contracts::wire::PointUm {
                    x_um: 31000,
                    y_um: 51000,
                },
                okpcb_contracts::wire::PointUm {
                    x_um: 9000,
                    y_um: 51000,
                },
            ]],
        },
        clearance_um: 200,
        priority: 0,
        thermal: okpcb_contracts::wire::ZoneThermal::Solid,
    };
    let env = okpcb_contracts::wire::OperationEnvelope {
        op_id: "op".to_string(),
        author: "a".to_string(),
        expected_revision: snap.revision,
        strict_drc: false,
        operations: vec![okpcb_contracts::wire::Operation::AddZoneIntent { zone_intent: zone }],
    };
    snap = okpcb_core::reducer::reduce_batch(&snap, &env, &assets)
        .expect("add zone")
        .snapshot;

    let model = build_model(&snap, &assets).expect("model");
    let resp = connectivity_response(&snap, &assets, &model, "net_1").expect("resp");
    assert!(!resp.complete, "zone intent must not close an airwire");
}

#[test]
fn region_connects() {
    let (mut snap, assets) = routing_demo();
    add_region_op(
        &mut snap,
        "region_1",
        "net_1",
        "F.Cu",
        vec![vec![
            (9000, 49000),
            (31000, 49000),
            (31000, 51000),
            (9000, 51000),
        ]],
        &assets,
    );
    let model = build_model(&snap, &assets).expect("model");
    let resp = connectivity_response(&snap, &assets, &model, "net_1").expect("resp");
    assert!(resp.complete, "authored region must connect the pads");
}
