//! The machine registry: add, remove, pair, update last seen, and resolve the
//! typed target refusal for one machine.

use std::collections::BTreeMap;

use crate::error::HubError;
use crate::machine::Machine;
use crate::machine_id::MachineId;
use crate::time::{is_online, Timestamp};
use crate::token::PairingToken;
use crate::url::TailnetUrl;
use crate::view::MachineRow;

/// The longest display name the registry accepts.
const MAX_NAME_CHARS: usize = 80;

/// All machines this hub knows, keyed by their opaque ids.
#[derive(Debug, Default)]
pub struct MachineRegistry {
    machines: BTreeMap<MachineId, Machine>,
}

impl MachineRegistry {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a new machine (unpaired until its pairing code is consumed).
    pub fn add(
        &mut self,
        name: &str,
        base_url: &str,
        now: Timestamp,
    ) -> Result<MachineId, HubError> {
        if name.chars().any(char::is_control) {
            return Err(HubError::InvalidMachineName);
        }
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
            return Err(HubError::InvalidMachineName);
        }
        let base_url = TailnetUrl::parse(base_url)?;
        let id = loop {
            let candidate = MachineId::generate()?;
            if !self.machines.contains_key(&candidate) {
                break candidate;
            }
        };
        let token = PairingToken::generate()?;
        let machine = Machine::new(id.clone(), name.to_owned(), base_url, token, now);
        self.machines.insert(id.clone(), machine);
        Ok(id)
    }

    /// Remove a machine, returning it when it was present.
    pub fn remove(&mut self, id: &MachineId) -> Option<Machine> {
        self.machines.remove(id)
    }

    /// Mark a machine's pairing as consumed. Never fabricates a last-seen.
    pub fn mark_paired(&mut self, id: &MachineId, _now: Timestamp) -> Result<(), HubError> {
        let machine = self.machines.get_mut(id).ok_or(HubError::UnknownMachine)?;
        machine.paired = true;
        Ok(())
    }

    /// Record that a machine was seen at `now`.
    pub fn update_last_seen(&mut self, id: &MachineId, now: Timestamp) -> Result<(), HubError> {
        let machine = self.machines.get_mut(id).ok_or(HubError::UnknownMachine)?;
        machine.last_seen = Some(now);
        Ok(())
    }

    /// Look up one machine.
    pub fn get(&self, id: &MachineId) -> Option<&Machine> {
        self.machines.get(id)
    }

    /// How many machines are registered.
    pub fn len(&self) -> usize {
        self.machines.len()
    }

    /// Whether no machine is registered.
    pub fn is_empty(&self) -> bool {
        self.machines.is_empty()
    }

    /// The merged list of paired machines, with online derived at `now`.
    pub fn rows(&self, now: Timestamp) -> Vec<MachineRow> {
        self.machines
            .values()
            .filter(|machine| machine.is_paired())
            .map(|machine| MachineRow::from_machine(machine, now))
            .collect()
    }

    /// The machine a hub call may target, or the typed refusal: unknown,
    /// unpaired, or offline.
    pub fn target(&self, id: &MachineId, now: Timestamp) -> Result<&Machine, HubError> {
        let machine = self.machines.get(id).ok_or(HubError::UnknownMachine)?;
        if !machine.is_paired() {
            return Err(HubError::NotPaired);
        }
        if !is_online(machine.last_seen(), now) {
            return Err(HubError::MachineOffline);
        }
        Ok(machine)
    }
}

#[cfg(test)]
mod tests;
