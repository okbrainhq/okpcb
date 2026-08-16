//! Board-geometry mutation sentinels (plan §11.3). Each mutant must be killed
//! by its designated fixture: the mutated output must differ from the expected.

mod support;

use okpcb_conformance::compare::compare;
use okpcb_conformance::phase4::{discover, target};
use okpcb_conformance::report::Report;
use serde_json::Value;

use support::phase4_fixtures_dir;
use support::phase4_mutants;

type Mutant = fn(&Value) -> Value;

fn fixture_by_id<'a>(set: &'a discover::Phase4FixtureSet, id: &str) -> &'a discover::Phase4Fixture {
    set.fixtures
        .iter()
        .find(|f| f.case.id == id)
        .unwrap_or_else(|| panic!("missing fixture {id}"))
}

fn is_killed(mutant: Mutant, fixture: &discover::Phase4Fixture) -> bool {
    let real = target::execute(&fixture.case).expect("execute");
    let target::Phase4Output::Json(real) = real else {
        panic!("expected JSON output");
    };
    let mutated = mutant(&real);
    let expected = fixture.case.expect.as_ref().expect("expect block");
    compare(&mutated, expected).is_err()
}

#[test]
fn every_phase4_mutant_is_killed() {
    let set = discover::load(&phase4_fixtures_dir()).expect("load");

    let mutants: Vec<(&str, Mutant, &str)> = vec![
        (
            "mirror-local-y",
            phase4_mutants::mirror_local_y,
            "footprint.smd-back",
        ),
        (
            "rectangle-only-rotated-bounds",
            phase4_mutants::axis_aligned_bounds,
            "footprint.smd-back",
        ),
        (
            "reverse-pth-span",
            phase4_mutants::reverse_pth_span,
            "footprint.pth-four-layer",
        ),
    ];

    let mut report = Report::new("self-test", None);
    for (name, mutant, designated) in mutants {
        let fixture = fixture_by_id(&set, designated);
        let killed = is_killed(mutant, fixture);
        report.push(okpcb_conformance::report::FixtureResult {
            id: format!("mutant.{name}"),
            capability: "footprint_geometry".to_string(),
            status: if killed {
                okpcb_conformance::report::Status::Passed
            } else {
                okpcb_conformance::report::Status::Failed
            },
            message: Some(if killed {
                format!("killed by `{designated}`")
            } else {
                format!("not killed by `{designated}`")
            }),
            required_by_build_item: 4,
            catalogued_only: false,
        });
    }

    assert!(
        report.is_green(),
        "a mutant escaped detection:\n{}",
        report
            .results
            .iter()
            .filter(|r| r.status == okpcb_conformance::report::Status::Failed)
            .map(|r| format!("  {}: {}", r.id, r.message.clone().unwrap_or_default()))
            .collect::<Vec<_>>()
            .join("\n")
    );
}
