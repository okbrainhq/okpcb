//! Candidate copper checking (read-only): evaluate proposed trace/via/region
//! geometry against the board without persisting anything.

use okpcb_contracts::wire::{
    CandidateCheckRequest, CandidateCheckResponse, CandidateCopper, Collision, ConnectivityDelta,
    Diagnostic, ProjectSnapshot,
};

use crate::analysis::build::build_model;
use crate::analysis::model::BoardModel;
use crate::assets::catalog::AssetCatalog;
use crate::checks::drc::evaluate_drc;
use crate::connectivity::compute_connectivity;
use crate::geometry::shape2d::d2;

/// The DRC codes that map to candidate `collisions`.
const COLLISION_CODES: &[&str] = &[
    "DRC_CLEARANCE",
    "DRC_EDGE_CLEARANCE",
    "DRC_COPPER_OUTSIDE_BOARD",
    "DRC_COPPER_TO_HOLE",
    "DRC_HOLE_TO_HOLE",
];

fn candidate_ids(req: &CandidateCheckRequest) -> Vec<String> {
    req.candidates.iter().map(|c| c.id().to_string()).collect()
}

/// Build a candidate snapshot: remove ignored objects and add candidates.
fn candidate_snapshot(snapshot: &ProjectSnapshot, req: &CandidateCheckRequest) -> ProjectSnapshot {
    let mut snap = snapshot.clone();
    for ignored in &req.ignore_objects {
        snap.board.copper.traces.retain(|t| &t.id != ignored);
        snap.board.copper.vias.retain(|v| &v.id != ignored);
        snap.board.copper.regions.retain(|r| &r.id != ignored);
    }
    for candidate in &req.candidates {
        match candidate {
            CandidateCopper::Trace(t) => {
                if !snap.board.copper.traces.iter().any(|x| x.id == t.id) {
                    snap.board.copper.traces.push(t.clone());
                }
            }
            CandidateCopper::Via(v) => {
                if !snap.board.copper.vias.iter().any(|x| x.id == v.id) {
                    snap.board.copper.vias.push(v.clone());
                }
            }
            CandidateCopper::Region(r) => {
                if !snap.board.copper.regions.iter().any(|x| x.id == r.id) {
                    snap.board.copper.regions.push(r.clone());
                }
            }
        }
    }
    snap
}

fn diagnostics_delta(pre: &[Diagnostic], post: &[Diagnostic]) -> Vec<Diagnostic> {
    let pre_ids: std::collections::BTreeSet<&str> = pre.iter().map(|d| d.id.as_str()).collect();
    let mut added: Vec<Diagnostic> = post
        .iter()
        .filter(|d| !pre_ids.contains(d.id.as_str()))
        .cloned()
        .collect();
    added.sort_by(|a, b| a.id.cmp(&b.id));
    added
}

fn short_net_sets(model: &BoardModel, snapshot: &ProjectSnapshot) -> Vec<Vec<String>> {
    let result = compute_connectivity(snapshot, model);
    let mut sets: Vec<Vec<String>> = result.shorts.iter().map(|s| s.net_ids.clone()).collect();
    sets.sort();
    sets
}

/// Compute the connectivity delta (joined/split) from member-set relationships.
fn connectivity_delta(
    pre_snapshot: &ProjectSnapshot,
    pre_model: &BoardModel,
    post_snapshot: &ProjectSnapshot,
    post_model: &BoardModel,
) -> ConnectivityDelta {
    let pre = compute_connectivity(pre_snapshot, pre_model);
    let post = compute_connectivity(post_snapshot, post_model);

    // object_ref -> pre component id
    let mut pre_member: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for c in &pre.components {
        for o in &c.objects {
            pre_member.insert(o.clone(), c.id.clone());
        }
    }
    // object_ref -> post component id
    let mut post_member: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for c in &post.components {
        for o in &c.objects {
            post_member.insert(o.clone(), c.id.clone());
        }
    }

    // joined: post components receiving members from >= 2 pre components.
    let mut joined: Vec<Vec<String>> = Vec::new();
    for c in &post.components {
        let mut pre_ids: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for o in &c.objects {
            if let Some(pid) = pre_member.get(o) {
                pre_ids.insert(pid.clone());
            }
        }
        if pre_ids.len() >= 2 {
            joined.push(pre_ids.into_iter().collect());
        }
    }

    // split: pre components whose surviving members reach >= 2 post components.
    let mut split: Vec<Vec<String>> = Vec::new();
    for c in &pre.components {
        let mut post_ids: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for o in &c.objects {
            if let Some(pid) = post_member.get(o) {
                post_ids.insert(pid.clone());
            }
        }
        if post_ids.len() >= 2 {
            split.push(post_ids.into_iter().collect());
        }
    }

    joined.sort();
    split.sort();
    ConnectivityDelta { joined, split }
}

/// Check a candidate copper batch against the board (read-only).
pub fn check_candidates(
    snapshot: &ProjectSnapshot,
    assets: &AssetCatalog,
    req: &CandidateCheckRequest,
) -> Result<CandidateCheckResponse, String> {
    let pre_model = build_model(snapshot, assets)?;
    let post_snapshot = candidate_snapshot(snapshot, req);
    let post_model = build_model(&post_snapshot, assets)?;

    let pre_drc = evaluate_drc(snapshot, &pre_model);
    let post_drc = evaluate_drc(&post_snapshot, &post_model);

    let new_drc = diagnostics_delta(&pre_drc.errors, &post_drc.errors);
    let cand_ids = candidate_ids(req);

    // Collisions: candidate-involving clearance/edge/hole violations.
    let mut collisions: Vec<Collision> = Vec::new();
    for d in &post_drc.errors {
        if !COLLISION_CODES.contains(&d.code.as_str()) {
            continue;
        }
        if !d.objects.iter().any(|o| cand_ids.contains(o)) {
            continue;
        }
        if let Some(l) = &d.location {
            collisions.push(Collision {
                object_ref: d
                    .objects
                    .iter()
                    .find(|o| cand_ids.contains(o))
                    .cloned()
                    .unwrap_or_default(),
                layer: l.layer.clone().unwrap_or_default(),
                point: okpcb_contracts::wire::PointUm {
                    x_um: l.x_um,
                    y_um: l.y_um,
                },
            });
        }
    }
    collisions.sort_by(|a, b| {
        a.object_ref
            .cmp(&b.object_ref)
            .then_with(|| a.layer.cmp(&b.layer))
            .then_with(|| a.point.x_um.cmp(&b.point.x_um))
    });
    collisions
        .dedup_by(|a, b| a.object_ref == b.object_ref && a.layer == b.layer && a.point == b.point);

    // Diagnostics: only introduced/changed candidate-or-ignored diagnostics.
    let diagnostics: Vec<Diagnostic> = new_drc
        .iter()
        .filter(|d| {
            d.objects
                .iter()
                .any(|o| cand_ids.contains(o) || req.ignore_objects.iter().any(|i| i == o))
        })
        .cloned()
        .collect();

    // Shorts introduced.
    let pre_shorts = short_net_sets(&pre_model, snapshot);
    let post_shorts = short_net_sets(&post_model, &post_snapshot);
    let short_introduced = post_shorts.len() > pre_shorts.len();

    // Candidate-caused error DRC (for strict_rules).
    let candidate_error_drc = diagnostics
        .iter()
        .any(|d| d.objects.iter().any(|o| cand_ids.contains(o)));

    let legal =
        collisions.is_empty() && !short_introduced && !(req.strict_rules && candidate_error_drc);

    let delta = connectivity_delta(snapshot, &pre_model, &post_snapshot, &post_model);

    let _ = d2;
    Ok(CandidateCheckResponse {
        legal,
        collisions,
        diagnostics,
        connectivity_delta: delta,
    })
}
