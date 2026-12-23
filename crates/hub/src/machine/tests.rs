use crate::registry::MachineRegistry;

#[test]
fn machine_debug_redacts_the_pairing_token() {
    let mut registry = MachineRegistry::new();
    let id = registry
        .add("Laptop", "https://laptop.tailnet.ts.net", 100)
        .expect("add");
    let machine = registry.get(&id).expect("machine");
    let token = machine.token().expose().to_owned();

    let debug = format!("{machine:?}");
    assert!(debug.contains("redacted"));
    assert!(!debug.contains(&token));
    assert_eq!(machine.id().as_str(), id.as_str());
    assert_eq!(machine.name(), "Laptop");
    assert_eq!(machine.base_url().as_str(), "https://laptop.tailnet.ts.net");
    assert_eq!(machine.created_at(), 100);
    assert_eq!(machine.last_seen(), None);
    assert!(!machine.is_paired());
}
