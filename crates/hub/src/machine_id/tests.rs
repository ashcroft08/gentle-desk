use super::{MachineId, ID_HEX_LEN};
use crate::error::HubError;

#[test]
fn generated_id_is_32_lowercase_hex_characters() {
    let id = MachineId::generate().expect("id");
    assert_eq!(id.as_str().len(), ID_HEX_LEN);
    assert_eq!(ID_HEX_LEN, 32);
    assert!(id
        .as_str()
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    assert_ne!(id, MachineId::generate().expect("id"));
}

#[test]
fn parse_round_trips_generated_ids() {
    let id = MachineId::generate().expect("id");
    assert_eq!(MachineId::parse(id.as_str()), Ok(id));
}

#[test]
fn parse_rejects_paths_uppercase_and_controls() {
    for bad in ["", "../x", "a/b", "A", "id with space", "id\n", "a\\b"] {
        assert_eq!(
            MachineId::parse(bad),
            Err(HubError::InvalidMachineId),
            "{bad:?}"
        );
    }
}
