//! Fab-domain reducer operations (plan §4.1/§4.2).
//!
//! [`set_fab_part`] replaces one part's complete assembly row; [`set_fab_profile`]
//! sets the export profile (only the frozen `jlcpcb` literal is legal). Both are
//! DRC-neutral, atomic, idempotent, and undoable exactly like other set
//! operations.

use okpcb_contracts::wire::ProjectSnapshot;
use okpcb_contracts::wire::project::FabPart;

use crate::angle::normalize_signed_offset_mdeg;
use crate::circuit::index::find_part;
use crate::circuit::operations::OpFailure;

fn fail(path: &str, message: impl Into<String>) -> OpFailure {
    OpFailure {
        path: path.to_string(),
        message: message.into(),
    }
}

/// Replace the assembly row for one part.
///
/// Preconditions: `fab_part.part_id` resolves to one circuit part and exactly
/// one fab row already exists for that part (both are invariants established by
/// `add_part`). The LCSC syntax and signed offset range are already enforced by
/// JSON Schema validation before this function runs.
pub fn set_fab_part(
    snapshot: &mut ProjectSnapshot,
    fab_part: &FabPart,
) -> Result<Vec<String>, OpFailure> {
    if find_part(snapshot, &fab_part.part_id).is_none() {
        return Err(fail(
            "/fab_part/part_id",
            format!("part `{}` does not exist", fab_part.part_id),
        ));
    }

    let count = snapshot
        .fab
        .parts
        .iter()
        .filter(|p| p.part_id == fab_part.part_id)
        .count();
    if count != 1 {
        return Err(fail(
            "/fab_part/part_id",
            format!(
                "expected exactly one fab row for `{}`, found {count}",
                fab_part.part_id
            ),
        ));
    }

    // Normalize defensively to the canonical signed offset range.
    let normalized = FabPart {
        part_id: fab_part.part_id.clone(),
        lcsc_part: fab_part.lcsc_part.clone(),
        dnp: fab_part.dnp,
        rotation_offset_mdeg: normalize_signed_offset_mdeg(fab_part.rotation_offset_mdeg),
    };

    for row in &mut snapshot.fab.parts {
        if row.part_id == fab_part.part_id {
            *row = normalized.clone();
        }
    }
    snapshot.fab.parts.sort_by(|a, b| a.part_id.cmp(&b.part_id));

    Ok(vec![fab_part.part_id.clone()])
}

/// Set the export profile. Only the frozen `jlcpcb` literal is legal.
pub fn set_fab_profile(
    snapshot: &mut ProjectSnapshot,
    profile: &str,
) -> Result<Vec<String>, OpFailure> {
    if profile != "jlcpcb" {
        return Err(fail(
            "/profile",
            format!("unsupported export profile `{profile}`; only `jlcpcb` is available"),
        ));
    }
    snapshot.fab.profile = profile.to_string();
    Ok(vec![snapshot.id.clone()])
}

#[cfg(test)]
mod tests {
    use super::*;
    use okpcb_contracts::wire::{CircuitPart, FabPart};

    fn part(id: &str) -> CircuitPart {
        CircuitPart {
            id: id.to_string(),
            reference: format!("R{id}"),
            value: "v".to_string(),
            part_type: okpcb_contracts::wire::AssetRef {
                id: "pt".to_string(),
                version: 1,
                digest: "d".to_string(),
            },
            package_variant_id: "pkg".to_string(),
        }
    }

    fn project() -> ProjectSnapshot {
        let mut p = crate::empty_project::new("proj_1", "P");
        p.circuit.parts.push(part("a"));
        p.circuit.parts.push(part("b"));
        p.fab.parts.push(FabPart {
            part_id: "a".to_string(),
            lcsc_part: None,
            dnp: false,
            rotation_offset_mdeg: 0,
        });
        p.fab.parts.push(FabPart {
            part_id: "b".to_string(),
            lcsc_part: None,
            dnp: false,
            rotation_offset_mdeg: 0,
        });
        p
    }

    #[test]
    fn set_fab_part_replaces_and_normalizes() {
        let mut p = project();
        let fp = FabPart {
            part_id: "a".to_string(),
            lcsc_part: Some("C12345".to_string()),
            dnp: true,
            rotation_offset_mdeg: 180_000,
        };
        set_fab_part(&mut p, &fp).expect("ok");
        let row = p.fab.parts.iter().find(|r| r.part_id == "a").unwrap();
        assert_eq!(row.lcsc_part.as_deref(), Some("C12345"));
        assert!(row.dnp);
        // 180000 normalizes to -180000.
        assert_eq!(row.rotation_offset_mdeg, -180_000);
    }

    #[test]
    fn set_fab_part_rejects_unknown_part() {
        let mut p = project();
        let fp = FabPart {
            part_id: "nope".to_string(),
            lcsc_part: None,
            dnp: false,
            rotation_offset_mdeg: 0,
        };
        assert!(set_fab_part(&mut p, &fp).is_err());
    }

    #[test]
    fn set_fab_profile_is_idempotent_and_strict() {
        let mut p = project();
        set_fab_profile(&mut p, "jlcpcb").expect("ok");
        assert_eq!(p.fab.profile, "jlcpcb");
        assert!(set_fab_profile(&mut p, "pcbway").is_err());
    }
}
