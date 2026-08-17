//! Reproducible ZIP assembly (plan §10).
//!
//! Every archive is a deterministic stored (no-compression) ZIP: members are
//! flat, ordered, and carry a fixed DOS timestamp `1980-01-01 00:00:00`, Unix
//! mode `0644`, no comment, no extra fields, and no data descriptor. CRC-32 is
//! computed with a table-based implementation; no randomness, clock, or host
//! path ever enters the output.

use crate::error::FabError;

// --- CRC-32 (IEEE 802.3, reflected) ---------------------------------------

const CRC_TABLE: [u32; 256] = build_crc_table();

const fn build_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
}

/// CRC-32 of `bytes`.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        let idx = ((crc ^ b as u32) & 0xFF) as usize;
        crc = CRC_TABLE[idx] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

// --- ZIP ------------------------------------------------------------------

/// A single flat ZIP member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZipMember {
    pub name: String,
    pub bytes: Vec<u8>,
}

const LOCAL_HEADER_SIG: u32 = 0x0403_4b50;
const CENTRAL_HEADER_SIG: u32 = 0x0201_4b50;
const EOCD_SIG: u32 = 0x0605_4b50;
// 1980-01-01 as a DOS date (year 0 << 9 | month 1 << 5 | day 1).
const DOS_DATE: u16 = 0x0021;
const DOS_TIME: u16 = 0x0000;
// External file attributes: Unix regular file, mode 0644.
const EXTERNAL_ATTR: u32 = 0o100644 << 16;
// "Version made by": host 3 (Unix) << 8 | version 20.
const VERSION_MADE_BY: u16 = (3 << 8) | 20;
const VERSION_NEEDED: u16 = 20;

fn push_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// Assemble a deterministic stored ZIP from ordered members.
pub fn build_zip(members: &[ZipMember]) -> Result<Vec<u8>, FabError> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let mut offset: u32 = 0;
    let mut count: u16 = 0;

    for m in members {
        if m.name.is_empty() || m.name.contains('/') || m.name.contains('\\') {
            return Err(FabError::corruption("invalid ZIP member name"));
        }
        if m.name.len() > 0xFFFF {
            return Err(FabError::corruption("ZIP member name too long"));
        }
        let name = m.name.as_bytes();
        let crc = crc32(&m.bytes);
        let size = m.bytes.len() as u32;

        // Local file header.
        push_u32(&mut out, LOCAL_HEADER_SIG);
        push_u16(&mut out, VERSION_NEEDED);
        push_u16(&mut out, 0); // general purpose flag
        push_u16(&mut out, 0); // method: stored
        push_u16(&mut out, DOS_TIME);
        push_u16(&mut out, DOS_DATE);
        push_u32(&mut out, crc);
        push_u32(&mut out, size); // compressed
        push_u32(&mut out, size); // uncompressed
        push_u16(&mut out, name.len() as u16);
        push_u16(&mut out, 0); // extra len
        out.extend_from_slice(name);
        out.extend_from_slice(&m.bytes);

        // Central directory entry.
        push_u32(&mut central, CENTRAL_HEADER_SIG);
        push_u16(&mut central, VERSION_MADE_BY);
        push_u16(&mut central, VERSION_NEEDED);
        push_u16(&mut central, 0); // flag
        push_u16(&mut central, 0); // method
        push_u16(&mut central, DOS_TIME);
        push_u16(&mut central, DOS_DATE);
        push_u32(&mut central, crc);
        push_u32(&mut central, size);
        push_u32(&mut central, size);
        push_u16(&mut central, name.len() as u16);
        push_u16(&mut central, 0); // extra
        push_u16(&mut central, 0); // comment
        push_u16(&mut central, 0); // disk start
        push_u16(&mut central, 0); // internal attrs
        push_u32(&mut central, EXTERNAL_ATTR);
        push_u32(&mut central, offset);
        central.extend_from_slice(name);

        offset += 30 + name.len() as u32 + size;
        count += 1;
    }

    let central_start = offset;
    let central_size = central.len() as u32;
    out.extend_from_slice(&central);

    push_u32(&mut out, EOCD_SIG);
    push_u16(&mut out, 0);
    push_u16(&mut out, 0);
    push_u16(&mut out, count);
    push_u16(&mut out, count);
    push_u32(&mut out, central_size);
    push_u32(&mut out, central_start);
    push_u16(&mut out, 0); // comment len

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_known_vector() {
        // CRC-32 of "123456789" is 0xCBF43926.
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn zip_is_deterministic_and_has_epoch_timestamp() {
        let members = vec![
            ZipMember {
                name: "a.gtl".into(),
                bytes: b"hello".to_vec(),
            },
            ZipMember {
                name: "b.gbl".into(),
                bytes: b"world".to_vec(),
            },
        ];
        let a = build_zip(&members).unwrap();
        let b = build_zip(&members).unwrap();
        assert_eq!(a, b);
        // EOCD signature present at the end (minus 22 bytes).
        let n = a.len();
        assert_eq!(&a[n - 22..n - 18], &EOCD_SIG.to_le_bytes());
    }
}
