//! JLCPCB-compatible CPL (pick-and-place) exporter (plan §6).

use std::collections::BTreeMap;

use crate::csv::writer::render_csv;
use crate::decimal::{MDEG_TO_DEG_3, UM_TO_MM_4, format_fixed_exact};
use crate::error::FabError;
use crate::profile::JlcpcbV1;
use crate::snapshot::FabExportInput;

/// The frozen CPL header (five standard JLCPCB fields plus two deterministic
/// informational columns required by OKPCB parse-back).
pub const CPL_HEADER: [&str; 7] = [
    "Designator",
    "Mid X",
    "Mid Y",
    "Rotation",
    "Layer",
    "Value",
    "Package",
];

fn side_token(side: &str) -> Result<&'static str, FabError> {
    match side {
        "F" => Ok("Top"),
        "B" => Ok("Bottom"),
        _ => Err(FabError::corruption("invalid placement side")),
    }
}

/// Emit the CPL CSV bytes.
///
/// Rows include every and only non-DNP circuit part, sorted by `(reference,
/// part_id)`. The placement origin (not any centroid) is the `Mid X/Mid Y` datum,
/// translated through the profile origin; rotation applies the side/offset
/// convention; layer is `Top`/`Bottom`.
pub fn emit_cpl(input: &FabExportInput) -> Result<Vec<u8>, FabError> {
    let mut placement_by_part: BTreeMap<&str, &crate::snapshot::PlacementRow> = BTreeMap::new();
    for p in &input.placements {
        placement_by_part.insert(&p.part_id, p);
    }

    let mut rows: Vec<(String, String, Vec<String>)> = Vec::new();
    for part in &input.parts {
        if part.dnp {
            continue;
        }
        let placement = placement_by_part
            .get(part.part_id.as_str())
            .ok_or_else(|| {
                FabError::new(
                    "FAB_PART_UNPLACED",
                    format!("part `{}` is not placed", part.part_id),
                )
            })?;

        let fab_pos = JlcpcbV1::board_to_fab(placement.position, input.origin);
        let mid_x = format_fixed_exact(fab_pos.x_um, UM_TO_MM_4.0, UM_TO_MM_4.1)?;
        let mid_y = format_fixed_exact(fab_pos.y_um, UM_TO_MM_4.0, UM_TO_MM_4.1)?;
        let rotation = JlcpcbV1::assembly_rotation_mdeg(
            placement.rotation_mdeg,
            &placement.side,
            part.rotation_offset_mdeg,
        );
        let rotation = format_fixed_exact(rotation, MDEG_TO_DEG_3.0, MDEG_TO_DEG_3.1)?;
        let layer = side_token(&placement.side)?;

        let key = (part.reference.clone(), part.part_id.clone());
        rows.push((
            part.reference.clone(),
            part.part_id.clone(),
            vec![
                part.reference.clone(),
                mid_x,
                mid_y,
                rotation,
                layer.to_string(),
                part.value.clone(),
                part.footprint_name.clone(),
            ],
        ));
        let _ = key;
    }

    rows.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let out_rows: Vec<Vec<String>> = rows.into_iter().map(|(_, _, r)| r).collect();
    Ok(render_csv(&CPL_HEADER, &out_rows))
}
