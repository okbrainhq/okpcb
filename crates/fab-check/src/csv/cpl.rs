//! CPL CSV parse-back (plan §12.8).

use crate::csv::parse_csv;
use crate::error::CheckError;
use crate::gerber::macro_eval::parse_decimal;
use crate::model::ParsedCplPlacement;

const HEADER: [&str; 7] = [
    "Designator",
    "Mid X",
    "Mid Y",
    "Rotation",
    "Layer",
    "Value",
    "Package",
];

/// Parse CPL bytes into placements, validating fixed decimals and side/rotation.
pub fn parse_cpl(bytes: &[u8]) -> Result<Vec<ParsedCplPlacement>, CheckError> {
    let (header, records) = parse_csv(bytes)?;
    if header != HEADER {
        return Err(CheckError::malformed("unexpected CPL header"));
    }
    let mut out = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (i, r) in records.iter().enumerate() {
        let designator = r[0].clone();
        let mid_x = parse_decimal_exact(&r[1], 4)
            .ok_or_else(|| CheckError::malformed(format!("row {i}: bad Mid X")))?;
        let mid_y = parse_decimal_exact(&r[2], 4)
            .ok_or_else(|| CheckError::malformed(format!("row {i}: bad Mid Y")))?;
        let rotation = parse_decimal_exact(&r[3], 3)
            .ok_or_else(|| CheckError::malformed(format!("row {i}: bad Rotation")))?;
        let layer = r[4].clone();
        if layer != "Top" && layer != "Bottom" {
            return Err(CheckError::malformed("invalid layer"));
        }
        let value = r[5].clone();
        let package = r[6].clone();
        if seen.contains(&designator) {
            return Err(CheckError::malformed(format!(
                "duplicate designator `{designator}`"
            )));
        }
        seen.push(designator.clone());
        out.push(ParsedCplPlacement {
            designator,
            mid_x_um: mid_x,
            mid_y_um: mid_y,
            rotation_mdeg: rotation,
            layer,
            value,
            package,
        });
    }
    Ok(out)
}

/// Parse a fixed-decimal value (mm or degrees) with an exact number of decimals,
/// returning micrometres / millidegrees.
fn parse_decimal_exact(s: &str, decimals: u32) -> Option<i64> {
    if s.contains('e') || s.contains('E') {
        return None;
    }
    let (_, frac_part) = match s.split_once('.') {
        Some((i, f)) => (i, f),
        None => return None, // must have an explicit decimal point
    };
    if frac_part.len() != decimals as usize {
        return None;
    }
    let rational = parse_decimal(s)?;
    // multiply by 1000 (um per mm / mdeg per deg).
    let v = rational.num * 1000 / rational.den;
    Some(v as i64)
}
