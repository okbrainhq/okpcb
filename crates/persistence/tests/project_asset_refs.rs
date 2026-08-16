//! Project asset-reference head index (plan §3.7, §10).

mod common;

use common::{add_net_class_op, add_net_op, add_part_op, envelope, repo, seed_assets};

#[test]
fn commit_synchronizes_project_asset_refs() {
    let repo = repo();
    repo.create_project("P").expect("create");
    let pt = seed_assets(&repo);

    repo.commit(
        "proj_000000",
        &envelope(
            "op_1",
            0,
            false,
            vec![
                add_net_class_op("nc"),
                add_part_op("p1", "U1", &pt),
                add_net_op("n1", "N1", vec![("p1", "1"), ("p1", "2")]),
            ],
        ),
    )
    .expect("commit");

    let rows = repo.project_asset_ref_rows("proj_000000").expect("rows");
    // Two rows: part_type + footprint, both for part p1.
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(
        rows.iter()
            .any(|(p, role, a)| p == "p1" && role == "part_type" && a == "pt_passive")
    );
    assert!(
        rows.iter()
            .any(|(p, role, a)| p == "p1" && role == "footprint" && a == "fp_two_pad")
    );
}

#[test]
fn failed_commit_leaves_refs_unchanged() {
    let repo = repo();
    repo.create_project("P").expect("create");
    let pt = seed_assets(&repo);

    // A commit that fails (duplicate reference) must not alter the ref index.
    let result = repo.commit(
        "proj_000000",
        &envelope(
            "op_bad",
            0,
            false,
            vec![
                add_net_class_op("nc"),
                add_part_op("p1", "U1", &pt),
                add_part_op("p2", "U1", &pt), // duplicate reference
            ],
        ),
    );
    assert!(result.is_err());

    let rows = repo.project_asset_ref_rows("proj_000000").expect("rows");
    assert!(rows.is_empty(), "{rows:?}");
}
