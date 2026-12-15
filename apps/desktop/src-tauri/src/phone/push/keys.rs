//! The VAPID P-256 key pair lifecycle (web-push S3, T3): generation, parsing,
//! reading, rotation, and replacement of a damaged key.

use std::path::Path;

use ring::rand::SystemRandom;
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};

use super::super::prefix::write_atomic;
use super::subscriptions::{ensure_subscriptions, persist_subscriptions};
use super::{lock, PushError, PushStore, State, P256_POINT_BYTES, P256_UNCOMPRESSED};

/// One already-loaded signing key and its uncompressed public point. No `Debug`
/// derive on purpose: this is the one struct that holds private key material.
pub(super) struct KeyMaterial {
    /// Signs VAPID JWTs (T4). Only `vapid::authorization` reads it, and only
    /// to sign; it is never serialized, logged or returned.
    pub(super) pair: EcdsaKeyPair,
    pub(super) public_key: [u8; P256_POINT_BYTES],
}

/// Replace the VAPID key pair with a fresh one and drop every subscription.
///
/// The empty subscription list is written before the new key, so a crash
/// between the two leaves no subscription paired with the old key; no step
/// ever exposes an old private key or a subscription without its key.
pub(super) fn rotate_key(store: &PushStore) -> Result<(), PushError> {
    let document = generate_pkcs8()?;
    let material = parse_key(&document).ok_or_else(|| {
        PushError::Storage("the generated push signing key could not be read".to_owned())
    })?;
    let mut state = lock(&store.state);
    ensure_subscriptions(store, &mut state);
    let removed: Vec<String> = state
        .subscriptions
        .as_ref()
        .map(|list| list.iter().map(|entry| entry.endpoint.clone()).collect())
        .unwrap_or_default();
    persist_subscriptions(&store.subscriptions_path, &[]).map_err(PushError::Storage)?;
    state.subscriptions = Some(Vec::new());
    write_atomic(&store.key_path, &document, "push signing key").map_err(PushError::Storage)?;
    state.key = Some(material);
    drop(state);
    store.notify_removed(&removed);
    Ok(())
}

/// Load the key pair, generating and persisting a fresh one when the file is
/// missing or damaged. A fresh key also drops any stored subscriptions.
pub(super) fn ensure_key(store: &PushStore, state: &mut State) -> Result<(), PushError> {
    if state.key.is_some() {
        return Ok(());
    }
    let key = match read_key(&store.key_path).map_err(PushError::Storage)? {
        Some(key) => key,
        None => {
            let document = generate_pkcs8()?;
            let material = parse_key(&document).ok_or_else(|| {
                PushError::Storage("the generated push signing key could not be read".to_owned())
            })?;
            // The public key is about to change, so every old subscription is
            // stale. Persist the empty list BEFORE the new key, the same order
            // as `rotate`, so a failure between the two never leaves a
            // subscription paired with the new key. A fresh folder has nothing
            // to clear.
            if store.subscriptions_path.exists()
                || state
                    .subscriptions
                    .as_ref()
                    .is_some_and(|list| !list.is_empty())
            {
                persist_subscriptions(&store.subscriptions_path, &[])
                    .map_err(PushError::Storage)?;
            }
            state.subscriptions = Some(Vec::new());
            write_atomic(&store.key_path, &document, "push signing key")
                .map_err(PushError::Storage)?;
            material
        }
    };
    state.key = Some(key);
    Ok(())
}

/// Load and cache an EXISTING key for signing without generating, replacing or
/// writing anything. A missing or damaged key is a generic refusal: the sender
/// must fail closed rather than silently rotate the identity and drop the
/// subscriptions it was about to push to. No private bytes appear in errors.
pub(super) fn load_existing_key(store: &PushStore, state: &mut State) -> Result<(), PushError> {
    if state.key.is_some() {
        return Ok(());
    }
    let key = read_key(&store.key_path)
        .map_err(PushError::Storage)?
        .ok_or_else(|| PushError::Storage("the push signing key is unavailable".to_owned()))?;
    state.key = Some(key);
    Ok(())
}

/// A fresh PKCS#8 P-256 signing key from ring and the OS CSPRNG.
fn generate_pkcs8() -> Result<Vec<u8>, PushError> {
    let document =
        EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &SystemRandom::new())
            .map_err(|_error| {
                PushError::Storage("the push signing key could not be generated".to_owned())
            })?;
    Ok(document.as_ref().to_vec())
}

/// Parse one PKCS#8 document, rejecting anything not a P-256 key with a
/// 65-byte uncompressed public point. The private bytes never appear in errors.
fn parse_key(bytes: &[u8]) -> Option<KeyMaterial> {
    let pair = EcdsaKeyPair::from_pkcs8(
        &ECDSA_P256_SHA256_FIXED_SIGNING,
        bytes,
        &SystemRandom::new(),
    )
    .ok()?;
    let public = pair.public_key().as_ref();
    if public.len() != P256_POINT_BYTES || public[0] != P256_UNCOMPRESSED {
        return None;
    }
    let mut public_key = [0u8; P256_POINT_BYTES];
    public_key.copy_from_slice(public);
    Some(KeyMaterial { pair, public_key })
}

/// Read the key file, answering `None` for both a missing file and a damaged
/// one so the caller regenerates and drops the stale subscriptions.
fn read_key(path: &Path) -> Result<Option<KeyMaterial>, String> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(parse_key(&bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("the push signing key could not be read: {error}")),
    }
}
