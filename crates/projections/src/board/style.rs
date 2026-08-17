//! Fixed board SVG colors and styles (plan §9.6).

/// Board substrate fill (even-odd fill rule).
pub const SUBSTRATE_FILL: &str = "#174f36";
pub const SUBSTRATE_OPACITY: &str = "0.45";

/// Copper layer fills.
pub const CU_F_FILL: &str = "#d6a84b";
pub const CU_F_OPACITY: &str = "0.92";
pub const CU_IN1_FILL: &str = "#ef6c57";
pub const CU_IN1_OPACITY: &str = "0.58";
pub const CU_IN2_FILL: &str = "#8b5cf6";
pub const CU_IN2_OPACITY: &str = "0.58";
pub const CU_B_FILL: &str = "#4b91d1";
pub const CU_B_OPACITY: &str = "0.72";

/// Mask aperture.
pub const MASK_FILL: &str = "#2f8f5f";
pub const MASK_OPACITY: &str = "0.55";
pub const MASK_OUTLINE_UM: i64 = 40;

/// Paste aperture.
pub const PASTE_FILL: &str = "#cbd5e1";
pub const PASTE_OPACITY: &str = "0.70";

/// Silk.
pub const SILK_F_FILL: &str = "#f8fafc";
pub const SILK_B_FILL: &str = "#93c5fd";

/// Fab (cyan, dashed).
pub const FAB_COLOR: &str = "#22d3ee";

/// Courtyard (magenta, 50 um, dashed).
pub const COURTYARD_COLOR: &str = "#d946ef";
pub const COURTYARD_WIDTH_UM: i64 = 50;

/// User (yellow).
pub const USER_COLOR: &str = "#eab308";

/// Drill (dark fill, 25 um light outline).
pub const DRILL_FILL: &str = "#111827";
pub const DRILL_OUTLINE_COLOR: &str = "#e5e7eb";
pub const DRILL_OUTLINE_UM: i64 = 25;

/// Board outline (white, 100 um, no fill).
pub const OUTLINE_COLOR: &str = "#ffffff";
pub const OUTLINE_WIDTH_UM: i64 = 100;

/// The viewBox margin in micrometres.
pub const MARGIN_UM: i64 = 1000;

/// The fallback empty-board world bounds.
pub const EMPTY_BOUNDS_UM: i64 = 10000;

/// Zone intent overlay (dashed, non-conductive).
pub const ZONE_INTENT_COLOR: &str = "#fbbf24";

/// Copper layer fill/opacity.
pub fn copper_style(layer: &str) -> (&'static str, &'static str) {
    match layer {
        "F.Cu" => (CU_F_FILL, CU_F_OPACITY),
        "In1.Cu" => (CU_IN1_FILL, CU_IN1_OPACITY),
        "In2.Cu" => (CU_IN2_FILL, CU_IN2_OPACITY),
        "B.Cu" => (CU_B_FILL, CU_B_OPACITY),
        _ => (CU_F_FILL, CU_F_OPACITY),
    }
}

/// Inline CSS for the board projection.
pub const CSS: &str = "";
