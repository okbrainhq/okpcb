//! Phase 6 mutation sentinels: each named semantic defect must be killed by the
//! independent checker.

mod support;

use support::phase6_mutants;

/// Mutate the CPL CSV by flipping the sign of `Mid Y` values.
fn flip_cpl_y(cpl: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(&cpl[3..]); // strip BOM
    let mut out = Vec::new();
    out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    for line in text.split("\r\n") {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() == 7 && fields[0] != "Designator" {
            let y = fields[2];
            let flipped = if let Some(rest) = y.strip_prefix('-') {
                rest.to_string()
            } else {
                format!("-{y}")
            };
            out.extend_from_slice(
                format!(
                    "{},{},{},{},{},{},{}\r\n",
                    fields[0], fields[1], flipped, fields[3], fields[4], fields[5], fields[6]
                )
                .as_bytes(),
            );
            continue;
        }
        out.extend_from_slice(line.as_bytes());
        out.extend_from_slice(b"\r\n");
    }
    out
}

#[test]
fn flip_cpl_y_is_killed() {
    let (bom, cpl, zip) = phase6_mutants::emit();
    let mutated = flip_cpl_y(&cpl);
    let report = phase6_mutants::check(&bom, &mutated, &zip);
    assert!(
        report.has_errors(),
        "flipped CPL Y must be detected: {:?}",
        report.errors.iter().map(|d| &d.code).collect::<Vec<_>>()
    );
}

#[test]
fn include_dnp_in_bom_is_killed() {
    // Add a DNP row (R3) to the BOM; designator-set mismatch must be detected.
    let (bom, cpl, zip) = phase6_mutants::emit();
    let text = String::from_utf8_lossy(&bom[3..]);
    let mut mutated = Vec::new();
    mutated.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    mutated.extend_from_slice(text.as_bytes());
    mutated.extend_from_slice(b"R3,AsmDemo-4Pad,1,1k,C22222\r\n");
    let report = phase6_mutants::check(&mutated, &cpl, &zip);
    assert!(report.has_errors(), "DNP row in BOM must be detected");
}

#[test]
fn merge_pth_npth_is_killed() {
    // Remove the NPTH drill member from the ZIP by rebuilding a zip that lacks it.
    let (bom, cpl, zip) = phase6_mutants::emit();
    let members = okpcb_fab_check::source::parse_zip(&zip).expect("zip");
    let filtered: Vec<_> = members
        .into_iter()
        .filter(|(n, _)| !n.ends_with("-NPTH.drl"))
        .collect();
    let mut zip_members = Vec::new();
    for (n, b) in filtered {
        zip_members.push(okpcb_fab::ZipMember { name: n, bytes: b });
    }
    let mutated = okpcb_fab::build_zip(&zip_members).expect("build");
    let report = phase6_mutants::check(&bom, &cpl, &mutated);
    assert!(report.has_errors(), "missing NPTH file must be detected");
}

#[test]
fn thin_trace_is_killed() {
    // The checker catches a sub-minimum trace width (100um < 200um).
    let mut snap = phase6_mutants::snapshot();
    snap.board.copper.traces[0].width_um = 100;
    let input = okpcb_fab::build_export_input(&snap, &phase6_mutants::catalog()).unwrap();
    let b = okpcb_fab::emit_all(&input).unwrap();
    let report = okpcb_fab_check::check_fab_set(
        &snap,
        &phase6_mutants::raw_assets(),
        &b.gerber_zip,
        &b.bom,
        &b.cpl,
    )
    .unwrap();
    assert!(
        report.errors.iter().any(|d| d.code == "FAB_CAM_WIDTH"),
        "thin trace must be flagged"
    );
}
