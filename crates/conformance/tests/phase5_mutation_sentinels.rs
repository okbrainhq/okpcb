//! Phase 5 mutation sentinels: each mutant must be killed by its designated
//! fixture (the mutated output must differ from the expected).

mod support;

use okpcb_conformance::compare::compare;
use okpcb_conformance::phase5::{discover, target};
use okpcb_conformance::report::{Report, Status};
use serde_json::Value;

use support::phase5_fixtures_dir;
use support::phase5_mutants;

type Mutant = fn(&Value) -> Value;

fn fixture_by_id<'a>(set: &'a discover::Phase5FixtureSet, id: &str) -> &'a discover::Phase5Fixture {
    set.fixtures
        .iter()
        .find(|f| f.case.id == id)
        .unwrap_or_else(|| panic!("missing fixture {id}"))
}

fn is_killed(mutant: Mutant, fixture: &discover::Phase5Fixture) -> bool {
    let real = target::execute(&fixture.case).expect("execute");
    let mutated = mutant(&real);
    let expected = fixture.case.expect.as_ref().expect("expect block");
    compare(&mutated, expected).is_err()
}

#[test]
fn every_phase5_mutant_is_killed() {
    let set = discover::load(&phase5_fixtures_dir()).expect("load");

    let mutants: Vec<(&str, Mutant, &str)> = vec![
        (
            "use-lt-for-contact",
            phase5_mutants::use_lt_for_contact,
            "geometry.boundary-touch",
        ),
        (
            "gap-as-contact",
            phase5_mutants::gap_as_contact,
            "geometry.one-um-gap",
        ),
        (
            "ignore-region-holes",
            phase5_mutants::ignore_region_holes,
            "geometry.region-hole-excludes",
        ),
        (
            "treat-zone-intent-as-copper",
            phase5_mutants::treat_zone_intent_as_copper,
            "zones.intent-never-connects",
        ),
        (
            "same-net-clearance-error",
            phase5_mutants::same_net_clearance_error,
            "drc.same-net-exempt",
        ),
    ];

    let mut report = Report::new("self-test", None);
    for (name, mutant, designated) in mutants {
        let fixture = fixture_by_id(&set, designated);
        let killed = is_killed(mutant, fixture);
        report.push(okpcb_conformance::report::FixtureResult {
            id: format!("mutant.{name}"),
            capability: "phase5".to_string(),
            status: if killed {
                Status::Passed
            } else {
                Status::Failed
            },
            message: Some(if killed {
                format!("killed by `{designated}`")
            } else {
                format!("not killed by `{designated}`")
            }),
            required_by_build_item: 5,
            catalogued_only: false,
        });
    }

    assert!(
        report.is_green(),
        "a mutant escaped detection:\n{}",
        report
            .results
            .iter()
            .filter(|r| r.status == Status::Failed)
            .map(|r| format!("  {}: {}", r.id, r.message.clone().unwrap_or_default()))
            .collect::<Vec<_>>()
            .join("\n")
    );
}
