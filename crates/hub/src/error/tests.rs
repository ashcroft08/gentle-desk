use super::HubError;

#[test]
fn typed_refusals_have_stable_english_words() {
    assert_eq!(HubError::MachineOffline.to_string(), "machine is offline");
    assert_eq!(HubError::NotPaired.to_string(), "machine is not paired");
    assert_eq!(HubError::UnknownMachine.to_string(), "unknown machine");
    assert_eq!(
        HubError::RouteTraversal.to_string(),
        "route path traversal is not allowed"
    );
}
