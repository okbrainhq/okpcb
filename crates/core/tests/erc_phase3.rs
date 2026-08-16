//! ERC engine tests — one test per stable code (plan §6).

mod common;

use okpcb_contracts::wire::{Circuit, Net, ProjectSnapshot};
use okpcb_core::checks::erc::evaluate_erc_full;
use okpcb_core::empty_project;

use common::{catalog_of, net, part, part_type_custom, part_type_passive, pin};

fn snapshot(
    parts: Vec<okpcb_contracts::wire::CircuitPart>,
    nets: Vec<Net>,
    nc: Vec<okpcb_contracts::wire::PinRef>,
) -> ProjectSnapshot {
    let mut snap = empty_project::new("proj_erc", "ERC");
    snap.circuit = Circuit {
        parts,
        nets,
        no_connects: nc,
        net_classes: Vec::new(),
    };
    snap
}

fn codes(
    snap: &ProjectSnapshot,
    catalog: &okpcb_core::assets::catalog::AssetCatalog,
) -> Vec<String> {
    let erc = evaluate_erc_full(snap, catalog);
    erc.errors.iter().map(|d| d.code.clone()).collect()
}

#[test]
fn undeclared_open_is_detected() {
    let pt = part_type_passive();
    let cat = catalog_of(std::slice::from_ref(&pt));
    // A two-pin part with no nets and no no-connects: both pins open.
    let snap = snapshot(vec![part("p1", "R1", &pt)], vec![], vec![]);
    let c = codes(&snap, &cat);
    assert_eq!(
        c.iter().filter(|c| *c == "ERC_PIN_UNDECLARED_OPEN").count(),
        2
    );
}

#[test]
fn single_pin_net_is_detected() {
    let pt = part_type_passive();
    let cat = catalog_of(std::slice::from_ref(&pt));
    let snap = snapshot(
        vec![part("p1", "R1", &pt)],
        vec![net("n1", "N1", vec![pin("p1", "1")])],
        vec![pin("p1", "2")],
    );
    let c = codes(&snap, &cat);
    assert!(c.contains(&"ERC_NET_SINGLE_PIN".to_string()), "{c:?}");
}

#[test]
fn output_output_conflict_is_detected() {
    let pt = part_type_custom(
        "pt_out",
        serde_json::json!([
            {"number": "1", "name": "1", "type": "output"},
            {"number": "2", "name": "2", "type": "output"}
        ]),
        serde_json::json!([
            {"pin_number": "1", "pad_numbers": ["1"]},
            {"pin_number": "2", "pad_numbers": ["2"]}
        ]),
    );
    let cat = catalog_of(std::slice::from_ref(&pt));
    let snap = snapshot(
        vec![part("u1", "U1", &pt), part("u2", "U2", &pt)],
        vec![net("n1", "N1", vec![pin("u1", "1"), pin("u2", "1")])],
        vec![pin("u1", "2"), pin("u2", "2")],
    );
    let c = codes(&snap, &cat);
    assert!(
        c.contains(&"ERC_OUTPUT_OUTPUT_CONFLICT".to_string()),
        "{c:?}"
    );
}

#[test]
fn duplicate_reference_is_detected() {
    let pt = part_type_custom(
        "pt_one",
        serde_json::json!([{"number": "1", "name": "1", "type": "passive"}]),
        serde_json::json!([{"pin_number": "1", "pad_numbers": ["1"]}]),
    );
    let cat = catalog_of(std::slice::from_ref(&pt));
    let snap = snapshot(
        vec![part("p1", "R1", &pt), part("p2", "R1", &pt)],
        vec![],
        vec![pin("p1", "1"), pin("p2", "1")],
    );
    let erc = evaluate_erc_full(&snap, &cat);
    let dupes: Vec<_> = erc
        .errors
        .iter()
        .filter(|d| d.code == "ERC_DUPLICATE_REFERENCE")
        .collect();
    assert_eq!(dupes.len(), 1, "one grouped diagnostic, got {dupes:?}");
}

#[test]
fn pin_pad_unresolved_is_detected() {
    // Pin 2 has no mapping entry.
    let pt = part_type_custom(
        "pt_partial",
        serde_json::json!([
            {"number": "1", "name": "1", "type": "passive"},
            {"number": "2", "name": "2", "type": "passive"}
        ]),
        serde_json::json!([{"pin_number": "1", "pad_numbers": ["1"]}]),
    );
    let cat = catalog_of(std::slice::from_ref(&pt));
    let snap = snapshot(vec![part("p1", "R1", &pt)], vec![], vec![pin("p1", "2")]);
    // pin 1 is open (no net/no-connect) and pin 2 is no-connected but unmapped.
    let c = codes(&snap, &cat);
    assert!(c.contains(&"ERC_PIN_PAD_UNRESOLVED".to_string()), "{c:?}");
}

#[test]
fn power_input_undriven_is_detected() {
    let pt_pw = part_type_custom(
        "pt_pw",
        serde_json::json!([
            {"number": "1", "name": "1", "type": "power_in"},
            {"number": "2", "name": "2", "type": "passive"}
        ]),
        serde_json::json!([
            {"pin_number": "1", "pad_numbers": ["1"]},
            {"pin_number": "2", "pad_numbers": ["2"]}
        ]),
    );
    let pt_r = part_type_custom(
        "pt_r",
        serde_json::json!([{"number": "1", "name": "1", "type": "passive"}]),
        serde_json::json!([{"pin_number": "1", "pad_numbers": ["1"]}]),
    );
    let cat = catalog_of(&[pt_pw.clone(), pt_r.clone()]);
    let snap = snapshot(
        vec![part("u1", "U1", &pt_pw), part("r1", "R1", &pt_r)],
        vec![net("n1", "N1", vec![pin("u1", "1"), pin("r1", "1")])],
        vec![pin("u1", "2")],
    );
    let c = codes(&snap, &cat);
    assert!(c.contains(&"ERC_POWER_INPUT_UNDRIVEN".to_string()), "{c:?}");
}

#[test]
fn power_output_conflict_is_detected() {
    let pt = part_type_custom(
        "pt_pw_out",
        serde_json::json!([
            {"number": "1", "name": "1", "type": "power_out"},
            {"number": "2", "name": "2", "type": "power_out"}
        ]),
        serde_json::json!([
            {"pin_number": "1", "pad_numbers": ["1"]},
            {"pin_number": "2", "pad_numbers": ["2"]}
        ]),
    );
    let cat = catalog_of(std::slice::from_ref(&pt));
    let snap = snapshot(
        vec![part("u1", "U1", &pt), part("u2", "U2", &pt)],
        vec![net("n1", "N1", vec![pin("u1", "1"), pin("u2", "1")])],
        vec![pin("u1", "2"), pin("u2", "2")],
    );
    let c = codes(&snap, &cat);
    assert!(
        c.contains(&"ERC_POWER_OUTPUT_CONFLICT".to_string()),
        "{c:?}"
    );
}

#[test]
fn no_connect_suppresses_open_only() {
    let pt = part_type_passive();
    let cat = catalog_of(std::slice::from_ref(&pt));
    let snap = snapshot(
        vec![part("p1", "R1", &pt)],
        vec![],
        vec![pin("p1", "1"), pin("p1", "2")],
    );
    let erc = evaluate_erc_full(&snap, &cat);
    assert_eq!(erc.status, "pass");
    assert!(erc.errors.is_empty());
}

#[test]
fn open_collector_does_not_falsely_conflict() {
    let pt = part_type_custom(
        "pt_oc",
        serde_json::json!([
            {"number": "1", "name": "1", "type": "open_collector"},
            {"number": "2", "name": "2", "type": "open_collector"}
        ]),
        serde_json::json!([
            {"pin_number": "1", "pad_numbers": ["1"]},
            {"pin_number": "2", "pad_numbers": ["2"]}
        ]),
    );
    let cat = catalog_of(std::slice::from_ref(&pt));
    let snap = snapshot(
        vec![part("u1", "U1", &pt), part("u2", "U2", &pt)],
        vec![net("n1", "N1", vec![pin("u1", "1"), pin("u2", "1")])],
        vec![pin("u1", "2"), pin("u2", "2")],
    );
    let c = codes(&snap, &cat);
    assert!(
        !c.contains(&"ERC_OUTPUT_OUTPUT_CONFLICT".to_string()),
        "{c:?}"
    );
}
