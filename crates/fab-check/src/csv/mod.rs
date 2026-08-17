//! Independent BOM/CPL CSV parsers (plan §12.7/§12.8).

pub mod bom;
pub mod cpl;

use crate::error::CheckError;
use crate::limits::*;

/// Parse a full CSV document into `(header, records)`.
///
/// Enforces UTF-8 BOM, RFC-4180 quoting, CRLF record separators, field-count
/// consistency, and size limits.
pub fn parse_csv(bytes: &[u8]) -> Result<(Vec<String>, Vec<Vec<String>>), CheckError> {
    if bytes.len() > CSV_MAX_BYTES {
        return Err(CheckError::limit("CSV exceeds size limit"));
    }
    if bytes.len() < 3 || bytes[0..3] != [0xEF, 0xBB, 0xBF] {
        return Err(CheckError::malformed("missing UTF-8 BOM"));
    }
    let text =
        std::str::from_utf8(&bytes[3..]).map_err(|_| CheckError::malformed("invalid UTF-8"))?;

    let mut records: Vec<Vec<String>> = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            match c {
                '"' => {
                    if chars.peek() == Some(&'"') {
                        chars.next();
                        field.push('"');
                    } else {
                        in_quotes = false;
                    }
                }
                _ => field.push(c),
            }
        } else {
            match c {
                '"' => in_quotes = true,
                ',' => {
                    fields.push(std::mem::take(&mut field));
                    if fields.len() > CSV_MAX_FIELDS {
                        return Err(CheckError::limit("too many CSV fields"));
                    }
                }
                '\r' => {
                    // Expect LF.
                    if chars.next() != Some('\n') {
                        return Err(CheckError::malformed("CR not followed by LF"));
                    }
                    fields.push(std::mem::take(&mut field));
                    if fields.len() > CSV_MAX_FIELDS {
                        return Err(CheckError::limit("too many CSV fields"));
                    }
                    records.push(std::mem::take(&mut fields));
                    if records.len() > CSV_MAX_RECORDS {
                        return Err(CheckError::limit("too many CSV records"));
                    }
                }
                '\n' => {
                    return Err(CheckError::malformed("bare LF record separator"));
                }
                _ => field.push(c),
            }
        }
        if field.len() > CSV_MAX_FIELD {
            return Err(CheckError::limit("CSV field too long"));
        }
    }
    if in_quotes {
        return Err(CheckError::malformed("unterminated quote"));
    }
    if !field.is_empty() || !fields.is_empty() {
        fields.push(field);
        records.push(fields);
        if records.len() > CSV_MAX_RECORDS {
            return Err(CheckError::limit("too many CSV records"));
        }
    }
    if records.is_empty() {
        return Err(CheckError::malformed("empty CSV"));
    }
    let header = records.remove(0);
    let n = header.len();
    for r in &records {
        if r.len() != n {
            return Err(CheckError::malformed("inconsistent field count"));
        }
    }
    Ok((header, records))
}
