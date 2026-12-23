//! One registered agent machine: opaque id, display name, tailnet base URL,
//! pairing token, created and last-seen timestamps, and whether pairing was
//! consumed.

use std::fmt;

use crate::machine_id::MachineId;
use crate::time::Timestamp;
use crate::token::PairingToken;
use crate::url::TailnetUrl;

/// A registered machine. Debug output redacts the pairing token.
#[derive(Clone, PartialEq, Eq)]
pub struct Machine {
    pub(crate) id: MachineId,
    pub(crate) name: String,
    pub(crate) base_url: TailnetUrl,
    pub(crate) token: PairingToken,
    pub(crate) created_at: Timestamp,
    pub(crate) last_seen: Option<Timestamp>,
    pub(crate) paired: bool,
}

impl Machine {
    pub(crate) fn new(
        id: MachineId,
        name: String,
        base_url: TailnetUrl,
        token: PairingToken,
        created_at: Timestamp,
    ) -> Self {
        Self {
            id,
            name,
            base_url,
            token,
            created_at,
            last_seen: None,
            paired: false,
        }
    }

    /// The opaque machine id.
    pub fn id(&self) -> &MachineId {
        &self.id
    }

    /// The human display name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The validated tailnet base URL (internal, never in the view model).
    pub fn base_url(&self) -> &TailnetUrl {
        &self.base_url
    }

    /// The pairing token (internal, never in the view model or Debug).
    pub fn token(&self) -> &PairingToken {
        &self.token
    }

    /// When the entry was created.
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// When the machine was last seen, if ever.
    pub fn last_seen(&self) -> Option<Timestamp> {
        self.last_seen
    }

    /// Whether the pairing code for this machine was consumed.
    pub fn is_paired(&self) -> bool {
        self.paired
    }
}

impl fmt::Debug for Machine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Machine")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("base_url", &self.base_url)
            .field("token", &"<redacted>")
            .field("created_at", &self.created_at)
            .field("last_seen", &self.last_seen)
            .field("paired", &self.paired)
            .finish()
    }
}

#[cfg(test)]
mod tests;
