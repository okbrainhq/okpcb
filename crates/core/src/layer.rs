//! Physical layers and side-relative layer resolution.

use std::fmt;

/// Placement side. `F` = front (top), `B` = back (bottom).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Front,
    Back,
}

impl Side {
    /// Parse a side token. Only the exact literals `"F"` and `"B"` are accepted.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "F" => Some(Side::Front),
            "B" => Some(Side::Back),
            _ => None,
        }
    }

    /// The canonical one-letter token.
    pub fn as_str(self) -> &'static str {
        match self {
            Side::Front => "F",
            Side::Back => "B",
        }
    }
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The four physical copper layers, front to back.
pub const COPPER_LAYERS: [&str; 4] = ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"];

/// All physical layers, in canonical order.
pub const PHYSICAL_LAYERS: [&str; 17] = [
    "F.Cu",
    "In1.Cu",
    "In2.Cu",
    "B.Cu",
    "F.Mask",
    "B.Mask",
    "F.Paste",
    "B.Paste",
    "F.SilkS",
    "B.SilkS",
    "F.Fab",
    "B.Fab",
    "F.CrtYd",
    "B.CrtYd",
    "Edge.Cuts",
    "User.Drawings",
    "User.Comments",
];

/// Side-relative footprint selectors and their per-side resolution.
const RELATIVE_SELECTORS: [(&str, &str, &str); 6] = [
    ("*.Cu", "F.Cu", "B.Cu"),
    ("*.Mask", "F.Mask", "B.Mask"),
    ("*.Paste", "F.Paste", "B.Paste"),
    ("*.SilkS", "F.SilkS", "B.SilkS"),
    ("*.Fab", "F.Fab", "B.Fab"),
    ("*.CrtYd", "F.CrtYd", "B.CrtYd"),
];

/// Returns true when `selector` is a side-relative footprint selector.
pub fn is_relative(selector: &str) -> bool {
    RELATIVE_SELECTORS
        .iter()
        .any(|(rel, _, _)| *rel == selector)
}

/// Resolve a layer selector against a placement side.
///
/// - Relative selectors (`*.Cu`, `*.Mask`, ...) resolve to their front/back
///   equivalent.
/// - Absolute physical layers and user layers are returned unchanged.
pub fn resolve_layer(selector: &str, side: Side) -> String {
    for (rel, front, back) in RELATIVE_SELECTORS {
        if selector == rel {
            return match side {
                Side::Front => front.to_string(),
                Side::Back => back.to_string(),
            };
        }
    }
    selector.to_string()
}

/// Expand a through-hole copper span into the physical copper-layer sequence
/// of `stackup` (which must be ordered front to back).
///
/// A through span is physical and never reverses on a back placement; its
/// expansion is the contiguous slice of the stackup from `from` to `to`.
pub fn expand_pth_span(from: &str, to: &str, stackup: &[String]) -> Vec<String> {
    let start = stackup.iter().position(|l| l == from);
    let end = stackup.iter().position(|l| l == to);
    match (start, end) {
        (Some(s), Some(e)) => {
            let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
            stackup[lo..=hi].to_vec()
        }
        _ => Vec::new(),
    }
}

/// Validate that `stackup` is a non-empty, non-gapped v1 copper sequence
/// (2–4 layers, `F.Cu` first, `B.Cu` last, inner layers named `In1.Cu`/`In2.Cu`).
pub fn is_valid_stackup(stackup: &[String]) -> bool {
    let valid: &[&[&str]] = &[
        &["F.Cu", "B.Cu"],
        &["F.Cu", "In1.Cu", "B.Cu"],
        &["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"],
    ];
    valid.iter().any(|expected| {
        stackup.len() == expected.len() && stackup.iter().zip(*expected).all(|(a, b)| a == b)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stackup4() -> Vec<String> {
        ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    }

    #[test]
    fn relative_selectors_resolve() {
        assert_eq!(resolve_layer("*.Cu", Side::Front), "F.Cu");
        assert_eq!(resolve_layer("*.Cu", Side::Back), "B.Cu");
        assert_eq!(resolve_layer("*.Mask", Side::Back), "B.Mask");
        assert_eq!(resolve_layer("*.CrtYd", Side::Back), "B.CrtYd");
    }

    #[test]
    fn absolute_layers_never_rename() {
        for layer in PHYSICAL_LAYERS {
            assert_eq!(resolve_layer(layer, Side::Front), layer);
            assert_eq!(resolve_layer(layer, Side::Back), layer);
        }
    }

    #[test]
    fn pth_span_expands_through_stackup() {
        assert_eq!(
            expand_pth_span("F.Cu", "B.Cu", &stackup4()),
            vec!["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"]
        );
    }

    #[test]
    fn stackup_validation() {
        assert!(is_valid_stackup(&stackup4()));
        assert!(!is_valid_stackup(
            &["F.Cu", "In2.Cu", "B.Cu"].map(String::from)
        ));
    }
}
