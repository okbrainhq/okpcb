//! Gerber command lexer: bytes → commands with source location.
//!
//! A `%`-prefixed command spans from `%` to the closing `*%`; every other command
//! (G/D/M and coordinate operations) ends at the next `*`.

use crate::error::CheckError;
use crate::limits::CAM_MAX_TOKEN;

/// One command (the `*`/`*%` terminator is excluded).
#[derive(Debug, Clone)]
pub struct Command {
    pub text: String,
    pub line: usize,
}

/// Tokenize a Gerber file into commands.
pub fn lex(bytes: &[u8]) -> Result<Vec<Command>, CheckError> {
    let mut out = Vec::new();
    let mut line = 1usize;
    let mut i = 0usize;
    let n = bytes.len();

    while i < n {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            i += 1;
            continue;
        }
        if b == b'\r' || b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        let (text_end, next_i) = if b == b'%' {
            // `%...*%` command: scan for the closing `*%`.
            let mut j = start;
            let mut end = None;
            while j < n {
                if j + 1 < n && bytes[j] == b'*' && bytes[j + 1] == b'%' {
                    end = Some(j);
                    break;
                }
                if bytes[j] == b'\n' {
                    line += 1;
                }
                j += 1;
            }
            let Some(e) = end else {
                return Err(CheckError::malformed("unterminated `%` command"));
            };
            (e, e + 2)
        } else {
            let mut j = start;
            while j < n && bytes[j] != b'*' {
                if bytes[j] == b'\n' {
                    line += 1;
                }
                j += 1;
            }
            if j >= n {
                return Err(CheckError::malformed(format!(
                    "unterminated command at line {line}"
                )));
            }
            (j, j + 1)
        };

        let text = std::str::from_utf8(&bytes[start..text_end])
            .map_err(|_| CheckError::malformed("non-UTF-8 Gerber command"))?
            .to_string();
        if text.len() > CAM_MAX_TOKEN {
            return Err(CheckError::limit("command too long"));
        }
        out.push(Command { text, line });
        i = next_i;
    }
    Ok(out)
}
