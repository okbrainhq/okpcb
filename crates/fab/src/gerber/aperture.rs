//! Deterministic aperture catalogue and D-code allocation (plan §8.3).

use okpcb_contracts::asset_digest::sha256_hex;
use okpcb_core::units::Point;

use crate::decimal::{UM_TO_MM_6, format_fixed_exact};

/// The X2 aperture function (one aperture has exactly one function).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AperFunction {
    SmdPad,
    ComponentPad,
    ViaPad,
    Conductor,
    AntiPad,
    Material,
    Profile,
}

impl AperFunction {
    fn rank(self) -> u8 {
        match self {
            AperFunction::SmdPad => 0,
            AperFunction::ComponentPad => 1,
            AperFunction::ViaPad => 2,
            AperFunction::Conductor => 3,
            AperFunction::AntiPad => 4,
            AperFunction::Material => 5,
            AperFunction::Profile => 6,
        }
    }

    /// The exact X2 `%TA.AperFunction` value.
    pub fn as_x2(self) -> &'static str {
        match self {
            AperFunction::SmdPad => "SMDPad,CuDef",
            AperFunction::ComponentPad => "ComponentPad",
            AperFunction::ViaPad => "ViaPad",
            AperFunction::Conductor => "Conductor",
            AperFunction::AntiPad => "AntiPad",
            AperFunction::Material => "Material",
            AperFunction::Profile => "Profile",
        }
    }
}

/// The shape body of an aperture (relative to the aperture origin).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapeSpec {
    Circle {
        diameter_um: i64,
    },
    Rect {
        w_um: i64,
        h_um: i64,
    },
    Oval {
        w_um: i64,
        h_um: i64,
    },
    RoundRect {
        w_um: i64,
        h_um: i64,
        radius_um: i64,
    },
    Polygon {
        rings: Vec<Vec<(i64, i64)>>,
    },
}

impl ShapeSpec {
    fn rank(&self) -> u8 {
        match self {
            ShapeSpec::Circle { .. } => 0,
            ShapeSpec::Rect { .. } => 1,
            ShapeSpec::Oval { .. } => 2,
            ShapeSpec::RoundRect { .. } => 3,
            ShapeSpec::Polygon { .. } => 4,
        }
    }
}

/// A resolved aperture: one X2 function plus one shape body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aperture {
    pub function: AperFunction,
    pub spec: ShapeSpec,
}

fn push_i64(out: &mut Vec<u8>, v: i64) {
    out.extend_from_slice(&v.to_be_bytes());
}

/// A canonical, deterministic sort key for an aperture.
pub fn aperture_sort_key(a: &Aperture) -> Vec<u8> {
    let mut k = Vec::new();
    k.push(a.function.rank());
    k.push(a.spec.rank());
    match &a.spec {
        ShapeSpec::Circle { diameter_um } => push_i64(&mut k, *diameter_um),
        ShapeSpec::Rect { w_um, h_um } | ShapeSpec::Oval { w_um, h_um } => {
            push_i64(&mut k, *w_um);
            push_i64(&mut k, *h_um);
        }
        ShapeSpec::RoundRect {
            w_um,
            h_um,
            radius_um,
        } => {
            push_i64(&mut k, *w_um);
            push_i64(&mut k, *h_um);
            push_i64(&mut k, *radius_um);
        }
        ShapeSpec::Polygon { rings } => {
            push_i64(&mut k, rings.len() as i64);
            for ring in rings {
                push_i64(&mut k, ring.len() as i64);
                for (x, y) in ring {
                    push_i64(&mut k, *x);
                    push_i64(&mut k, *y);
                }
            }
        }
    }
    k
}

/// Canonicalize a polygon ring (relative to the aperture origin), rotating it so
/// the lexicographically smallest vertex is first. Winding is assumed already
/// normalized (outer CCW, holes CW) by the resolver.
pub fn canonical_ring(ring: &[Point], origin: Point) -> Vec<(i64, i64)> {
    let rel: Vec<(i64, i64)> = ring
        .iter()
        .map(|p| (p.x_um - origin.x_um, p.y_um - origin.y_um))
        .collect();
    let min_idx = rel
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| a.cmp(b))
        .map(|(i, _)| i)
        .unwrap_or(0);
    let mut out = Vec::with_capacity(rel.len());
    out.extend_from_slice(&rel[min_idx..]);
    out.extend_from_slice(&rel[..min_idx]);
    out
}

/// The macro name for a polygon body (`OKPCB_POLY_<first-16-sha256-hex>`).
pub fn polygon_macro_name(rings: &[Vec<(i64, i64)>]) -> String {
    let mut bytes = Vec::new();
    push_i64(&mut bytes, rings.len() as i64);
    for ring in rings {
        push_i64(&mut bytes, ring.len() as i64);
        for (x, y) in ring {
            push_i64(&mut bytes, *x);
            push_i64(&mut bytes, *y);
        }
    }
    let hex = sha256_hex(&bytes);
    format!("OKPCB_POLY_{}", &hex[..16])
}

/// A single aperture definition (macro body or standard AD).
pub enum ApertureDefinition {
    Standard {
        code: usize,
        body: String,
    },
    Macro {
        name: String,
        am_body: String,
        ad_body: String,
    },
}

/// Build the AM/AD text for an aperture at D-code `code` (D10 = code 10).
pub fn aperture_definition(a: &Aperture, code: usize) -> ApertureDefinition {
    match &a.spec {
        ShapeSpec::Circle { diameter_um } => {
            let d = format_fixed_exact(*diameter_um, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            ApertureDefinition::Standard {
                code,
                body: format!("D{code}C,{d}"),
            }
        }
        ShapeSpec::Rect { w_um, h_um } => {
            let w = format_fixed_exact(*w_um, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            let h = format_fixed_exact(*h_um, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            ApertureDefinition::Standard {
                code,
                body: format!("D{code}R,{w}X{h}"),
            }
        }
        ShapeSpec::Oval { w_um, h_um } => {
            let w = format_fixed_exact(*w_um, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            let h = format_fixed_exact(*h_um, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            ApertureDefinition::Standard {
                code,
                body: format!("D{code}O,{w}X{h}"),
            }
        }
        ShapeSpec::RoundRect {
            w_um,
            h_um,
            radius_um,
        } => {
            let w = format_fixed_exact(*w_um, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            let h = format_fixed_exact(*h_um, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            let r = format_fixed_exact(*radius_um, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            let am = roundrect_am();
            ApertureDefinition::Macro {
                name: "OKPCB_RR".to_string(),
                am_body: am,
                ad_body: format!("D{code}OKPCB_RR,{w}X{h}X{r}"),
            }
        }
        ShapeSpec::Polygon { rings } => {
            let name = polygon_macro_name(rings);
            let am = polygon_am(rings);
            ApertureDefinition::Macro {
                name: name.clone(),
                am_body: am,
                ad_body: format!("D{code}{name}"),
            }
        }
    }
}

/// The parameterized roundrect macro (`OKPCB_RR`): two centred rectangles plus
/// four corner circles, all exposure-on.
fn roundrect_am() -> String {
    "%AMOKPCB_RR*\
21,1,$1,$2-$3-$3,0,0,0*\
21,1,$1-$3-$3,$2,0,0,0*\
1,1,$3+$3,$1/2-$3,$2/2-$3*\
1,1,$3+$3,-$1/2+$3,$2/2-$3*\
1,1,$3+$3,$1/2-$3,-$2/2+$3*\
1,1,$3+$3,-$1/2+$3,-$2/2+$3*%"
        .to_string()
}

/// The zero-parameter polygon outline macro: exposure-on outer ring, exposure-off
/// hole rings, using primitive 4 (outline).
fn polygon_am(rings: &[Vec<(i64, i64)>]) -> String {
    let mut body = String::new();
    for (i, ring) in rings.iter().enumerate() {
        let exposure = if i == 0 { 1 } else { 0 };
        let n = ring.len() - 1; // vertices after the start point
        let mut cmd = format!("4,{exposure},{n}");
        for (x, y) in ring {
            let xs = format_fixed_exact(*x, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            let ys = format_fixed_exact(*y, UM_TO_MM_6.0, UM_TO_MM_6.1).unwrap();
            cmd.push_str(&format!(",{xs},{ys}"));
        }
        body.push_str(&cmd);
        body.push('*');
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundrect_macro_has_expected_primitives() {
        let am = roundrect_am();
        assert!(am.starts_with("%AMOKPCB_RR*"));
        assert!(am.contains("21,1,$1,$2-$3-$3,0,0,0*"));
        assert!(am.ends_with("*%"));
    }

    #[test]
    fn polygon_macro_name_is_deterministic() {
        let rings = vec![vec![(0, 0), (1000, 0), (1000, 1000), (0, 1000)]];
        let a = polygon_macro_name(&rings);
        let b = polygon_macro_name(&rings);
        assert_eq!(a, b);
        assert!(a.starts_with("OKPCB_POLY_"));
    }

    #[test]
    fn canonical_ring_rotates_to_smallest_vertex() {
        let ring = vec![
            Point::new(2000, 2000),
            Point::new(0, 0),
            Point::new(1000, 0),
            Point::new(1000, 1000),
        ];
        let origin = Point::new(0, 0);
        let canon = canonical_ring(&ring, origin);
        assert_eq!(canon[0], (0, 0));
    }
}
