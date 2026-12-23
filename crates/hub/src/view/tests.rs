use crate::error::HubError;
use crate::registry::MachineRegistry;
use crate::view::{rows, target_status};

#[test]
fn row_carries_no_url_token_or_path() {
    let mut registry = MachineRegistry::new();
    let id = registry
        .add("Laptop", "https://laptop.tailnet.ts.net/secret", 100)
        .expect("add");
    registry.mark_paired(&id, 100).expect("pair");
    registry.update_last_seen(&id, 120).expect("seen");

    let machine = registry.get(&id).expect("machine");
    let token = machine.token().expose().to_owned();
    let list = rows(&registry, 130);
    assert_eq!(list.len(), 1);
    let row = &list[0];
    assert_eq!(row.id, id);
    assert_eq!(row.name, "Laptop");
    assert!(row.online);
    assert_eq!(row.last_seen, Some(120));

    let debug = format!("{row:?}");
    assert!(!debug.contains(&token));
    assert!(!debug.contains("https://"));
    assert!(!debug.contains("tailnet"));
    assert!(!debug.contains("secret"));
}

#[test]
fn unpaired_and_offline_machines_are_typed_refusals() {
    let mut registry = MachineRegistry::new();
    let id = registry
        .add("Laptop", "https://laptop.tailnet.ts.net", 100)
        .expect("add");
    assert_eq!(target_status(&registry, &id, 100), Err(HubError::NotPaired));
    registry.mark_paired(&id, 100).expect("pair");
    assert_eq!(
        target_status(&registry, &id, 100),
        Err(HubError::MachineOffline)
    );
    registry.update_last_seen(&id, 100).expect("seen");
    let row = target_status(&registry, &id, 150).expect("online");
    assert!(row.online);
    assert_eq!(
        target_status(&registry, &id, 1_000),
        Err(HubError::MachineOffline)
    );
}
