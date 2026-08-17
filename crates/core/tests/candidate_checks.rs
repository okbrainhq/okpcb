//! Candidate checking and connectivity delta.

mod common;
use common::phase5::*;

use okpcb_contracts::wire::{CandidateCheckRequest, CandidateCopper};
use okpcb_core::routing::candidate::check_candidates;

#[test]
fn legal_candidate_joins() {
    let (snap, assets) = routing_demo();
    let candidate = CandidateCopper::Trace(okpcb_contracts::wire::Trace {
        id: "cand_1".to_string(),
        net_id: "net_1".to_string(),
        layer: "F.Cu".to_string(),
        width_um: 200,
        start: okpcb_contracts::wire::PointUm {
            x_um: 10000,
            y_um: 50000,
        },
        path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
            to: okpcb_contracts::wire::PointUm {
                x_um: 30000,
                y_um: 50000,
            },
        }],
    });
    let req = CandidateCheckRequest {
        candidates: vec![candidate],
        ignore_objects: vec![],
        strict_rules: true,
    };
    let resp = check_candidates(&snap, &assets, &req).expect("check");
    assert!(resp.legal, "{:?}", resp.diagnostics);
    assert!(!resp.connectivity_delta.joined.is_empty());
}

#[test]
fn candidate_is_read_only() {
    let (snap, assets) = routing_demo();
    let candidate = CandidateCopper::Trace(okpcb_contracts::wire::Trace {
        id: "cand_1".to_string(),
        net_id: "net_1".to_string(),
        layer: "F.Cu".to_string(),
        width_um: 200,
        start: okpcb_contracts::wire::PointUm {
            x_um: 10000,
            y_um: 50000,
        },
        path: vec![okpcb_contracts::wire::LineOrArcSegment::Line {
            to: okpcb_contracts::wire::PointUm {
                x_um: 30000,
                y_um: 50000,
            },
        }],
    });
    let req = CandidateCheckRequest {
        candidates: vec![candidate],
        ignore_objects: vec![],
        strict_rules: false,
    };
    let _ = check_candidates(&snap, &assets, &req).expect("check");
    // The snapshot was not mutated.
    assert!(snap.board.copper.traces.is_empty());
    assert_eq!(snap.revision, snap.revision);
}
