//! Intentional-misimplementation detection: every mutant is killed by its
//! designated fixture.

mod support;

use std::collections::HashSet;

use okpcb_conformance::discover;
use okpcb_conformance::report::Status;
use okpcb_conformance::runner;
use okpcb_conformance::target::{Capability, ConformanceTarget};
use support::fixtures_dir;
use support::mutants::{
    FlipAbsoluteTarget, MirrorYTarget, RelativeAllCopperTarget, ReversePthSpanTarget,
    RotateBeforeMirrorTarget, SignedRemainderTarget, TruncateTarget,
};

fn run_mutant(target: &dyn ConformanceTarget) -> Vec<(String, Status)> {
    let set = discover::load(&fixtures_dir()).expect("load");
    let supported: HashSet<Capability> = target.capabilities().iter().copied().collect();
    let report = runner::run(&set, target, &supported).expect("run");
    report
        .results
        .into_iter()
        .map(|r| (r.id, r.status))
        .collect()
}

fn assert_killed_by(target: &dyn ConformanceTarget, designated: &str) {
    let results = run_mutant(target);
    let status = results
        .iter()
        .find(|(id, _)| id == designated)
        .map(|(_, s)| *s)
        .unwrap_or(Status::Skipped);
    assert_eq!(
        status,
        Status::Failed,
        "mutant `{}` must be killed by `{designated}`",
        target.name()
    );
}

#[test]
fn mirror_local_y_is_killed_by_back_cardinals() {
    assert_killed_by(&MirrorYTarget, "transform.back.cardinals");
}

#[test]
fn rotate_before_mirror_is_killed_by_nonzero_origin_order() {
    assert_killed_by(&RotateBeforeMirrorTarget, "transform.nonzero-origin-order");
}

#[test]
fn truncate_rounding_is_killed_by_round_half_away() {
    assert_killed_by(&TruncateTarget, "transform.round-half-away");
}

#[test]
fn signed_remainder_is_killed_by_angle_normalization() {
    assert_killed_by(&SignedRemainderTarget, "transform.angle-normalization");
}

#[test]
fn flip_absolute_is_killed_by_absolute_layer_fixture() {
    assert_killed_by(&FlipAbsoluteTarget, "layers.absolute.back-unchanged");
}

#[test]
fn relative_all_copper_is_killed_by_relative_layer_fixture() {
    assert_killed_by(&RelativeAllCopperTarget, "layers.relative.front");
}

#[test]
fn reverse_pth_span_is_killed_by_pth_span_fixture() {
    assert_killed_by(&ReversePthSpanTarget, "layers.pth-span.back-unchanged");
}
