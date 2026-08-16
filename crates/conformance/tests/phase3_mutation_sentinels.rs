//! ERC mutation sentinels (plan §9.5). Each mutant must be killed by its named
//! fixture: its output must differ from the fixture's expected ERC.

mod support;

use okpcb_conformance::compare::compare;
use okpcb_conformance::phase3::{discover, runner};
use okpcb_conformance::report::Report;
use okpcb_contracts::wire::CheckSection;

use support::phase3_fixtures_dir;
use support::phase3_mutants;

type Mutant = fn(&CheckSection) -> CheckSection;

fn fixture_by_id<'a>(set: &'a discover::Phase3FixtureSet, id: &str) -> &'a discover::Phase3Fixture {
    set.fixtures
        .iter()
        .find(|f| f.case.id == id)
        .unwrap_or_else(|| panic!("missing fixture {id}"))
}

fn is_killed(mutant: Mutant, fixture: &discover::Phase3Fixture) -> bool {
    let real = runner::erc_for_fixture(fixture).expect("erc");
    let mutated = mutant(&real);
    let actual = serde_json::to_value(&mutated).expect("serialize");
    let expected = fixture
        .case
        .expect
        .as_ref()
        .and_then(|e| e.get("erc"))
        .expect("expect.erc");
    compare(&actual, expected).is_err()
}

#[test]
fn every_erc_mutant_is_killed() {
    let set = discover::load(&phase3_fixtures_dir()).expect("load");

    let mutants: Vec<(&str, Mutant, &str)> = vec![
        (
            "skip-unnetted-pins",
            phase3_mutants::skip_unnetted_pins,
            "open-pin",
        ),
        (
            "treat-single-pin-as-connected",
            phase3_mutants::treat_single_pin_as_connected,
            "single-pin-net",
        ),
        (
            "output-not-strong",
            phase3_mutants::output_not_strong,
            "shorted-output",
        ),
        (
            "ignore-duplicate-references",
            phase3_mutants::ignore_duplicate_references,
            "duplicate-reference",
        ),
        (
            "pin-number-equals-pad-number",
            phase3_mutants::pin_number_equals_pad_number,
            "missing-pin-pad-map",
        ),
        (
            "ignore-no-connect-set",
            phase3_mutants::ignore_no_connect_set,
            "no-connect-ok",
        ),
        (
            "power-in-as-input",
            phase3_mutants::power_in_as_input,
            "power-input-undriven",
        ),
        (
            "permit-multiple-power-out",
            phase3_mutants::permit_multiple_power_out,
            "power-output-conflict",
        ),
    ];

    let mut report = Report::new("self-test", None);
    for (name, mutant, designated) in mutants {
        let fixture = fixture_by_id(&set, designated);
        let killed = is_killed(mutant, fixture);
        report.push(okpcb_conformance::report::FixtureResult {
            id: format!("mutant.{name}"),
            capability: "erc".to_string(),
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
            required_by_build_item: 3,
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
