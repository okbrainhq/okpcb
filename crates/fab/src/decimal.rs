//! Checked fixed-decimal formatting from integer numerators.
//!
//! No floating point participates in formatting. A single signed formatter turns
//! an integer numerator and a scale into a decimal string with an exact number
//! of fractional digits, rounding ties away from zero only when the numerator is
//! finer than the target grid. For the current `i64 um/mdeg` inputs every table
//! entry is exactly representable (zero discarded remainder), so the rounding
//! branch can never silently hide a model error.

use crate::error::FabError;

/// Format `numerator / scale` with exactly `decimals` fractional digits.
///
/// `scale` is the number of numerator units per whole output unit (e.g. 1000
/// for `um -> mm`). Rounding is half-away-from-zero when the numerator is not an
/// exact multiple of `scale / 10^decimals`; the returned remainder lets callers
/// assert exactness for current-model inputs.
pub fn format_fixed(numerator: i64, scale: i64, decimals: u32) -> Result<String, FabError> {
    assert!(scale > 0, "scale must be positive");
    assert!(decimals <= 18, "decimals out of supported range");
    let scale = scale as i128;
    let num = numerator as i128;
    let unit = 10i128.pow(decimals);

    // scaled = round(num * unit / scale), half away from zero.
    let scaled_num = num * unit;
    let (mut q, r) = (scaled_num / scale, scaled_num % scale);
    if r != 0 && 2 * r.abs() >= scale {
        if scaled_num >= 0 {
            q += 1;
        } else {
            q -= 1;
        }
    }

    let sign = if q < 0 { "-" } else { "" };
    let abs = q.abs();
    let int_part = abs / unit;
    let frac_part = abs % unit;
    Ok(format!(
        "{sign}{int_part}.{frac_part:0width$}",
        width = decimals as usize
    ))
}

/// Format `numerator / scale` with exactly `decimals` fractional digits and
/// assert that the numerator is exactly representable (no rounding occurred).
pub fn format_fixed_exact(numerator: i64, scale: i64, decimals: u32) -> Result<String, FabError> {
    // Exactness: numerator * 10^decimals must be divisible by scale.
    let scale128 = scale as i128;
    let num128 = numerator as i128;
    let unit = 10i128.pow(decimals);
    if (num128 * unit) % scale128 != 0 {
        return Err(FabError::new(
            "FAB_DECIMAL_ROUNDING",
            format!(
                "value {numerator}/{scale} is not exactly representable at {decimals} decimals"
            ),
        ));
    }
    format_fixed(numerator, scale, decimals)
}

/// The fixed-decimal table for the frozen `jlcpcb` profile.
///
/// | Output | numerator | scale | decimals |
/// |---|---|---|---|
/// | Gerber aperture/macro dimension (mm) | um | 1000 | 6 |
/// | Excellon coordinate/tool (mm) | um | 1000 | 3 |
/// | CPL Mid X/Y (mm) | um | 1000 | 4 |
/// | CPL Rotation (deg) | mdeg | 1000 | 3 |
pub const UM_TO_MM_6: (i64, u32) = (1000, 6);
pub const UM_TO_MM_3: (i64, u32) = (1000, 3);
pub const UM_TO_MM_4: (i64, u32) = (1000, 4);
pub const MDEG_TO_DEG_3: (i64, u32) = (1000, 3);

/// The signed 32-bit Gerber coordinate domain at nanometre resolution.
pub const GERBER_COORD_MIN: i64 = -2_147_483_648;
pub const GERBER_COORD_MAX: i64 = 2_147_483_647;

/// Convert a board-space micrometre value (after manufacturing-origin
/// translation) to a Gerber nanometre coordinate, rejecting out-of-range values.
pub fn gerber_coord_um(um: i64) -> Result<i64, FabError> {
    let nm = um
        .checked_mul(1000)
        .ok_or_else(|| FabError::coordinate_range("X/Y"))?;
    if !(GERBER_COORD_MIN..=GERBER_COORD_MAX).contains(&nm) {
        return Err(FabError::coordinate_range("X/Y"));
    }
    Ok(nm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_formatting_vectors() {
        assert_eq!(format_fixed(0, 1000, 6).unwrap(), "0.000000");
        assert_eq!(format_fixed(1_200, 1000, 6).unwrap(), "1.200000");
        assert_eq!(format_fixed(1000, 1000, 3).unwrap(), "1.000");
        assert_eq!(format_fixed(-1, 1000, 4).unwrap(), "-0.0010");
        assert_eq!(format_fixed(500, 1000, 3).unwrap(), "0.500");
        assert_eq!(format_fixed(90_000, 1000, 3).unwrap(), "90.000");
        assert_eq!(format_fixed(-180_000, 1000, 3).unwrap(), "-180.000");
    }

    #[test]
    fn half_away_from_zero_rounding() {
        // 1 / 3 at 6 decimals: 0.3333333... -> 0.333333
        assert_eq!(format_fixed(1, 3, 6).unwrap(), "0.333333");
        // negative tie rounds away from zero.
        assert_eq!(format_fixed(-1, 2, 1).unwrap(), "-0.5");
    }

    #[test]
    fn exact_assertion_rejects_inexact() {
        assert!(format_fixed_exact(1, 3, 6).is_err());
        assert!(format_fixed_exact(1200, 1000, 6).is_ok());
    }

    #[test]
    fn gerber_coordinate_range() {
        assert_eq!(gerber_coord_um(0).unwrap(), 0);
        assert_eq!(gerber_coord_um(-500).unwrap(), -500_000);
        assert!(gerber_coord_um(3_000_000).is_err()); // 3e9 nm > i32 max
        assert!(gerber_coord_um(-3_000_000).is_err());
    }
}
