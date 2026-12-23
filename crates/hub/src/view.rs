//! The merged-machines view model: the only machine shape that reaches the
//! phone. It never carries a path, URL, secret prefix or credential.

use crate::error::HubError;
use crate::machine::Machine;
use crate::machine_id::MachineId;
use crate::registry::MachineRegistry;
use crate::time::{is_online, Timestamp};

/// One row of the merged machine list, and nothing more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineRow {
    /// Opaque machine id.
    pub id: MachineId,
    /// Human display name.
    pub name: String,
    /// Derived from the observed last-seen, never fabricated.
    pub online: bool,
    /// Last seen epoch seconds, if the machine was ever seen.
    pub last_seen: Option<Timestamp>,
}

impl MachineRow {
    /// Build a row from a machine and the current time.
    pub fn from_machine(machine: &Machine, now: Timestamp) -> Self {
        Self {
            id: machine.id().clone(),
            name: machine.name().to_owned(),
            online: is_online(machine.last_seen(), now),
            last_seen: machine.last_seen(),
        }
    }
}

/// The merged machine list of a registry at `now`.
pub fn rows(registry: &MachineRegistry, now: Timestamp) -> Vec<MachineRow> {
    registry.rows(now)
}

/// The refusal for a machine that cannot be called at `now`.
pub fn target_status(
    registry: &MachineRegistry,
    id: &MachineId,
    now: Timestamp,
) -> Result<MachineRow, HubError> {
    registry
        .target(id, now)
        .map(|machine| MachineRow::from_machine(machine, now))
}

#[cfg(test)]
mod tests;
