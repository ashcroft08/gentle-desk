//! RFC 8291 `aes128gcm` payload encryption with `ring` only (web-push S3, T4).
//!
//! Every push gets its own fresh ephemeral P-256 ECDH key and its own fresh
//! 16-byte salt from the OS CSPRNG, so the derived AES-128-GCM key and nonce
//! are unique per record and `Nonce::assume_unique_for_key` is sound. The
//! derivation is exactly RFC 8291 §3.3-3.5 / RFC 8188 §2:
//!
//! 1. `ecdh_secret = ECDH(ephemeral_private, receiver_p256dh)`;
//! 2. `PRK_key = HKDF-Extract(salt = auth_secret, IKM = ecdh_secret)`;
//! 3. `IKM = HKDF-Expand(PRK_key, "WebPush: info" || 0x00 || p256dh || epk, 32)`;
//! 4. `PRK = HKDF-Extract(salt, IKM)`;
//! 5. `CEK = HKDF-Expand(PRK, "Content-Encoding: aes128gcm" || 0x00, 16)`;
//! 6. `NONCE = HKDF-Expand(PRK, "Content-Encoding: nonce" || 0x00, 12)`;
//! 7. plaintext = payload || 0x02 (the last-record padding delimiter);
//! 8. AES-128-GCM seals with empty AAD, appending the 16-byte tag.
//!
//! The record is `salt(16) || rs(4 big-endian, 4096) || idlen(1)=65 || epk(65)
//! || ciphertext || tag`, and its total length must be strictly less than `rs`
//! (refused otherwise, before any network operation).

use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_128_GCM};
use ring::agreement::{self, EphemeralPrivateKey, UnparsedPublicKey, ECDH_P256};
use ring::hkdf::{self, HKDF_SHA256};
use ring::rand::{SecureRandom, SystemRandom};

use super::subscriptions::decode_base64url;
use super::{PushError, Subscription, AUTH_BYTES, P256_POINT_BYTES, P256_UNCOMPRESSED};

/// The RFC 8188 record size this sender always writes.
pub const AES128GCM_RECORD_SIZE: u32 = 4096;

const SALT_BYTES: usize = 16;
const RS_BYTES: usize = 4;
const IDLEN_BYTES: usize = 1;
const HEADER_BYTES: usize = SALT_BYTES + RS_BYTES + IDLEN_BYTES + P256_POINT_BYTES;
const TAG_BYTES: usize = 16;
/// The 0x02 delimiter that ends the last (here: only) record.
const LAST_RECORD_DELIMITER: u8 = 0x02;

// RFC 8291 / RFC 8188 info strings include their terminating NUL octet.
const WEBPUSH_INFO: &[u8] = b"WebPush: info\0";
const CEK_INFO: &[u8] = b"Content-Encoding: aes128gcm\0";
const NONCE_INFO: &[u8] = b"Content-Encoding: nonce\0";

/// A fixed-length HKDF-Expand output (ring's `KeyType` lets us request the
/// nonce's 12 bytes directly rather than truncating a 32-byte block).
struct OkmLen(usize);

impl hkdf::KeyType for OkmLen {
    fn len(&self) -> usize {
        self.0
    }
}

fn expand(prk: &hkdf::Prk, info: &[&[u8]], len: usize) -> Result<Vec<u8>, PushError> {
    let mut out = vec![0u8; len];
    prk.expand(info, OkmLen(len))
        .and_then(|okm| {
            okm.fill(&mut out)?;
            Ok(())
        })
        .map_err(|_| PushError::Storage("the push payload key could not be derived".to_owned()))?;
    Ok(out)
}

/// Encrypt `payload` for one subscription as a single RFC 8291 `aes128gcm`
/// record. No key material, endpoint or payload appears in any error.
pub fn encrypt_aes128gcm(
    subscription: &Subscription,
    payload: &[u8],
) -> Result<Vec<u8>, PushError> {
    let receiver_point = decode_base64url(&subscription.keys.p256dh).ok_or(PushError::Invalid)?;
    if receiver_point.len() != P256_POINT_BYTES || receiver_point[0] != P256_UNCOMPRESSED {
        return Err(PushError::Invalid);
    }
    let auth_secret = decode_base64url(&subscription.keys.auth).ok_or(PushError::Invalid)?;
    if auth_secret.len() != AUTH_BYTES {
        return Err(PushError::Invalid);
    }

    // Validate the built record length BEFORE generating keys or sealing: one
    // record must fit under `rs`.
    let record_len = HEADER_BYTES
        .checked_add(payload.len())
        .and_then(|n| n.checked_add(1))
        .and_then(|n| n.checked_add(TAG_BYTES))
        .ok_or(PushError::Invalid)?;
    if record_len >= AES128GCM_RECORD_SIZE as usize {
        return Err(PushError::Invalid);
    }

    let rng = SystemRandom::new();
    let mut salt = [0u8; SALT_BYTES];
    rng.fill(&mut salt).map_err(|_| {
        PushError::Storage("the push payload salt could not be generated".to_owned())
    })?;

    // Fresh ephemeral key per push (never reused across records or devices).
    let ephemeral = EphemeralPrivateKey::generate(&ECDH_P256, &rng).map_err(|_| {
        PushError::Storage("the push ephemeral key could not be generated".to_owned())
    })?;
    let ephemeral_public = ephemeral
        .compute_public_key()
        .map_err(|_| PushError::Storage("the push ephemeral key could not be used".to_owned()))?;
    if ephemeral_public.as_ref().len() != P256_POINT_BYTES
        || ephemeral_public.as_ref()[0] != P256_UNCOMPRESSED
    {
        return Err(PushError::Storage(
            "the push ephemeral key had an unexpected shape".to_owned(),
        ));
    }

    let shared = agreement::agree_ephemeral(
        ephemeral,
        &UnparsedPublicKey::new(&ECDH_P256, receiver_point.as_slice()),
        |secret| secret.to_vec(),
    )
    .map_err(|_| PushError::Invalid)?;
    if shared.len() != 32 {
        return Err(PushError::Storage(
            "the push shared secret had an unexpected length".to_owned(),
        ));
    }

    let prk_key = hkdf::Salt::new(HKDF_SHA256, &auth_secret).extract(&shared);
    let key_info = [
        WEBPUSH_INFO,
        receiver_point.as_slice(),
        ephemeral_public.as_ref(),
    ];
    let ikm = expand(&prk_key, &key_info, 32)?;

    let prk = hkdf::Salt::new(HKDF_SHA256, &salt).extract(&ikm);
    let cek = expand(&prk, &[CEK_INFO], 16)?;
    let nonce_bytes = expand(&prk, &[NONCE_INFO], 12)?;
    let nonce: [u8; 12] = nonce_bytes.try_into().map_err(|_| {
        PushError::Storage("the push payload nonce had an unexpected length".to_owned())
    })?;

    let key =
        LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &cek).map_err(|_| {
            PushError::Storage("the push payload key could not be loaded".to_owned())
        })?);
    let mut plaintext = Vec::with_capacity(payload.len() + 1);
    plaintext.extend_from_slice(payload);
    plaintext.push(LAST_RECORD_DELIMITER);
    key.seal_in_place_append_tag(
        Nonce::assume_unique_for_key(nonce),
        Aad::empty(),
        &mut plaintext,
    )
    .map_err(|_| PushError::Storage("the push payload could not be sealed".to_owned()))?;

    let mut record = Vec::with_capacity(record_len);
    record.extend_from_slice(&salt);
    record.extend_from_slice(&AES128GCM_RECORD_SIZE.to_be_bytes());
    record.push(P256_POINT_BYTES as u8);
    record.extend_from_slice(ephemeral_public.as_ref());
    record.extend_from_slice(&plaintext);
    if record.len() >= AES128GCM_RECORD_SIZE as usize {
        return Err(PushError::Invalid);
    }
    Ok(record)
}
