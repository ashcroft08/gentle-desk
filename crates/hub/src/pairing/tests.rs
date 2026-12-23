use super::{PairingCode, PairingCodes, CODE_CHARS};
use crate::error::HubError;
use crate::machine_id::MachineId;

fn machine(tag: &str) -> MachineId {
    MachineId::parse(tag).expect("id")
}

#[test]
fn generated_code_is_short_human_and_unambiguous() {
    let code = PairingCode::generate().expect("code");
    let text = code.as_str();
    assert_eq!(text.len(), CODE_CHARS + 1);
    assert_eq!(&text[4..5], "-");
    assert!(text
        .chars()
        .filter(|c| *c != '-')
        .all(|c| "ABCDEFGHJKLMNPQRSTUVWXYZ23456789".contains(c)));
    assert_ne!(code, PairingCode::generate().expect("code"));
}

#[test]
fn parse_normalizes_case_spaces_and_dashes() {
    let code = PairingCode::generate().expect("code");
    let raw = code.as_str().to_lowercase().replace('-', " ");
    assert_eq!(PairingCode::parse(&raw), Ok(code.clone()));
    let compact = code.as_str().replace('-', "");
    assert_eq!(PairingCode::parse(&compact), Ok(code));
    for bad in ["", "ABC", "ABCD-EFG0", "ABCD-EFG!", "ABCD-EFGHI"] {
        assert_eq!(
            PairingCode::parse(bad),
            Err(HubError::InvalidPairingCode),
            "{bad:?}"
        );
    }
}

#[test]
fn consume_maps_to_machine_once() {
    let mut codes = PairingCodes::new();
    let id = machine("laptop");
    let code = codes.create(id.clone(), 100, 600).expect("create");
    assert_eq!(codes.consume(code.as_str(), 200), Ok(id));
    assert_eq!(
        codes.consume(code.as_str(), 201),
        Err(HubError::PairingCodeUsed)
    );
}

#[test]
fn consume_accepts_human_typed_form() {
    let mut codes = PairingCodes::new();
    let id = machine("laptop");
    let code = codes.create(id.clone(), 100, 600).expect("create");
    let typed = code.as_str().to_lowercase().replace('-', " ");
    assert_eq!(codes.consume(&typed, 100), Ok(id));
}

#[test]
fn code_expires_at_its_deadline() {
    let mut codes = PairingCodes::new();
    let id = machine("laptop");
    let code = codes.create(id.clone(), 100, 60).expect("create");
    assert_eq!(codes.consume(code.as_str(), 159), Ok(id));

    let id = machine("desktop");
    let expired = codes.create(id, 100, 60).expect("create");
    assert_eq!(
        codes.consume(expired.as_str(), 160),
        Err(HubError::PairingCodeExpired)
    );
}

#[test]
fn unknown_and_malformed_codes_are_distinct_refusals() {
    let mut codes = PairingCodes::new();
    assert_eq!(
        codes.consume("ABCD-EFGH", 100),
        Err(HubError::PairingCodeUnknown)
    );
    assert_eq!(codes.consume("no", 100), Err(HubError::InvalidPairingCode));
}

#[test]
fn codes_are_bound_to_their_own_machine() {
    let mut codes = PairingCodes::new();
    let first = codes.create(machine("first"), 100, 600).expect("create");
    let second = codes.create(machine("second"), 100, 600).expect("create");
    assert_ne!(first, second);
    assert_eq!(codes.consume(first.as_str(), 100), Ok(machine("first")));
    assert_eq!(codes.consume(second.as_str(), 100), Ok(machine("second")));
}

#[test]
fn parse_rejects_oversized_input_without_collecting_it() {
    let huge = "A".repeat(100_000);
    assert_eq!(PairingCode::parse(&huge), Err(HubError::InvalidPairingCode));
    assert_eq!(
        PairingCode::parse(&format!("{}-{}", "A".repeat(9), "B".repeat(9))),
        Err(HubError::InvalidPairingCode)
    );
}
