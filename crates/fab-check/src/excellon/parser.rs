//! Independent Excellon 2 parser (plan §11.4).

use crate::error::CheckError;
use crate::gerber::macro_eval::{parse_decimal, rational_to_um};
use crate::model::{ParsedDrill, SlotGeom};
use crate::transform::Pt;

/// A parsed tool diameter (um) keyed by tool number.
fn parse_coord(s: &str) -> Option<i64> {
    parse_decimal(s).map(|r| rational_to_um(&r))
}

/// Parse one Excellon member (bytes) into a drill list.
///
/// `expected_type` is `Some("PTH")` or `Some("NPTH")` derived from the member
/// name; the header `;TYPE=` comment must agree.
pub fn parse_member(
    bytes: &[u8],
    expected_type: Option<&str>,
) -> Result<Vec<ParsedDrill>, CheckError> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| CheckError::malformed("non-UTF-8 Excellon"))?;
    let mut lines = text.lines();

    let first = lines
        .next()
        .ok_or_else(|| CheckError::malformed("empty Excellon"))?;
    if first.trim() != "M48" {
        return Err(CheckError::malformed("missing M48 header"));
    }

    let mut tools: std::collections::BTreeMap<usize, i64> = std::collections::BTreeMap::new();
    let mut declared_type: Option<String> = None;
    let mut in_header = true;
    let mut header_terminated = false;
    let mut drills: Vec<ParsedDrill> = Vec::new();
    let mut current_tool: Option<usize> = None;
    let mut seen_m30 = false;

    for raw in lines {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if seen_m30 {
            return Err(CheckError::malformed("command after M30"));
        }
        if in_header {
            if line == "%" {
                in_header = false;
                header_terminated = true;
                continue;
            }
            if let Some(t) = line.strip_prefix(";TYPE=") {
                declared_type = Some(t.to_string());
                continue;
            }
            if line.starts_with(';')
                || line == "FMAT,2"
                || line == "METRIC,LZ"
                || line == "METRIC,TZ"
            {
                continue;
            }
            if let Some(tool) = parse_tool(line) {
                tools.insert(tool.0, tool.1);
                continue;
            }
            return Err(CheckError::malformed(format!(
                "unexpected header line `{line}`"
            )));
        }
        // Body.
        match line {
            "G90" => continue,
            "G05" => continue,
            "M30" => {
                seen_m30 = true;
                continue;
            }
            _ => {}
        }
        if let Some(tool) = line.strip_prefix('T') {
            let n = tool
                .parse::<usize>()
                .map_err(|_| CheckError::malformed("bad tool select"))?;
            if !tools.contains_key(&n) {
                return Err(CheckError::malformed("unknown tool"));
            }
            current_tool = Some(n);
            continue;
        }
        // A drill hit or slot cycle.
        if let Some(hit) = parse_hit(line) {
            if let Some(tool) = current_tool {
                let diameter = *tools.get(&tool).expect("tool diameter");
                if let Some((a, b)) = hit.slot {
                    drills.push(ParsedDrill {
                        plated: declared_type.as_deref() == Some("PTH"),
                        round: None,
                        slot: Some(SlotGeom {
                            from: a,
                            to: b,
                            width: diameter,
                        }),
                    });
                } else if let Some(p) = hit.round {
                    drills.push(ParsedDrill {
                        plated: declared_type.as_deref() == Some("PTH"),
                        round: Some((p, diameter)),
                        slot: None,
                    });
                }
                continue;
            }
            return Err(CheckError::malformed("hit without selected tool"));
        }
        return Err(CheckError::malformed(format!(
            "unrecognized body line `{line}`"
        )));
    }

    if !header_terminated {
        return Err(CheckError::malformed("missing `%` header terminator"));
    }
    if !seen_m30 {
        return Err(CheckError::malformed("missing M30"));
    }
    if let Some(expected) = expected_type {
        let actual = declared_type.as_deref().unwrap_or("");
        if actual != expected {
            return Err(CheckError::malformed(format!(
                "type mismatch: member implies {expected}, header declares {actual}"
            )));
        }
    }
    Ok(drills)
}

/// Parse a tool definition `T01C0.300` -> `(1, 300um)`.
fn parse_tool(line: &str) -> Option<(usize, i64)> {
    let rest = line.strip_prefix('T')?;
    let (num, diam) = rest.split_once('C')?;
    let n = num.parse::<usize>().ok()?;
    let d = parse_coord(diam)?;
    if d <= 0 {
        return None;
    }
    Some((n, d))
}

struct Hit {
    round: Option<Pt>,
    slot: Option<(Pt, Pt)>,
}

/// Parse a drill hit `X1.234Y5.678` or a slot `X1Y2G85X3Y4`.
fn parse_hit(line: &str) -> Option<Hit> {
    if let Some((start, end)) = line.split_once("G85") {
        let a = parse_xy(start)?;
        let b = parse_xy(end)?;
        Some(Hit {
            round: None,
            slot: Some((a, b)),
        })
    } else {
        let p = parse_xy(line)?;
        Some(Hit {
            round: Some(p),
            slot: None,
        })
    }
}

fn parse_xy(s: &str) -> Option<Pt> {
    let s = s.trim();
    let x_part = s.strip_prefix('X')?;
    let (x, rest) = x_part.split_once('Y')?;
    let x = parse_coord(x)?;
    let y = parse_coord(rest)?;
    Some(Pt::new(x, y))
}
