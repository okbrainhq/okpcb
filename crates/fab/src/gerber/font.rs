//! Deterministic single-stroke vector font for silkscreen text (plan §8.6).
//!
//! One repository-embedded, versioned, single-stroke ASCII font. No system font,
//! shaping library, or host locale is used. Each glyph is a set of straight
//! strokes on a fixed grid; unsupported code points are reported to the caller
//! as `FAB_UNSUPPORTED_TEXT` rather than silently replaced.
//!
//! The font covers uppercase `A-Z`, digits `0-9`, space, and a small set of
//! punctuation used by typical reference designators.

/// The font version (bumped when glyph data changes).
pub const FONT_VERSION: &str = "okpcb-stroke-v1";

/// A single stroke segment on the font grid: `(from, to)`.
type Segment = ((i64, i64), (i64, i64));

/// The nominal grid: 6 wide (0..=5) by 8 tall (0..=7), baseline at y=1.
pub const GRID_W: i64 = 5;
pub const GRID_H: i64 = 7;

/// Return the stroke segments for a glyph, or `None` when unsupported.
pub fn glyph(c: char) -> Option<Vec<Segment>> {
    let s = |a: (i64, i64), b: (i64, i64)| (a, b);
    let segs = match c {
        ' ' => vec![],
        '-' => vec![s((0, 4), (5, 4))],
        '_' => vec![s((0, 0), (5, 0))],
        '.' => vec![s((1, 1), (1, 1))],
        '/' => vec![s((0, 0), (5, 7))],
        '+' => vec![s((2, 2), (2, 5)), s((0, 3), (4, 3))],
        '(' => vec![s((4, 0), (2, 3)), s((2, 3), (4, 7))],
        ')' => vec![s((1, 0), (3, 3)), s((3, 3), (1, 7))],
        '0' => vec![
            s((1, 1), (4, 1)),
            s((4, 1), (4, 6)),
            s((4, 6), (1, 6)),
            s((1, 6), (1, 1)),
            s((4, 6), (1, 1)),
        ],
        '1' => vec![s((2, 1), (3, 2)), s((3, 2), (3, 7)), s((1, 7), (4, 7))],
        '2' => vec![
            s((1, 6), (2, 7)),
            s((2, 7), (4, 7)),
            s((4, 7), (4, 5)),
            s((4, 5), (1, 2)),
            s((1, 2), (1, 1)),
            s((1, 1), (5, 1)),
        ],
        '3' => vec![
            s((1, 7), (4, 7)),
            s((4, 7), (4, 4)),
            s((1, 4), (4, 4)),
            s((4, 4), (4, 1)),
            s((4, 1), (1, 1)),
        ],
        '4' => vec![s((3, 7), (3, 1)), s((3, 7), (1, 3)), s((1, 3), (5, 3))],
        '5' => vec![
            s((4, 7), (1, 7)),
            s((1, 7), (1, 4)),
            s((1, 4), (4, 4)),
            s((4, 4), (4, 1)),
            s((4, 1), (1, 1)),
        ],
        '6' => vec![
            s((4, 7), (1, 7)),
            s((1, 7), (1, 1)),
            s((1, 1), (4, 1)),
            s((4, 1), (4, 4)),
            s((4, 4), (1, 4)),
        ],
        '7' => vec![s((1, 7), (4, 7)), s((4, 7), (2, 1))],
        '8' => vec![
            s((1, 4), (4, 4)),
            s((1, 7), (1, 1)),
            s((1, 1), (4, 1)),
            s((4, 1), (4, 7)),
            s((4, 7), (1, 7)),
        ],
        '9' => vec![
            s((4, 1), (1, 1)),
            s((1, 1), (1, 4)),
            s((1, 4), (4, 4)),
            s((4, 4), (4, 7)),
            s((4, 7), (1, 7)),
        ],
        'A' => vec![s((1, 1), (2, 7)), s((2, 7), (4, 1)), s((1, 4), (4, 4))],
        'B' => vec![
            s((1, 1), (1, 7)),
            s((1, 7), (3, 7)),
            s((3, 7), (4, 6)),
            s((4, 6), (4, 4)),
            s((4, 4), (1, 4)),
            s((1, 4), (4, 4)),
            s((4, 4), (4, 2)),
            s((4, 2), (3, 1)),
            s((3, 1), (1, 1)),
        ],
        'C' => vec![s((4, 7), (1, 7)), s((1, 7), (1, 1)), s((1, 1), (4, 1))],
        'D' => vec![
            s((1, 1), (1, 7)),
            s((1, 7), (3, 7)),
            s((3, 7), (4, 6)),
            s((4, 6), (4, 2)),
            s((4, 2), (3, 1)),
            s((3, 1), (1, 1)),
        ],
        'E' => vec![
            s((4, 7), (1, 7)),
            s((1, 7), (1, 1)),
            s((1, 1), (4, 1)),
            s((1, 4), (3, 4)),
        ],
        'F' => vec![s((4, 7), (1, 7)), s((1, 7), (1, 1)), s((1, 4), (3, 4))],
        'G' => vec![
            s((4, 7), (1, 7)),
            s((1, 7), (1, 1)),
            s((1, 1), (4, 1)),
            s((4, 1), (4, 4)),
            s((4, 4), (2, 4)),
        ],
        'H' => vec![s((1, 1), (1, 7)), s((4, 1), (4, 7)), s((1, 4), (4, 4))],
        'I' => vec![s((2, 1), (2, 7)), s((1, 1), (3, 1)), s((1, 7), (3, 7))],
        'J' => vec![s((4, 7), (4, 2)), s((4, 2), (3, 1)), s((3, 1), (2, 1))],
        'K' => vec![s((1, 1), (1, 7)), s((4, 7), (1, 4)), s((1, 4), (4, 1))],
        'L' => vec![s((1, 7), (1, 1)), s((1, 1), (4, 1))],
        'M' => vec![
            s((1, 1), (1, 7)),
            s((1, 7), (3, 4)),
            s((3, 4), (5, 7)),
            s((5, 7), (5, 1)),
        ],
        'N' => vec![s((1, 1), (1, 7)), s((1, 7), (4, 1)), s((4, 1), (4, 7))],
        'O' => vec![
            s((1, 1), (1, 7)),
            s((1, 7), (4, 7)),
            s((4, 7), (4, 1)),
            s((4, 1), (1, 1)),
        ],
        'P' => vec![
            s((1, 1), (1, 7)),
            s((1, 7), (4, 7)),
            s((4, 7), (4, 4)),
            s((4, 4), (1, 4)),
        ],
        'Q' => vec![
            s((1, 1), (1, 7)),
            s((1, 7), (4, 7)),
            s((4, 7), (4, 2)),
            s((4, 2), (3, 1)),
            s((3, 1), (1, 1)),
            s((3, 1), (5, 0)),
        ],
        'R' => vec![
            s((1, 1), (1, 7)),
            s((1, 7), (4, 7)),
            s((4, 7), (4, 4)),
            s((4, 4), (1, 4)),
            s((1, 4), (4, 1)),
        ],
        'S' => vec![
            s((4, 7), (1, 7)),
            s((1, 7), (1, 4)),
            s((1, 4), (4, 4)),
            s((4, 4), (4, 1)),
            s((4, 1), (1, 1)),
        ],
        'T' => vec![s((2, 1), (2, 7)), s((1, 7), (4, 7))],
        'U' => vec![s((1, 7), (1, 1)), s((1, 1), (4, 1)), s((4, 1), (4, 7))],
        'V' => vec![s((1, 7), (2, 1)), s((2, 1), (4, 7))],
        'W' => vec![
            s((1, 7), (1, 1)),
            s((1, 1), (3, 4)),
            s((3, 4), (5, 1)),
            s((5, 1), (5, 7)),
        ],
        'X' => vec![s((1, 1), (4, 7)), s((4, 1), (1, 7))],
        'Y' => vec![s((1, 7), (2, 4)), s((4, 7), (2, 4)), s((2, 4), (2, 1))],
        'Z' => vec![s((1, 7), (4, 7)), s((4, 7), (1, 1)), s((1, 1), (4, 1))],
        _ => return None,
    };
    Some(segs)
}

/// Whether a glyph is supported by the embedded font.
pub fn is_supported(c: char) -> bool {
    glyph(c).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_and_uppercase_are_supported() {
        for c in '0'..='9' {
            assert!(is_supported(c));
        }
        for c in 'A'..='Z' {
            assert!(is_supported(c));
        }
    }

    #[test]
    fn unsupported_glyphs_are_rejected() {
        assert!(!is_supported('a'));
        assert!(!is_supported('€'));
        assert!(!is_supported('\n'));
    }
}
