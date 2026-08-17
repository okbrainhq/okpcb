//! Clearance query tests.

mod common;
use common::phase5::*;

use okpcb_contracts::wire::{ClearanceProbe, PointUm};
use okpcb_core::analysis::build::build_model;
use okpcb_core::routing::clearance::clearance;

#[test]
fn point_clearance_to_trace() {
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

    let resp = clearance(
        &snap,
        &model,
        &ClearanceProbe::Point {
            at: PointUm {
                x_um: 20000,
                y_um: 51000,
            },
        },
        &["F.Cu".to_string()],
        200,
        None,
        &[],
    );
    assert!(resp.legal);
    assert_eq!(resp.actual_clearance_um, Some(900));
    assert_eq!(
        resp.nearest.as_ref().map(|n| n.object_ref.as_str()),
        Some("trace_1")
    );
}

#[test]
fn path_clearance_overlaps_trace() {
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

    // A path that crosses the trace.
    let resp = clearance(
        &snap,
        &model,
        &ClearanceProbe::Path {
            points: vec![
                PointUm {
                    x_um: 15000,
                    y_um: 49000,
                },
                PointUm {
                    x_um: 15000,
                    y_um: 51000,
                },
            ],
            width_um: 200,
        },
        &["F.Cu".to_string()],
        200,
        None,
        &[],
    );
    assert!(!resp.legal);
    assert_eq!(resp.actual_clearance_um, Some(0));
}
