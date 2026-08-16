//! Diagnostic identity stability (plan §6.7).

use okpcb_contracts::wire::{Measurement, ProjectSnapshot};
use okpcb_core::checks::diagnostic::{build_diagnostic, diagnostic_id};
use okpcb_core::checks::erc::{evaluate_erc, evaluate_erc_full};
use okpcb_core::reducer::ChangeSet;

fn count(name: &str, value: i64) -> Measurement {
    Measurement {
        name: name.to_string(),
        value,
        unit: "count".to_string(),
    }
}

#[test]
fn diagnostic_id_excludes_message() {
    let a = build_diagnostic(
        "ERC_X",
        &["obj1".to_string()],
        &[count("endpoint_count", 1)],
        "first wording".to_string(),
    );
    let b = build_diagnostic(
        "ERC_X",
        &["obj1".to_string()],
        &[count("endpoint_count", 1)],
        "completely different wording".to_string(),
    );
    assert_eq!(a.id, b.id);
}

#[test]
fn diagnostic_id_changes_with_objects() {
    let a = diagnostic_id("ERC_X", &["obj1".to_string()], &[count("c", 1)]);
    let b = diagnostic_id("ERC_X", &["obj2".to_string()], &[count("c", 1)]);
    assert_ne!(a, b);
}

#[test]
fn diagnostic_id_changes_with_measurements() {
    let a = diagnostic_id("ERC_X", &["obj1".to_string()], &[count("c", 1)]);
    let b = diagnostic_id("ERC_X", &["obj1".to_string()], &[count("c", 2)]);
    assert_ne!(a, b);
}

#[test]
fn object_and_measurement_order_do_not_change_id() {
    let a = diagnostic_id(
        "ERC_X",
        &["b".to_string(), "a".to_string()],
        &[count("c", 1)],
    );
    let b = diagnostic_id(
        "ERC_X",
        &["a".to_string(), "b".to_string()],
        &[count("c", 1)],
    );
    assert_eq!(a, b);
}

#[test]
fn full_evaluation_equals_incremental_hook() {
    let snap = okpcb_core::empty_project::new("proj_x", "X");
    let assets = okpcb_core::assets::catalog::AssetCatalog::new();
    let changes = ChangeSet::default();

    let full = evaluate_erc_full(&snap, &assets);
    let inc = evaluate_erc(None, &snap, &snap, &assets, &changes);
    assert_eq!(full, inc);

    let _: ProjectSnapshot = snap; // keep import used
}
