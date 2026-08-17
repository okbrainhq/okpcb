//! Phase 5 connectivity tests: trace-pad chains, opens, shorts, dangling copper.

mod common;
use common::phase5::*;

use okpcb_contracts::wire::Operation;
use okpcb_core::analysis::build::build_model;
use okpcb_core::connectivity::{compute_connectivity, connectivity_response};

#[test]
fn trace_bridges_two_pads_into_one_component() {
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
    let resp = connectivity_response(&snap, &assets, &model, "net_1").expect("resp");
    assert!(resp.complete, "net should be complete");
    assert_eq!(resp.components.len(), 1);
    assert_eq!(resp.remaining_endpoints.len(), 0);
    assert!(resp.shorts.is_empty());
}

#[test]
fn open_net_has_two_components() {
    let (snap, assets) = routing_demo();
    let model = build_model(&snap, &assets).expect("model");
    let resp = connectivity_response(&snap, &assets, &model, "net_1").expect("resp");
    assert!(!resp.complete);
    assert_eq!(resp.components.len(), 2);
    // The far endpoint (part_b.1) remains because its pad is outside the anchor
    // component (part_a's component).
    assert_eq!(resp.remaining_endpoints.len(), 1);
}

#[test]
fn short_between_different_nets_is_detected() {
    let fp = two_pad_footprint("fp_two", (0, 0), (3000, 0));
    let pt = part_type_1to1("pt_two", &fp, 2);
    let assets = catalog_with(std::slice::from_ref(&pt), std::slice::from_ref(&fp));
    let mut snap = configured_snapshot("proj_s");
    let pt_ref = okpcb_contracts::wire::AssetRef {
        id: pt["id"].as_str().unwrap().to_string(),
        version: pt["version"].as_u64().unwrap(),
        digest: pt["digest"].as_str().unwrap().to_string(),
    };

    let ops = vec![
        Operation::AddNetClass {
            net_class: net_class(),
        },
        Operation::AddPart {
            part: okpcb_contracts::wire::CircuitPart {
                id: "part_a".to_string(),
                reference: "R1".to_string(),
                value: "v".to_string(),
                part_type: pt_ref.clone(),
                package_variant_id: "pkg".to_string(),
            },
        },
        Operation::AddPart {
            part: okpcb_contracts::wire::CircuitPart {
                id: "part_b".to_string(),
                reference: "R2".to_string(),
                value: "v".to_string(),
                part_type: pt_ref.clone(),
                package_variant_id: "pkg".to_string(),
            },
        },
        Operation::AddNet {
            net: net("net_1", "NET_1", vec![pin("part_a", "1")]),
        },
        Operation::AddNet {
            net: net("net_2", "NET_2", vec![pin("part_b", "1")]),
        },
    ];
    let env = okpcb_contracts::wire::OperationEnvelope {
        op_id: "op".to_string(),
        author: "a".to_string(),
        expected_revision: snap.revision,
        strict_drc: false,
        operations: ops,
    };
    snap = okpcb_core::reducer::reduce_batch(&snap, &env, &assets)
        .expect("circuit")
        .snapshot;
    place(&mut snap, "part_a", 0, 0, &assets);
    place(&mut snap, "part_b", 0, 0, &assets); // same position → pads overlap

    let model = build_model(&snap, &assets).expect("model");
    let result = compute_connectivity(&snap, &model);
    assert_eq!(result.shorts.len(), 1);
    assert_eq!(
        result.shorts[0].net_ids,
        vec!["net_1".to_string(), "net_2".to_string()]
    );
}

#[test]
fn boundary_touch_connects_but_one_um_gap_does_not() {
    // Two traces whose round caps touch exactly at a point vs. leave a 1 um gap.
    let (mut snap, assets) = routing_demo();
    // part_a pad 1 at (0,0) diameter 600 (radius 300). Trace A ends at x=10000.
    // Trace B starts at x=10300 (touching: A cap radius 100 ends at 10100; B cap
    // radius 100 starts at 10200) -> gap. Use a touching pair instead:
    add_trace_op(
        &mut snap,
        "trace_a",
        "net_1",
        "F.Cu",
        200,
        (10000, 50000),
        vec![(20000, 50000)],
        &assets,
    );
    add_trace_op(
        &mut snap,
        "trace_b",
        "net_1",
        "F.Cu",
        200,
        (20200, 50000), // touches trace_a's round cap exactly
        vec![(30000, 50000)],
        &assets,
    );
    let model = build_model(&snap, &assets).expect("model");
    let resp = connectivity_response(&snap, &assets, &model, "net_1").expect("resp");
    assert!(resp.complete, "touching traces should connect");

    // Now introduce a 1 um gap.
    let (mut snap, assets) = routing_demo();
    add_trace_op(
        &mut snap,
        "trace_a",
        "net_1",
        "F.Cu",
        200,
        (10000, 50000),
        vec![(20000, 50000)],
        &assets,
    );
    add_trace_op(
        &mut snap,
        "trace_b",
        "net_1",
        "F.Cu",
        200,
        (20201, 50000), // 1 um gap between the round caps
        vec![(30000, 50000)],
        &assets,
    );
    let model = build_model(&snap, &assets).expect("model");
    let resp = connectivity_response(&snap, &assets, &model, "net_1").expect("resp");
    assert!(!resp.complete, "a 1 um gap must not connect");
    assert_eq!(
        resp.components.len(),
        2,
        "the two relevant components stay separate"
    );
}
