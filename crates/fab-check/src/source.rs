//! Bounded ZIP reader and member dispatch (plan §11.2).

use crate::error::CheckError;
use crate::limits::*;

const LOCAL_SIG: u32 = 0x0403_4b50;
const CENTRAL_SIG: u32 = 0x0201_4b50;
const EOCD_SIG: u32 = 0x0605_4b50;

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

fn u16_at(b: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(off..off + 2)?.try_into().ok()?))
}
fn u32_at(b: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(off..off + 4)?.try_into().ok()?))
}

/// Parse a deterministic stored ZIP into ordered `(name, bytes)` members,
/// validating membership, order, compression, CRC, and limits.
pub fn parse_zip(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, CheckError> {
    if bytes.len() as u64 > ZIP_MAX_COMPRESSED {
        return Err(CheckError::limit("ZIP exceeds compressed limit"));
    }
    // Locate EOCD (last 22 bytes at minimum, plus optional comment).
    let n = bytes.len();
    if n < 22 {
        return Err(CheckError::malformed("ZIP too short"));
    }
    let mut eocd_off = None;
    let search_start = n.saturating_sub(22 + 65535);
    for i in (search_start..=(n - 22)).rev() {
        if u32_at(bytes, i) == Some(EOCD_SIG) {
            eocd_off = Some(i);
            break;
        }
    }
    let Some(eocd) = eocd_off else {
        return Err(CheckError::malformed("missing end-of-central-directory"));
    };
    let count = u16_at(bytes, eocd + 10).ok_or_else(|| CheckError::malformed("bad EOCD"))? as usize;
    let central_size =
        u32_at(bytes, eocd + 12).ok_or_else(|| CheckError::malformed("bad EOCD"))? as usize;
    let central_off =
        u32_at(bytes, eocd + 16).ok_or_else(|| CheckError::malformed("bad EOCD"))? as usize;
    if count > ZIP_MAX_MEMBERS {
        return Err(CheckError::limit("too many ZIP members"));
    }
    if central_off + central_size > n {
        return Err(CheckError::malformed("central directory out of range"));
    }

    let mut members: Vec<(String, Vec<u8>)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut cursor = central_off;
    let mut total_uncompressed: u64 = 0;
    for _ in 0..count {
        if u32_at(bytes, cursor) != Some(CENTRAL_SIG) {
            return Err(CheckError::malformed("bad central directory signature"));
        }
        let method = u16_at(bytes, cursor + 10).ok_or_else(|| CheckError::malformed("bad CD"))?;
        if method != 0 {
            return Err(CheckError::malformed("unsupported compression method"));
        }
        let crc = u32_at(bytes, cursor + 16).ok_or_else(|| CheckError::malformed("bad CD"))?;
        let csize =
            u32_at(bytes, cursor + 20).ok_or_else(|| CheckError::malformed("bad CD"))? as u64;
        let usize_ =
            u32_at(bytes, cursor + 24).ok_or_else(|| CheckError::malformed("bad CD"))? as u64;
        let name_len =
            u16_at(bytes, cursor + 28).ok_or_else(|| CheckError::malformed("bad CD"))? as usize;
        let extra_len =
            u16_at(bytes, cursor + 30).ok_or_else(|| CheckError::malformed("bad CD"))? as usize;
        let comment_len =
            u16_at(bytes, cursor + 32).ok_or_else(|| CheckError::malformed("bad CD"))? as usize;
        let local_off =
            u32_at(bytes, cursor + 42).ok_or_else(|| CheckError::malformed("bad CD"))? as usize;

        let name_start = cursor + 46;
        if name_len > ZIP_MAX_NAME {
            return Err(CheckError::limit("member name too long"));
        }
        let name = std::str::from_utf8(
            bytes
                .get(name_start..name_start + name_len)
                .ok_or_else(|| CheckError::malformed("bad name"))?,
        )
        .map_err(|_| CheckError::malformed("non-UTF-8 member name"))?
        .to_string();

        if extra_len != 0 || comment_len != 0 {
            return Err(CheckError::malformed("unexpected extra/comment in ZIP"));
        }
        if name.contains('/') || name.contains('\\') || name.contains("..") || name.starts_with('/')
        {
            return Err(CheckError::malformed("invalid member path"));
        }
        let folded = name.to_lowercase();
        if seen.contains(&name) {
            return Err(CheckError::malformed("duplicate member name"));
        }
        if seen.iter().any(|s| s.to_lowercase() == folded) {
            return Err(CheckError::malformed("case-colliding member name"));
        }
        seen.push(name.clone());

        if csize > ZIP_MAX_MEMBER || usize_ > ZIP_MAX_MEMBER {
            return Err(CheckError::limit("member exceeds size limit"));
        }
        total_uncompressed += usize_;
        if total_uncompressed > ZIP_MAX_UNCOMPRESSED {
            return Err(CheckError::limit("total uncompressed exceeds limit"));
        }

        // Read local header to verify stored + no data descriptor.
        if u32_at(bytes, local_off) != Some(LOCAL_SIG) {
            return Err(CheckError::malformed("bad local header"));
        }
        let local_method =
            u16_at(bytes, local_off + 8).ok_or_else(|| CheckError::malformed("bad local"))?;
        if local_method != 0 {
            return Err(CheckError::malformed("unsupported compression method"));
        }
        let local_name_len = u16_at(bytes, local_off + 26)
            .ok_or_else(|| CheckError::malformed("bad local"))?
            as usize;
        let local_extra_len = u16_at(bytes, local_off + 28)
            .ok_or_else(|| CheckError::malformed("bad local"))?
            as usize;
        let data_off = local_off + 30 + local_name_len + local_extra_len;
        let data = bytes
            .get(data_off..data_off + csize as usize)
            .ok_or_else(|| CheckError::malformed("bad local data"))?;
        if crc32(data) != crc {
            return Err(CheckError::malformed("CRC mismatch"));
        }
        members.push((name, data.to_vec()));

        cursor += 46 + name_len + extra_len + comment_len;
    }

    Ok(members)
}
