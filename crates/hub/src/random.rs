//! The single seam to the operating system CSPRNG.

use crate::error::HubError;

/// Fill `bytes` from the OS CSPRNG.
pub(crate) fn bytes<const N: usize>() -> Result<[u8; N], HubError> {
    let mut out = [0u8; N];
    getrandom::fill(&mut out).map_err(|_| HubError::RandomUnavailable)?;
    Ok(out)
}

/// Lowercase hex of `bytes`.
pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}
