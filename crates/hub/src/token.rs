//! A machine's pairing token: 32 bytes from the OS CSPRNG, 64 lowercase hex
//! characters, and redacted from `Debug` output.

use std::fmt;

use crate::error::HubError;

/// How many random bytes a pairing token holds.
pub const TOKEN_BYTES: usize = 32;

/// How many hex characters a pairing token has.
pub const TOKEN_HEX_LEN: usize = TOKEN_BYTES * 2;

/// A per-machine pairing token. Debug output never reveals the value.
#[derive(Clone, PartialEq, Eq)]
pub struct PairingToken(String);

impl PairingToken {
    /// Generate a fresh token from the OS CSPRNG.
    pub fn generate() -> Result<Self, HubError> {
        let raw = crate::random::bytes::<TOKEN_BYTES>()?;
        Ok(Self(crate::random::hex(&raw)))
    }

    /// Parse an existing token: exactly 64 lowercase hex characters.
    pub fn parse(value: &str) -> Result<Self, HubError> {
        if value.len() != TOKEN_HEX_LEN
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(HubError::InvalidPairingToken);
        }
        Ok(Self(value.to_owned()))
    }

    /// The token value, for the one caller that builds an authenticated
    /// request header.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PairingToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PairingToken(<redacted>)")
    }
}

#[cfg(test)]
mod tests;
