//! Phase 6 source-state fab diagnostics tests.

use okpcb_contracts::wire::{
    AssetRef, CircuitPart, CopperRules, DrillRules, FabPart, MaskRules, PlacementRules, PointUm,
    RuleSet, SilkRules, ViaRules,
};
use okpcb_core::assets::catalog::AssetCatalog;
use okpcb_core::empty_project;
use okpcb_core::fab::evaluate_fab_source;

fn part(id: &str, reference: &str) -> CircuitPart {
    CircuitPart {
        id: id.to_string(),
        reference: reference.to_string(),
        value: "v".to_string(),
        part_type: AssetRef {
            id: "pt".to_string(),
            version: 1,
            digest: "d".to_string(),
        },
        package_variant_id: "pkg".to_string(),
    }
}

fn fab(part_id: &str, lcsc: Option<&str>, dnp: bool) -> FabPart {
    FabPart {
        part_id: part_id.to_string(),
        lcsc_part: lcsc.map(str::to_string),
        dnp,
        rotation_offset_mdeg: 0,
    }
}

fn rules() -> RuleSet {
    RuleSet {
        copper: CopperRules {
            min_track_width_um: 200,
            min_clearance_um: 200,
            min_edge_clearance_um: 200,
            min_region_width_um: 200,
        },
        vias: ViaRules {
            min_diameter_um: 600,
            min_drill_um: 300,
            min_annular_ring_um: 150,
        },
        drills: DrillRules {
            min_pth_drill_um: 300,
            min_npth_drill_um: 300,
            min_slot_width_um: 500,
            min_hole_to_hole_um: 500,
            min_copper_to_hole_um: 200,
            min_hole_to_edge_um: 300,
        },
        mask: MaskRules {
            min_sliver_um: 100,
            min_expansion_um: 0,
        },
        silk: SilkRules {
            min_width_um: 100,
            min_clearance_to_mask_um: 100,
        },
        placement: PlacementRules {
            courtyard_clearance_um: 0,
            component_to_edge_um: 0,
        },
    }
}

fn outline() -> okpcb_contracts::wire::BoardOutline {
    okpcb_contracts::wire::BoardOutline {
        contours: vec![okpcb_contracts::wire::OutlineContour {
            id: "outline".into(),
            kind: "outer".into(),
            start: PointUm { x_um: 0, y_um: 0 },
            segments: vec![
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm {
                        x_um: 10000,
                        y_um: 0,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm {
                        x_um: 10000,
                        y_um: 10000,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm {
                        x_um: 0,
                        y_um: 10000,
                    },
                },
                okpcb_contracts::wire::LineOrArcSegment::Line {
                    to: PointUm { x_um: 0, y_um: 0 },
                },
            ],
        }],
    }
}

#[test]
fn missing_lcsc_warning_is_reported() {
    let mut p = empty_project::new("proj_a", "A");
    p.circuit.parts.push(part("a", "R1"));
    p.fab.parts.push(fab("a", None, false));

    let source = evaluate_fab_source(&p, &AssetCatalog::new());
    assert_eq!(source.missing_lcsc, vec!["R1"]);
    assert!(source.warnings.iter().any(|d| d.code == "FAB_MISSING_LCSC"));
}

#[test]
fn dnp_parts_are_informational_not_warnings() {
    let mut p = empty_project::new("proj_a", "A");
    p.circuit.parts.push(part("a", "R1"));
    p.circuit.parts.push(part("b", "R2"));
    p.fab.parts.push(fab("a", None, false));
    p.fab.parts.push(fab("b", None, true));

    let source = evaluate_fab_source(&p, &AssetCatalog::new());
    assert_eq!(source.dnp_parts, vec!["R2"]);
    assert_eq!(source.missing_lcsc, vec!["R1"]);
}

#[test]
fn complete_clean_project_passes() {
    let mut p = empty_project::new("proj_a", "A");
    p.circuit.parts.push(part("a", "R1"));
    p.fab.parts.push(fab("a", Some("C1"), false));
    p.board.placements.push(okpcb_contracts::wire::Placement {
        part_id: "a".into(),
        position: PointUm {
            x_um: 5000,
            y_um: 5000,
        },
        rotation_mdeg: 0,
        side: "F".into(),
    });
    p.board.rules = Some(rules());
    p.board.outline = outline();

    let source = evaluate_fab_source(&p, &AssetCatalog::new());
    assert_eq!(source.status(), "pass");
    assert!(source.errors.is_empty());
    assert!(source.warnings.is_empty());
}

#[test]
fn case_collision_is_an_error() {
    let mut p = empty_project::new("proj_a", "A");
    p.circuit.parts.push(part("a", "R1"));
    p.circuit.parts.push(part("b", "r1"));
    p.fab.parts.push(fab("a", Some("C1"), false));
    p.fab.parts.push(fab("b", Some("C2"), false));

    let source = evaluate_fab_source(&p, &AssetCatalog::new());
    assert!(
        source
            .errors
            .iter()
            .any(|d| d.code == "FAB_REFERENCE_CASE_COLLISION")
    );
}
