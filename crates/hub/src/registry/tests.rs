use super::MachineRegistry;
use crate::error::HubError;
use crate::machine_id::MachineId;
use crate::time::ONLINE_WINDOW_SECS;

#[test]
fn add_registers_an_unpaired_machine_with_generated_credentials() {
    let mut registry = MachineRegistry::new();
    let id = registry
        .add("  Laptop  ", "https://laptop.tailnet.ts.net/", 100)
        .expect("add");
    assert_eq!(registry.len(), 1);
    assert!(!registry.is_empty());
    assert_eq!(id.as_str().len(), 32);

    let machine = registry.get(&id).expect("machine");
    assert_eq!(machine.name(), "Laptop");
    assert_eq!(machine.base_url().as_str(), "https://laptop.tailnet.ts.net");
    assert_eq!(machine.token().expose().len(), 64);
    assert_eq!(machine.created_at(), 100);
    assert_eq!(machine.last_seen(), None);
    assert!(!machine.is_paired());
    assert!(registry.rows(100).is_empty());
}

#[test]
fn add_rejects_bad_names_and_insecure_urls() {
    let mut registry = MachineRegistry::new();
    for bad in ["", "   ", "name\n", "name\u{7f}"] {
        assert_eq!(
            registry.add(bad, "https://host.tailnet.ts.net", 100),
            Err(HubError::InvalidMachineName),
            "{bad:?}"
        );
    }
    assert_eq!(
        registry.add("Laptop", "http://host.tailnet.ts.net", 100),
        Err(HubError::InvalidTailnetUrl)
    );
    assert!(registry.is_empty());
}

#[test]
fn add_issues_distinct_ids_and_tokens_even_with_the_same_name() {
    let mut registry = MachineRegistry::new();
    let first = registry
        .add("Laptop", "https://a.tailnet.ts.net", 100)
        .expect("add");
    let second = registry
        .add("Laptop", "https://b.tailnet.ts.net", 100)
        .expect("add");
    assert_ne!(first, second);
    let first_token = registry.get(&first).expect("first").token().clone();
    let second_token = registry.get(&second).expect("second").token().clone();
    assert_ne!(first_token, second_token);
}

#[test]
fn remove_forgets_the_machine() {
    let mut registry = MachineRegistry::new();
    let id = registry
        .add("Laptop", "https://laptop.tailnet.ts.net", 100)
        .expect("add");
    assert!(registry.remove(&id).is_some());
    assert!(registry.get(&id).is_none());
    let missing = MachineId::parse("missing").expect("id");
    assert!(registry.remove(&missing).is_none());
}

#[test]
fn mark_paired_and_update_last_seen_reject_unknown_ids() {
    let mut registry = MachineRegistry::new();
    let missing = MachineId::parse("missing").expect("id");
    assert_eq!(
        registry.mark_paired(&missing, 100),
        Err(HubError::UnknownMachine)
    );
    assert_eq!(
        registry.update_last_seen(&missing, 100),
        Err(HubError::UnknownMachine)
    );
}

#[test]
fn rows_derive_online_and_include_only_paired_machines() {
    let mut registry = MachineRegistry::new();
    let id = registry
        .add("Laptop", "https://laptop.tailnet.ts.net", 100)
        .expect("add");
    assert!(registry.rows(100).is_empty());

    registry.mark_paired(&id, 100).expect("pair");
    let rows = registry.rows(100);
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].online);
    assert_eq!(rows[0].last_seen, None);

    registry.update_last_seen(&id, 200).expect("seen");
    assert!(registry.rows(200)[0].online);
    assert!(registry.rows(200 + ONLINE_WINDOW_SECS)[0].online);
    assert!(!registry.rows(200 + ONLINE_WINDOW_SECS + 1)[0].online);
}

#[test]
fn target_refuses_unknown_unpaired_and_offline_machines() {
    let mut registry = MachineRegistry::new();
    let missing = MachineId::parse("missing").expect("id");
    assert_eq!(
        registry.target(&missing, 100).map(|_| ()),
        Err(HubError::UnknownMachine)
    );

    let id = registry
        .add("Laptop", "https://laptop.tailnet.ts.net", 100)
        .expect("add");
    assert_eq!(
        registry.target(&id, 100).map(|_| ()),
        Err(HubError::NotPaired)
    );

    registry.mark_paired(&id, 100).expect("pair");
    assert_eq!(
        registry.target(&id, 100).map(|_| ()),
        Err(HubError::MachineOffline)
    );

    registry.update_last_seen(&id, 100).expect("seen");
    let machine = registry.target(&id, 100).expect("online");
    assert_eq!(machine.id(), &id);
    assert_eq!(
        registry
            .target(&id, 100 + ONLINE_WINDOW_SECS + 1)
            .map(|_| ()),
        Err(HubError::MachineOffline)
    );
}
