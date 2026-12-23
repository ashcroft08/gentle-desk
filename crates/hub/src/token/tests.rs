use super::{PairingToken, TOKEN_HEX_LEN};
use crate::error::HubError;

#[test]
fn generated_token_is_32_bytes_of_lowercase_hex() {
    let token = PairingToken::generate().expect("token");
    assert_eq!(token.expose().len(), TOKEN_HEX_LEN);
    assert_eq!(TOKEN_HEX_LEN, 64);
    assert!(token
        .expose()
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
}

#[test]
fn generated_tokens_differ() {
    let first = PairingToken::generate().expect("token");
    let second = PairingToken::generate().expect("token");
    assert_ne!(first, second);
}

#[test]
fn debug_redacts_the_token() {
    let token = PairingToken::generate().expect("token");
    let debug = format!("{token:?}");
    assert!(debug.contains("redacted"));
    assert!(!debug.contains(token.expose()));
}

#[test]
fn parse_rejects_bad_shapes() {
    let token = PairingToken::generate().expect("token");
    assert_eq!(PairingToken::parse(token.expose()), Ok(token.clone()));
    assert_eq!(PairingToken::parse(""), Err(HubError::InvalidPairingToken));
    assert_eq!(
        PairingToken::parse(&token.expose().to_uppercase()),
        Err(HubError::InvalidPairingToken)
    );
    assert_eq!(
        PairingToken::parse(&token.expose()[1..]),
        Err(HubError::InvalidPairingToken)
    );
}
