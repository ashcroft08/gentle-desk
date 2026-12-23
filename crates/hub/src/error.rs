//! The hub core's typed refusals, each with its own English words.

use std::fmt;

/// Why the hub core refused an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HubError {
    /// No machine with this id is registered.
    UnknownMachine,
    /// The machine is registered but its pairing was never consumed.
    NotPaired,
    /// The machine is paired but its last seen is outside the online window.
    MachineOffline,
    /// The display name is empty or contains control characters.
    InvalidMachineName,
    /// The tailnet base URL is not a valid https URL.
    InvalidTailnetUrl,
    /// The machine id is not the opaque shape this crate issues.
    InvalidMachineId,
    /// The pairing token is not 64 lowercase hex characters.
    InvalidPairingToken,
    /// The pairing code is not the short human shape this crate issues.
    InvalidPairingCode,
    /// No live pairing code matches.
    PairingCodeUnknown,
    /// The pairing code is past its expiry.
    PairingCodeExpired,
    /// The pairing code was already consumed once.
    PairingCodeUsed,
    /// No free pairing code could be allocated.
    PairingCodeUnavailable,
    /// The path is not of the `api/m/<machine-id>/<rest>` shape.
    RouteNotMachine,
    /// The path has a malformed percent escape.
    RouteInvalid,
    /// The path tries to traverse with `..`, `.` or a backslash.
    RouteTraversal,
    /// The path carries a control byte.
    RouteControlByte,
    /// The operating system random source failed.
    RandomUnavailable,
}

impl HubError {
    /// The crate's own English wording for this refusal.
    pub fn message(self) -> &'static str {
        match self {
            Self::UnknownMachine => "unknown machine",
            Self::NotPaired => "machine is not paired",
            Self::MachineOffline => "machine is offline",
            Self::InvalidMachineName => "machine name is empty or invalid",
            Self::InvalidTailnetUrl => "tailnet url must be https",
            Self::InvalidMachineId => "invalid machine id",
            Self::InvalidPairingToken => "invalid pairing token",
            Self::InvalidPairingCode => "invalid pairing code",
            Self::PairingCodeUnknown => "unknown pairing code",
            Self::PairingCodeExpired => "pairing code expired",
            Self::PairingCodeUsed => "pairing code already used",
            Self::PairingCodeUnavailable => "no pairing code available",
            Self::RouteNotMachine => "path is not a machine route",
            Self::RouteInvalid => "invalid route path",
            Self::RouteTraversal => "route path traversal is not allowed",
            Self::RouteControlByte => "route path contains a control byte",
            Self::RandomUnavailable => "the operating system random source is unavailable",
        }
    }
}

impl fmt::Display for HubError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for HubError {}

#[cfg(test)]
mod tests;
