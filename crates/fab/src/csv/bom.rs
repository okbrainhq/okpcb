//! JLCPCB-compatible BOM exporter (plan §5).

use std::collections::BTreeMap;

use crate::csv::writer::render_csv;
use crate::error::FabError;
use crate::snapshot::FabExportInput;

/// The frozen BOM header.
pub const BOM_HEADER: [&str; 5] = [
    "Designator",
    "Footprint",
    "Quantity",
    "Value",
    "LCSC Part #",
];

/// Emit the BOM CSV bytes.
///
/// Non-DNP parts are grouped by the exact tuple `(footprint_name, value,
/// lcsc_part_or_empty)`, references within a group are bytewise sorted and
/// comma-space joined, and groups are sorted by `(smallest_reference,
/// footprint_name, value, lcsc)`. DNP parts are omitted entirely.
pub fn emit_bom(input: &FabExportInput) -> Result<Vec<u8>, FabError> {
    // (footprint, value, lcsc) -> references
    let mut groups: BTreeMap<(String, String, String), Vec<String>> = BTreeMap::new();
    for part in &input.parts {
        if part.dnp {
            continue;
        }
        let lcsc = part.lcsc_part.clone().unwrap_or_default();
        groups
            .entry((part.footprint_name.clone(), part.value.clone(), lcsc))
            .or_default()
            .push(part.reference.clone());
    }

    // Sort references within each group bytewise.
    let mut groups: Vec<((String, String, String), Vec<String>)> = groups.into_iter().collect();
    for (_, refs) in &mut groups {
        refs.sort();
    }
    // Sort groups by (smallest_reference, footprint_name, value, lcsc).
    groups.sort_by(|a, b| {
        let sa = a.1.first().cloned().unwrap_or_default();
        let sb = b.1.first().cloned().unwrap_or_default();
        sa.cmp(&sb)
            .then_with(|| a.0.0.cmp(&b.0.0))
            .then_with(|| a.0.1.cmp(&b.0.1))
            .then_with(|| a.0.2.cmp(&b.0.2))
    });

    let rows: Vec<Vec<String>> = groups
        .into_iter()
        .map(|((footprint, value, lcsc), refs)| {
            vec![
                refs.join(", "),
                footprint,
                refs.len().to_string(),
                value,
                lcsc,
            ]
        })
        .collect();

    Ok(render_csv(&BOM_HEADER, &rows))
}
