//! Bounded checked-rational AM evaluator (plan §11.3).

use crate::error::CheckError;
use crate::limits::CAM_MAX_MACRO_VERTICES;

/// An exact rational value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rational {
    pub num: i128,
    pub den: i128,
}

impl Rational {
    pub fn int(v: i128) -> Self {
        Self { num: v, den: 1 }
    }
}

/// Parse a decimal literal (with optional sign and fraction) into a rational.
pub fn parse_decimal(s: &str) -> Option<Rational> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let (neg, rest) = if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else {
        (false, s.strip_prefix('+').unwrap_or(s))
    };
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, f),
        None => (rest, ""),
    };
    if int_part.is_empty() && frac_part.is_empty() {
        return None;
    }
    if !int_part.chars().all(|c| c.is_ascii_digit())
        || !frac_part.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let ip: i128 = if int_part.is_empty() {
        0
    } else {
        int_part.parse().ok()?
    };
    let fp_digits = frac_part.len() as u32;
    let fp: i128 = if frac_part.is_empty() {
        0
    } else {
        frac_part.parse().ok()?
    };
    let den = 10i128.pow(fp_digits);
    let num = ip * den + fp;
    let num = if neg { -num } else { num };
    Some(Rational { num, den })
}

/// Round a rational (in mm) to micrometres (half away from zero).
pub fn rational_to_um(r: &Rational) -> i64 {
    let mm = r.num * 1000;
    let d = r.den;
    let sign = if mm < 0 { -1i128 } else { 1i128 };
    let abs = mm.abs();
    (sign * ((2 * abs + d) / (2 * d))) as i64
}

/// One parsed AM primitive (`code,param,...`).
#[derive(Debug, Clone)]
pub struct AmPrimitive {
    pub code: i64,
    pub params: Vec<String>,
}

/// Parse an AM body (primitives separated by `*`) into primitive records.
pub fn parse_am(body: &str) -> Result<Vec<AmPrimitive>, CheckError> {
    let mut out = Vec::new();
    for chunk in body.split('*') {
        let chunk = chunk.trim();
        if chunk.is_empty() {
            continue;
        }
        let mut parts = chunk.split(',');
        let code = parts
            .next()
            .and_then(|c| c.trim().parse::<i64>().ok())
            .ok_or_else(|| CheckError::malformed("bad macro primitive code"))?;
        let params: Vec<String> = parts.map(|p| p.trim().to_string()).collect();
        if params.len() > CAM_MAX_MACRO_VERTICES * 2 + 8 {
            return Err(CheckError::limit("macro primitive too large"));
        }
        out.push(AmPrimitive { code, params });
    }
    Ok(out)
}

/// Extract outline rings from primitive-4 records (literal decimal coords).
///
/// Returns `(exposure, Vec<(x_um, y_um)>)` for each outline primitive.
#[allow(clippy::type_complexity)]
pub fn outline_primitives(
    prims: &[AmPrimitive],
) -> Result<Vec<(bool, Vec<(i64, i64)>)>, CheckError> {
    let mut out = Vec::new();
    for p in prims {
        if p.code != 4 {
            continue;
        }
        if p.params.len() < 4 {
            return Err(CheckError::malformed("outline primitive too short"));
        }
        let exposure = p.params[0]
            .parse::<i64>()
            .map_err(|_| CheckError::malformed("bad exposure"))?;
        let n = p.params[1]
            .parse::<i64>()
            .map_err(|_| CheckError::malformed("bad vertex count"))?;
        if n < 1 {
            return Err(CheckError::malformed("outline needs vertices"));
        }
        let mut coords: Vec<(i64, i64)> = Vec::new();
        let pairs = p
            .params
            .iter()
            .skip(2)
            .map(|s| s.as_str())
            .collect::<Vec<_>>();
        // The coordinate list is (start_x, start_y) then (n) more pairs.
        let mut idx = 0;
        let read = |idx: &mut usize| -> Result<(i64, i64), CheckError> {
            let x = pairs
                .get(*idx)
                .and_then(|s| parse_decimal(s))
                .ok_or_else(|| CheckError::malformed("bad coord"))?;
            let y = pairs
                .get(*idx + 1)
                .and_then(|s| parse_decimal(s))
                .ok_or_else(|| CheckError::malformed("bad coord"))?;
            *idx += 2;
            Ok((rational_to_um(&x), rational_to_um(&y)))
        };
        let start = read(&mut idx)?;
        coords.push(start);
        for _ in 0..n {
            coords.push(read(&mut idx)?);
        }
        out.push((exposure == 1, coords));
    }
    Ok(out)
}
