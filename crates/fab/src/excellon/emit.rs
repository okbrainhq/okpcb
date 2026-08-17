//! Excellon 2 serializer (plan §9).

use okpcb_core::units::Point;

use crate::decimal::{UM_TO_MM_3, format_fixed_exact};
use crate::error::FabError;
use crate::excellon::tool::{ToolTable, source_rank};
use crate::snapshot::{FabDrill, FabExportInput, SlotInfo};

fn mm3(um: i64) -> String {
    format_fixed_exact(um, UM_TO_MM_3.0, UM_TO_MM_3.1).expect("um->mm exact at 3 decimals")
}

/// Emit the ordered Excellon members (PTH, then NPTH).
pub fn emit_excellon_members(input: &FabExportInput) -> Result<Vec<(String, String)>, FabError> {
    let mut out = Vec::new();
    for plated in [true, false] {
        let features: Vec<&FabDrill> = input.drills.iter().filter(|d| d.plated == plated).collect();
        if features.is_empty() {
            continue;
        }
        let suffix = if plated { "PTH.drl" } else { "NPTH.drl" };
        let name = format!("{}-r{}-{suffix}", input.project_id, input.revision);
        let text = serialize_file(&features, plated)?;
        out.push((name, text));
    }
    Ok(out)
}

fn canonical_endpoints(s: &SlotInfo) -> (Point, Point) {
    if (s.from.x_um, s.from.y_um) <= (s.to.x_um, s.to.y_um) {
        (s.from, s.to)
    } else {
        (s.to, s.from)
    }
}

/// Serialize one Excellon file (PTH or NPTH).
pub fn serialize_file(features: &[&FabDrill], plated: bool) -> Result<String, FabError> {
    let owned: Vec<FabDrill> = features.iter().map(|f| (*f).clone()).collect();
    let table = ToolTable::build(&owned)?;

    let mut out = String::new();
    out.push_str("M48\n");
    out.push_str(";OKPCB deterministic Excellon 2\n");
    out.push_str(";FILE_FORMAT=6:3\n");
    out.push_str(&format!(";TYPE={}\n", if plated { "PTH" } else { "NPTH" }));
    out.push_str("FMAT,2\n");
    out.push_str("METRIC,LZ\n");
    for (d, n) in &table.tools {
        out.push_str(&format!("T{n:02}C{}\n", mm3(*d)));
    }
    out.push_str("%\n");
    out.push_str("G90\n");
    out.push_str("G05\n");

    // Emit features grouped by tool in ascending order, rounds then slots.
    for (d, n) in &table.tools {
        out.push_str(&format!("T{n:02}\n"));

        let mut rounds: Vec<&FabDrill> = owned
            .iter()
            .filter(|f| f.round.as_ref().map(|(_, dd)| dd == d).unwrap_or(false))
            .collect();
        rounds.sort_by_key(|f| {
            let (c, _) = f.round.as_ref().unwrap();
            (c.x_um, c.y_um, source_rank(f), f.object_ref.clone())
        });
        for f in rounds {
            let (c, _) = f.round.as_ref().unwrap();
            out.push_str(&format!("X{}Y{}\n", mm3(c.x_um), mm3(c.y_um)));
        }

        let mut slots: Vec<&FabDrill> = owned
            .iter()
            .filter(|f| f.slot.as_ref().map(|s| &s.width_um == d).unwrap_or(false))
            .collect();
        slots.sort_by_key(|f| {
            let s = f.slot.as_ref().unwrap();
            let (a, b) = canonical_endpoints(s);
            (a.x_um, a.y_um, b.x_um, b.y_um, f.object_ref.clone())
        });
        for f in slots {
            let s = f.slot.as_ref().unwrap();
            let (a, b) = canonical_endpoints(s);
            out.push_str(&format!(
                "X{}Y{}G85X{}Y{}\n",
                mm3(a.x_um),
                mm3(a.y_um),
                mm3(b.x_um),
                mm3(b.y_um)
            ));
            out.push_str("G05\n");
        }
    }

    out.push_str("M30\n");
    Ok(out)
}
