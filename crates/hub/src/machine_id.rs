//! An opaque machine id: a URL-safe value that never encodes a path, a URL or
//! anything about the machine.

use std::fmt;

use crate::error::HubError;

/// How many random bytes a generated id holds.
pub const ID_BYTES: usize = 16;

/// How many hex characters a generated id has.
pub const ID_HEX_LEN: usize = ID_BYTES * 2;

/// The longest id segment the parser accepts.
const MAX_ID_LEN: usize = 64;

/// Opaque machine identity. Debug output shows only the opaque id.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MachineId(String);

impl MachineId {
    /// Generate a fresh opaque id (32 lowercase hex characters).
    pub fn generate() -> Result<Self, HubError> {
        let raw = crate::random::bytes::<ID_BYTES>()?;
        Ok(Self(crate::random::hex(&raw)))
    }

    /// Parse an opaque id: 1 to 64 lowercase ASCII letters, digits or `-`.
    pub fn parse(value: &str) -> Result<Self, HubError> {
        if value.is_empty()
            || value.len() > MAX_ID_LEN
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(HubError::InvalidMachineId);
        }
        Ok(Self(value.to_owned()))
    }

    /// The opaque id as it travels in a route.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for MachineId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MachineId({})", self.0)
    }
}

impl fmt::Display for MachineId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests;
