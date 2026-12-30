//! Reading zip files.

use std::collections::HashMap;

use anyhow::{Context, Result};

fn u16_at(b: &[u8], i: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as usize)
}

fn u32_at(b: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize)
}

/// The files of a zip, by name in small letters and without folders. What is
/// damaged or packed in a way other than the usual is left out.
///
/// `most` is how large all of them may be together, as a small zip can hold
/// more than the memory.
pub fn read(b: &[u8], most: usize) -> Result<HashMap<String, Vec<u8>>> {
    let from = b.len().saturating_sub(65_557);
    let end = b[from..].windows(4).rposition(|w| w == b"PK\x05\x06");
    let end = from + end.context("This is not a zip file")?;
    let n = u16_at(b, end + 10).unwrap_or(0);
    let mut at = u32_at(b, end + 16).context("This is not a zip file")?;
    let mut out = HashMap::new();
    let mut left = most;
    for _ in 0..n {
        if b.get(at..at + 4) != Some(b"PK\x01\x02") {
            break;
        }
        let one = || {
            let how = u16_at(b, at + 10)?;
            let (packed, size) = (u32_at(b, at + 20)?, u32_at(b, at + 24)?);
            let name = b.get(at + 46..at + 46 + u16_at(b, at + 28)?)?;
            let name = String::from_utf8_lossy(name).to_lowercase();
            let name = name.rsplit(['/', '\\']).next()?.to_string();
            let head = u32_at(b, at + 42)?;
            let data = head + 30 + u16_at(b, head + 26)? + u16_at(b, head + 28)?;
            let data = b.get(data..data.checked_add(packed)?)?;
            if name.is_empty() || size > left {
                return None;
            }
            let file = match how {
                0 => data.to_vec(),
                8 => miniz_oxide::inflate::decompress_to_vec_with_limit(data, size).ok()?,
                _ => return None,
            };
            Some((name, file))
        };
        if let Some((name, file)) = one() {
            left -= file.len().min(left);
            out.insert(name, file);
        }
        let long = |i| u16_at(b, at + i).unwrap_or(0);
        at += 46 + long(28) + long(30) + long(32);
    }
    Ok(out)
}
