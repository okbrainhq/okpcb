//! Wiring projection layout constants and geometry (plan §7.3).

/// Minimum projected width in SVG user units.
pub const MIN_WIDTH: i64 = 640;
/// Minimum projected height in SVG user units.
pub const MIN_HEIGHT: i64 = 320;
/// Left margin to the unit bodies.
pub const LEFT_MARGIN: i64 = 32;
/// Top margin to the first unit.
pub const TOP_MARGIN: i64 = 160;
/// Width of one symbol unit body.
pub const UNIT_WIDTH: i64 = 280;
/// Height of a unit header band.
pub const UNIT_HEADER_H: i64 = 32;
/// Vertical pitch of one pin row.
pub const PIN_ROW_H: i64 = 22;
/// Vertical padding inside a unit (above and below the pin rows).
pub const UNIT_V_PADDING: i64 = 8;
/// Vertical gap between adjacent units.
pub const UNIT_GAP_Y: i64 = 18;
/// X of the first net rail.
pub const NET_START_X: i64 = 360;
/// Horizontal pitch between net rails.
pub const NET_PITCH_X: i64 = 28;
/// Right padding beyond the last net rail.
pub const RIGHT_PADDING: i64 = 96;
/// Bottom padding below the last unit.
pub const BOTTOM_PADDING: i64 = 32;

/// The X coordinate of every pin terminal (the unit right edge).
pub fn pin_x() -> i64 {
    LEFT_MARGIN + UNIT_WIDTH
}

/// Height of a unit body with `pins` pins.
pub fn unit_height(pins: usize) -> i64 {
    UNIT_HEADER_H + 2 * UNIT_V_PADDING + pins as i64 * PIN_ROW_H
}

/// The Y coordinate of the `i`-th pin of a unit whose top edge is `unit_y`.
pub fn pin_y(unit_y: i64, i: usize) -> i64 {
    unit_y + UNIT_HEADER_H + UNIT_V_PADDING + PIN_ROW_H / 2 + i as i64 * PIN_ROW_H
}

/// The X coordinate of the `n`-th net rail (0-based).
pub fn rail_x(n: usize) -> i64 {
    NET_START_X + n as i64 * NET_PITCH_X
}
