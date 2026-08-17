//! Independent modal Gerber parser (plan §11.3).

use std::collections::HashMap;

use crate::error::CheckError;
use crate::gerber::lexer::lex;
use crate::gerber::macro_eval::{
    AmPrimitive, outline_primitives, parse_am, parse_decimal, rational_to_um,
};
use crate::limits::CAM_MAX_APERTURES;
use crate::model::{CamGeometry, CamLayer, CamObject};
use crate::transform::{Pt, rotate};

/// A parsed aperture shape (micrometres, relative to the aperture origin).
#[derive(Debug, Clone)]
enum ApertureSpec {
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
        #[allow(dead_code)]
        r_um: i64,
    },
    Polygon {
        rings: Vec<Vec<Pt>>,
    },
}

struct ApertureEntry {
    spec: ApertureSpec,
    function: String,
}

#[derive(Default)]
struct State {
    apertures: HashMap<usize, ApertureEntry>,
    macros: HashMap<String, Vec<AmPrimitive>>,
    current_code: Option<usize>,
    current_point: Option<Pt>,
    mode: &'static str,
    dark: bool,
    mirror: bool,
    rotation: i64,
    pending_aper_function: Option<String>,
    pending_net: Option<String>,
    pending_pin: Option<(String, String)>,
    region_active: bool,
    region_current: Option<(bool, Vec<Pt>)>,
    seen_m02: bool,
}

/// Parse a coordinate+operation word like `X123Y-45D03` or `X1Y2I3J4D01`.
#[allow(clippy::type_complexity)]
fn parse_op_word(
    text: &str,
) -> Option<(Option<i64>, Option<i64>, Option<i64>, Option<i64>, String)> {
    let mut x = None;
    let mut y = None;
    let mut i = None;
    let mut j = None;
    let mut d = None;
    let mut idx = 0;
    let b = text.as_bytes();
    while idx < b.len() {
        let c = b[idx] as char;
        match c {
            'X' | 'Y' | 'I' | 'J' => {
                let start = idx + 1;
                let mut end = start;
                if end < b.len() && b[end] == b'-' {
                    end += 1;
                }
                while end < b.len() && (b[end] as char).is_ascii_digit() {
                    end += 1;
                }
                let val = text.get(start..end).and_then(|s| s.parse::<i64>().ok());
                match c {
                    'X' => x = val,
                    'Y' => y = val,
                    'I' => i = val,
                    'J' => j = val,
                    _ => {}
                }
                idx = end;
            }
            'D' => {
                let start = idx + 1;
                let mut end = start;
                while end < b.len() && (b[end] as char).is_ascii_digit() {
                    end += 1;
                }
                let dnum = text.get(start..end).and_then(|s| s.parse::<i64>().ok())?;
                d = Some(dnum);
                idx = end;
            }
            _ => return None,
        }
    }
    let d = d.map(|v| format!("D{v:02}"));
    Some((x, y, i, j, d?))
}

/// Parse an AD body like `D10C,0.600000` or `D11OKPCB_RR,1.2X0.6X0.15`.
fn parse_ad(text: &str) -> Option<(usize, String, Vec<String>)> {
    let text = text.strip_prefix("AD")?;
    let text = text.strip_prefix('D')?;
    let code_end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    let code = text[..code_end].parse::<usize>().ok()?;
    let rest = &text[code_end..];
    if let Some((name, params)) = rest.split_once(',') {
        let params = params.split('X').map(|s| s.to_string()).collect::<Vec<_>>();
        Some((code, name.to_string(), params))
    } else {
        Some((code, rest.to_string(), Vec::new()))
    }
}

fn mm_to_um(s: &str) -> Result<i64, CheckError> {
    parse_decimal(s)
        .map(|r| rational_to_um(&r))
        .ok_or_else(|| CheckError::malformed("bad aperture dimension"))
}

/// Rotate + mirror + translate a local point to materialized coordinates.
fn materialize_point(p: Pt, center: Pt, rotation: i64, mirror: bool) -> Pt {
    let (lx, ly) = if mirror { (-p.x, p.y) } else { (p.x, p.y) };
    let r = rotate(rotation, lx, ly);
    Pt::new(center.x + r.x, center.y + r.y)
}

/// Materialize an aperture shape at a flash position.
fn materialize(
    spec: &ApertureSpec,
    x_um: i64,
    y_um: i64,
    rotation: i64,
    mirror: bool,
) -> CamGeometry {
    let center = Pt::new(x_um, y_um);
    match spec {
        ApertureSpec::Circle { diameter_um } => CamGeometry::Disk {
            center,
            radius: (diameter_um + 1) / 2,
        },
        ApertureSpec::Rect { w_um, h_um } => {
            let hw = w_um / 2;
            let hh = h_um / 2;
            let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
            let ring: Vec<Pt> = corners
                .iter()
                .map(|(a, b)| materialize_point(Pt::new(*a, *b), center, rotation, mirror))
                .collect();
            CamGeometry::Polygon { rings: vec![ring] }
        }
        ApertureSpec::Oval { w_um, h_um } => {
            let cap = (*w_um).min(*h_um);
            let (al, bl) = if w_um >= h_um {
                ((-(w_um - h_um), 0), (w_um - h_um, 0))
            } else {
                ((0, -(h_um - w_um)), (0, h_um - w_um))
            };
            let a = materialize_point(Pt::new(al.0, al.1), center, rotation, mirror);
            let b = materialize_point(Pt::new(bl.0, bl.1), center, rotation, mirror);
            CamGeometry::Capsule { a, b, width: cap }
        }
        ApertureSpec::RoundRect { w_um, h_um, .. } => {
            // Approximate the roundrect as its bounding rectangle for connectivity.
            let hw = w_um / 2;
            let hh = h_um / 2;
            let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
            let ring: Vec<Pt> = corners
                .iter()
                .map(|(a, b)| materialize_point(Pt::new(*a, *b), center, rotation, mirror))
                .collect();
            CamGeometry::Polygon { rings: vec![ring] }
        }
        ApertureSpec::Polygon { rings } => {
            let mut out = Vec::new();
            for ring in rings {
                let mapped: Vec<Pt> = ring
                    .iter()
                    .map(|p| materialize_point(*p, center, rotation, mirror))
                    .collect();
                out.push(mapped);
            }
            CamGeometry::Polygon { rings: out }
        }
    }
}

/// Flatten an arc into polyline points (excluding start, including end).
fn flatten_arc(center: Pt, from: Pt, to: Pt, cw: bool) -> Vec<Pt> {
    let mut out = Vec::new();
    let start_vec = Pt::new(from.x - center.x, from.y - center.y);
    let mut angle = 5000i64;
    for _ in 0..72 {
        let v = rotate(if cw { -angle } else { angle }, start_vec.x, start_vec.y);
        let p = Pt::new(center.x + v.x, center.y + v.y);
        out.push(p);
        if p == to {
            break;
        }
        angle += 5000;
        if angle >= 360_000 {
            break;
        }
    }
    if out.last() != Some(&to) {
        out.push(to);
    }
    out
}

/// Parse one Gerber member into a normalized `CamLayer`.
pub fn parse_member(name: &str, bytes: &[u8]) -> Result<CamLayer, CheckError> {
    let commands = lex(bytes)?;
    let mut st = State::default();
    let mut function = String::new();
    let mut polarity_positive = true;
    let mut objects: Vec<CamObject> = Vec::new();

    for cmd in commands {
        let raw = cmd.text.as_str();
        let t = raw.strip_prefix('%').unwrap_or(raw);
        if st.seen_m02 {
            return Err(CheckError::malformed(format!(
                "command after M02 at line {}",
                cmd.line
            )));
        }
        if let Some(rest) = t.strip_prefix("FSLAX") {
            if rest != "46Y46" {
                return Err(CheckError::malformed("unsupported FS format"));
            }
            continue;
        }
        if t == "MOMM" {
            continue;
        }
        if let Some(v) = t.strip_prefix("TF.FileFunction,") {
            function = v.to_string();
            continue;
        }
        if let Some(v) = t.strip_prefix("TF.FilePolarity,") {
            polarity_positive = v == "Positive";
            if v != "Positive" && v != "Negative" {
                return Err(CheckError::malformed("bad file polarity"));
            }
            continue;
        }
        if let Some(v) = t.strip_prefix("TF.SameCoordinates,") {
            let _ = v;
            continue;
        }
        if t.starts_with("TF.Part,") || t.starts_with("TF.GenerationSoftware,") {
            continue;
        }
        if let Some(v) = t.strip_prefix("TA.AperFunction,") {
            st.pending_aper_function = Some(v.to_string());
            continue;
        }
        if let Some(v) = t.strip_prefix("TO.N,") {
            st.pending_net = Some(v.to_string());
            continue;
        }
        if let Some(v) = t.strip_prefix("TO.P,") {
            let parts: Vec<&str> = v.split(',').collect();
            let pin = if parts.len() >= 2 {
                Some((parts[0].to_string(), parts[1].to_string()))
            } else {
                None
            };
            st.pending_pin = pin;
            continue;
        }
        if t == "TD" {
            st.pending_net = None;
            st.pending_pin = None;
            st.pending_aper_function = None;
            continue;
        }
        if t == "LPD" {
            st.dark = true;
            continue;
        }
        if t == "LPC" {
            st.dark = false;
            continue;
        }
        if t == "LMN" {
            st.mirror = false;
            continue;
        }
        if t == "LMX" {
            st.mirror = true;
            continue;
        }
        if let Some(v) = t.strip_prefix("LR") {
            let deg = parse_decimal(v).ok_or_else(|| CheckError::malformed("bad LR"))?;
            st.rotation = rational_to_um(&deg) * 1000; // degrees -> mdeg
            continue;
        }
        if let Some(rest) = t.strip_prefix("AM") {
            // AM block: name + body. Body is embedded in the command text after the first '*'.
            // The lexer already returns the full `%AM...*` block (without trailing '%').
            let (name, body) = match rest.split_once('*') {
                Some((n, b)) => (n.to_string(), b.to_string()),
                None => (rest.to_string(), String::new()),
            };
            let prims = parse_am(&body)?;
            if st.macros.len() >= CAM_MAX_APERTURES {
                return Err(CheckError::limit("too many macros"));
            }
            st.macros.insert(name, prims);
            continue;
        }
        if let Some((code, name, params)) = parse_ad(t) {
            let spec = match name.as_str() {
                "C" => {
                    let d = mm_to_um(params.first().map(String::as_str).unwrap_or(""))?;
                    ApertureSpec::Circle { diameter_um: d }
                }
                "R" => {
                    let w = mm_to_um(params.first().map(String::as_str).unwrap_or(""))?;
                    let h = mm_to_um(params.get(1).map(String::as_str).unwrap_or(""))?;
                    ApertureSpec::Rect { w_um: w, h_um: h }
                }
                "O" => {
                    let w = mm_to_um(params.first().map(String::as_str).unwrap_or(""))?;
                    let h = mm_to_um(params.get(1).map(String::as_str).unwrap_or(""))?;
                    ApertureSpec::Oval { w_um: w, h_um: h }
                }
                "OKPCB_RR" => {
                    let w = mm_to_um(params.first().map(String::as_str).unwrap_or(""))?;
                    let h = mm_to_um(params.get(1).map(String::as_str).unwrap_or(""))?;
                    let r = mm_to_um(params.get(2).map(String::as_str).unwrap_or(""))?;
                    ApertureSpec::RoundRect {
                        w_um: w,
                        h_um: h,
                        r_um: r,
                    }
                }
                _ if name.starts_with("OKPCB_POLY_") => {
                    let prims = st
                        .macros
                        .get(&name)
                        .cloned()
                        .ok_or_else(|| CheckError::malformed("undefined polygon macro"))?;
                    let outlines = outline_primitives(&prims)?;
                    let mut rings: Vec<Vec<Pt>> = Vec::new();
                    for (_dark, pts) in outlines {
                        rings.push(pts.into_iter().map(|(x, y)| Pt::new(x, y)).collect());
                    }
                    ApertureSpec::Polygon { rings }
                }
                _ => return Err(CheckError::malformed(format!("unknown aperture `{name}`"))),
            };
            if st.apertures.len() >= CAM_MAX_APERTURES {
                return Err(CheckError::limit("too many apertures"));
            }
            st.apertures.insert(
                code,
                ApertureEntry {
                    spec,
                    function: st.pending_aper_function.clone().unwrap_or_default(),
                },
            );
            continue;
        }
        // G/M/D commands and coordinate operations.
        match t {
            "G01" => st.mode = "G01",
            "G02" => st.mode = "G02",
            "G03" => st.mode = "G03",
            "G75" => {
                st.mode = "G03";
            }
            "G36" => {
                st.region_active = true;
                st.region_current = None;
            }
            "G37" => {
                let cur = st.region_current.take();
                if let Some((dark, pts)) = cur {
                    objects.push(CamObject {
                        dark,
                        function: String::new(),
                        net: st.pending_net.clone(),
                        pin: None,
                        geometry: CamGeometry::Region {
                            contours: vec![(dark, pts)],
                        },
                    });
                }
                st.region_active = false;
            }
            "M02" => {
                st.seen_m02 = true;
            }
            "G04" | "MOIN" => {}
            _ => {
                if let Some(d) = t.strip_prefix('D').and_then(|s| s.parse::<usize>().ok()) {
                    if d >= 10 {
                        if !st.apertures.contains_key(&d) {
                            return Err(CheckError::malformed(format!("undefined D-code D{d}")));
                        }
                        st.current_code = Some(d);
                    } else {
                        return Err(CheckError::malformed("D01/D02/D03 must carry coordinates"));
                    }
                    continue;
                }
                if t.starts_with("G04") {
                    continue;
                }
                // Coordinate operation.
                let (x, y, i, j, d) = parse_op_word(t)
                    .ok_or_else(|| CheckError::malformed(format!("unrecognized command `{t}`")))?;
                match d.as_str() {
                    "D02" => {
                        let x = x.unwrap_or(0) / 1000;
                        let y = y.unwrap_or(0) / 1000;
                        let p = Pt::new(x, y);
                        if st.region_active {
                            st.region_current = Some((st.dark, vec![p]));
                        }
                        st.current_point = Some(p);
                    }
                    "D03" => {
                        let code = st
                            .current_code
                            .ok_or_else(|| CheckError::malformed("flash without aperture"))?;
                        let entry = st.apertures.get(&code).expect("aperture exists");
                        let x = x.unwrap_or(0) / 1000;
                        let y = y.unwrap_or(0) / 1000;
                        let geom = materialize(&entry.spec, x, y, st.rotation, st.mirror);
                        objects.push(CamObject {
                            dark: true,
                            function: entry.function.clone(),
                            net: st.pending_net.clone(),
                            pin: st.pending_pin.clone(),
                            geometry: geom,
                        });
                        st.pending_net = None;
                        st.pending_pin = None;
                    }
                    "D01" => {
                        let x = x.unwrap_or(0) / 1000;
                        let y = y.unwrap_or(0) / 1000;
                        let to = Pt::new(x, y);
                        if st.region_active {
                            let cur = st.region_current.get_or_insert((st.dark, Vec::new()));
                            cur.1.push(to);
                        } else {
                            let code = st
                                .current_code
                                .ok_or_else(|| CheckError::malformed("stroke without aperture"))?;
                            let entry = st.apertures.get(&code).expect("aperture exists");
                            let width = match &entry.spec {
                                ApertureSpec::Circle { diameter_um } => *diameter_um,
                                _ => {
                                    return Err(CheckError::malformed(
                                        "stroke aperture must be circular",
                                    ));
                                }
                            };
                            let from = st.current_point.ok_or_else(|| {
                                CheckError::malformed("stroke without current point")
                            })?;
                            match st.mode {
                                "G02" | "G03" => {
                                    let ic = i.unwrap_or(0) / 1000;
                                    let jc = j.unwrap_or(0) / 1000;
                                    let center = Pt::new(from.x + ic, from.y + jc);
                                    let cw = st.mode == "G02";
                                    let pts = flatten_arc(center, from, to, cw);
                                    let mut cur = from;
                                    for p in pts {
                                        objects.push(CamObject {
                                            dark: true,
                                            function: entry.function.clone(),
                                            net: st.pending_net.clone(),
                                            pin: st.pending_pin.clone(),
                                            geometry: CamGeometry::Capsule {
                                                a: cur,
                                                b: p,
                                                width,
                                            },
                                        });
                                        cur = p;
                                    }
                                    st.pending_net = None;
                                    st.pending_pin = None;
                                }
                                _ => {
                                    objects.push(CamObject {
                                        dark: true,
                                        function: entry.function.clone(),
                                        net: st.pending_net.clone(),
                                        pin: st.pending_pin.clone(),
                                        geometry: CamGeometry::Capsule {
                                            a: from,
                                            b: to,
                                            width,
                                        },
                                    });
                                    st.pending_net = None;
                                    st.pending_pin = None;
                                }
                            }
                        }
                        st.current_point = Some(to);
                    }
                    _ => return Err(CheckError::malformed("unknown operation code")),
                }
            }
        }
    }

    if !st.seen_m02 {
        return Err(CheckError::malformed("missing M02"));
    }

    Ok(CamLayer {
        name: name.to_string(),
        function,
        polarity_positive,
        objects,
    })
}
