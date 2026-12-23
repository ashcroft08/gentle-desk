//! Short human pairing codes: created by the hub for one machine, consumed once
//! by the agent, expiring after a bounded lifetime.

use std::collections::BTreeMap;
use std::fmt;

use crate::error::HubError;
use crate::machine_id::MachineId;
use crate::time::Timestamp;

/// How many characters a pairing code has, ignoring its dash.
pub const CODE_CHARS: usize = 8;

/// The default lifetime of a pairing code, in seconds.
pub const DEFAULT_TTL_SECS: Timestamp = 600;

/// Unambiguous alphabet: 32 symbols, no `I`, `O`, `0` or `1`.
const ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// A canonical pairing code, shown as `XXXX-XXXX`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PairingCode(String);

impl PairingCode {
    /// Generate a fresh code from the OS CSPRNG.
    pub fn generate() -> Result<Self, HubError> {
        let raw = crate::random::bytes::<CODE_CHARS>()?;
        let text: String = raw
            .iter()
            .map(|byte| ALPHABET[(byte & 31) as usize] as char)
            .collect();
        Ok(Self(format!("{}-{}", &text[..4], &text[4..])))
    }

    /// The longest human-typed input worth reading: eight symbols plus room for
    /// the dash and a few spaces. Anything longer is refused before it is read.
    const RAW_MAX_BYTES: usize = 64;

    /// Parse a human-typed code, ignoring case, spaces and dashes. Oversized
    /// input is refused up front, so no memory grows with what a caller sends.
    pub fn parse(input: &str) -> Result<Self, HubError> {
        if input.len() > Self::RAW_MAX_BYTES {
            return Err(HubError::InvalidPairingCode);
        }
        let mut chars = Vec::with_capacity(CODE_CHARS);
        for ch in input.chars() {
            if ch == '-' || ch.is_whitespace() {
                continue;
            }
            if chars.len() == CODE_CHARS {
                return Err(HubError::InvalidPairingCode);
            }
            let upper = ch.to_ascii_uppercase();
            if !upper.is_ascii() || !ALPHABET.contains(&(upper as u8)) {
                return Err(HubError::InvalidPairingCode);
            }
            chars.push(upper as u8);
        }
        if chars.len() != CODE_CHARS {
            return Err(HubError::InvalidPairingCode);
        }
        let text = String::from_utf8(chars).map_err(|_| HubError::InvalidPairingCode)?;
        Ok(Self(format!("{}-{}", &text[..4], &text[4..])))
    }

    /// The canonical `XXXX-XXXX` form.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PairingCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug)]
struct Pending {
    machine: MachineId,
    expires_at: Timestamp,
    used: bool,
}

/// Live and spent pairing codes, each bound to one machine.
#[derive(Debug, Default)]
pub struct PairingCodes {
    entries: BTreeMap<PairingCode, Pending>,
}

impl PairingCodes {
    /// An empty pairing-code store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a code for `machine`, valid for `ttl_secs` from `now`.
    pub fn create(
        &mut self,
        machine: MachineId,
        now: Timestamp,
        ttl_secs: Timestamp,
    ) -> Result<PairingCode, HubError> {
        for _ in 0..8 {
            let code = PairingCode::generate()?;
            if !self.entries.contains_key(&code) {
                let pending = Pending {
                    machine: machine.clone(),
                    expires_at: now.saturating_add(ttl_secs),
                    used: false,
                };
                self.entries.insert(code.clone(), pending);
                return Ok(code);
            }
        }
        Err(HubError::PairingCodeUnavailable)
    }

    /// Consume a code once, returning the machine it names.
    pub fn consume(&mut self, input: &str, now: Timestamp) -> Result<MachineId, HubError> {
        let code = PairingCode::parse(input)?;
        let entry = self
            .entries
            .get_mut(&code)
            .ok_or(HubError::PairingCodeUnknown)?;
        if entry.used {
            return Err(HubError::PairingCodeUsed);
        }
        if now >= entry.expires_at {
            return Err(HubError::PairingCodeExpired);
        }
        entry.used = true;
        Ok(entry.machine.clone())
    }
}

#[cfg(test)]
mod tests;
