//! Deterministic UTF-8 / RFC-4180 CSV byte writer.
//!
//! Every file is UTF-8 with one leading BOM (`EF BB BF`), CRLF record
//! separators (including one final CRLF), no blank records, and RFC-4180
//! quoting: a field is quoted iff it contains a comma, quote, CR, or LF, with
//! embedded quotes doubled. User values are never trimmed.

/// Quote a single field per RFC-4180.
pub fn escape_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\r') || field.contains('\n') {
        let mut s = String::with_capacity(field.len() + 2);
        s.push('"');
        for c in field.chars() {
            if c == '"' {
                s.push('"');
            }
            s.push(c);
        }
        s.push('"');
        s
    } else {
        field.to_string()
    }
}

/// Write one CSV record (LF/CRLF not added).
fn write_record(out: &mut Vec<u8>, fields: &[String]) {
    let line = fields
        .iter()
        .map(|f| escape_field(f))
        .collect::<Vec<_>>()
        .join(",");
    out.extend_from_slice(line.as_bytes());
    out.extend_from_slice(b"\r\n");
}

/// Render a full CSV document (BOM + header + rows, each CRLF-terminated).
pub fn render_csv(header: &[&str], rows: &[Vec<String>]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    let header: Vec<String> = header.iter().map(|s| s.to_string()).collect();
    write_record(&mut out, &header);
    for row in rows {
        write_record(&mut out, row);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting_rules() {
        assert_eq!(escape_field("plain"), "plain");
        assert_eq!(escape_field("a,b"), "\"a,b\"");
        assert_eq!(escape_field("a\"b"), "\"a\"\"b\"");
        assert_eq!(escape_field("a\nb"), "\"a\nb\"");
        assert_eq!(escape_field(""), "");
    }

    #[test]
    fn render_has_bom_and_crlf() {
        let bytes = render_csv(&["A", "B"], &[vec!["x".into(), "y".into()]]);
        assert!(bytes.starts_with(&[0xEF, 0xBB, 0xBF]));
        assert!(bytes.ends_with(b"\r\n"));
        let body = String::from_utf8(bytes[3..].to_vec()).unwrap();
        assert_eq!(body, "A,B\r\nx,y\r\n");
    }
}
