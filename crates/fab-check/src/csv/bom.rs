//! BOM CSV parse-back (plan §12.7).

use crate::csv::parse_csv;
use crate::error::CheckError;
use crate::model::ParsedBomGroup;

const HEADER: [&str; 5] = [
    "Designator",
    "Footprint",
    "Quantity",
    "Value",
    "LCSC Part #",
];

/// Parse BOM bytes into groups, validating header, quantities, and designators.
pub fn parse_bom(bytes: &[u8]) -> Result<Vec<ParsedBomGroup>, CheckError> {
    let (header, records) = parse_csv(bytes)?;
    if header != HEADER {
        return Err(CheckError::malformed("unexpected BOM header"));
    }
    let mut groups = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (i, r) in records.iter().enumerate() {
        let designator = r[0].clone();
        let footprint = r[1].clone();
        let quantity = r[2]
            .parse::<i64>()
            .map_err(|_| CheckError::malformed(format!("row {i}: bad quantity")))?;
        let value = r[3].clone();
        let lcsc = r[4].clone();

        // Designator list is comma+space separated (with RFC-4180 quoting already
        // handled at the field level).
        let designators: Vec<String> = designator.split(", ").map(str::to_string).collect();
        if designators.iter().any(|d| d.is_empty()) {
            return Err(CheckError::malformed("empty designator"));
        }
        if quantity != designators.len() as i64 || quantity <= 0 {
            return Err(CheckError::malformed("quantity does not match designators"));
        }
        for d in &designators {
            if seen.contains(d) {
                return Err(CheckError::malformed(format!("duplicate designator `{d}`")));
            }
            seen.push(d.clone());
        }
        if !lcsc.is_empty() && !lcsc.starts_with('C') {
            return Err(CheckError::malformed("invalid LCSC syntax"));
        }
        groups.push(ParsedBomGroup {
            designators,
            footprint,
            quantity,
            value,
            lcsc,
        });
    }
    Ok(groups)
}
