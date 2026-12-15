//! VAPID signing (RFC 8292, ES256) with the app's own P-256 key (web-push S3,
//! T4).
//!
//! The private PKCS#8 document never leaves the store and never reaches a
//! header: only a compact JWS signed inside the state's lock leaves this
//! module, beside the uncompressed public point (`k=`). Signing is READ-ONLY:
//! it loads an existing key if it is not cached yet, but it never generates,
//! rotates or writes a key, and never touches the subscription list. A missing
//! or damaged key is a refusal (fail closed), not a reason to silently replace
//! the installation's identity and drop every subscription while sending.
//!
//! The JWT is the RFC 8292 shape:
//!
//! - header `{"typ":"JWT","alg":"ES256"}`;
//! - claims `aud` = the endpoint's origin (`https://<host>`, because the store
//!   only admits https endpoints without userinfo, fragment or a non-443
//!   port), `exp` = now + 12 h and `sub` = [`VAPID_SUBJECT`], a fixed app
//!   contact — no user data;
//! - signature over `base64url(header) "." base64url(claims)` with
//!   `ring`'s P-256 ECDSA fixed signing form (r||s, 64 bytes), encoded
//!   base64url without padding;
//! - `Authorization: vapid t=<jwt>, k=<base64url public point>`.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ring::rand::SystemRandom;
use serde::Serialize;
use url::Url;

use super::keys;
use super::subscriptions::validate_endpoint;
use super::{lock, PushError, PushStore};

/// The fixed RFC 8292 contact address this app puts in `sub`. It is an app
/// constant, never the user's address and never a provider credential.
pub const VAPID_SUBJECT: &str = "mailto:gentle-desk@users.noreply.github.com";

/// A VAPID JWT lives for twelve hours (RFC 8292 allows up to 24 h).
pub const VAPID_EXPIRY_SECS: u64 = 12 * 60 * 60;

/// ES256 P1363 `r||s` fixed signature length for P-256.
const ES256_SIGNATURE_BYTES: usize = 64;

#[derive(Serialize)]
struct JwtHeader<'a> {
    typ: &'a str,
    alg: &'a str,
}

#[derive(Serialize)]
struct VapidClaims<'a> {
    aud: &'a str,
    exp: u64,
    sub: &'a str,
}

/// Build and sign the `Authorization` header value for one endpoint, signing
/// with the store's existing key and nothing else.
pub(super) fn authorization(
    store: &PushStore,
    endpoint: &str,
    now_secs: u64,
) -> Result<String, PushError> {
    let aud = audience(endpoint)?;
    let mut state = lock(&store.state);
    // Read-only accessor: this refuses a missing/damaged key instead of calling
    // `ensure_key`, which would generate a new key and drop subscriptions.
    keys::load_existing_key(store, &mut state)?;
    let material = state
        .key
        .as_ref()
        .ok_or_else(|| PushError::Storage("the push signing key is unavailable".to_owned()))?;
    let jwt = sign_jwt(material, &aud, now_secs)?;
    let public = URL_SAFE_NO_PAD.encode(material.public_key);
    Ok(format!("vapid t={jwt}, k={public}"))
}

/// The RFC 8292 audience is the push endpoint's origin (scheme + host). The
/// store validated the endpoint as https with no userinfo, fragment or
/// non-443 port, so `Url::origin` is exactly `https://<host>`.
fn audience(endpoint: &str) -> Result<String, PushError> {
    let endpoint = validate_endpoint(endpoint).ok_or(PushError::Invalid)?;
    let url = Url::parse(&endpoint).map_err(|_| PushError::Invalid)?;
    Ok(url.origin().ascii_serialization())
}

fn sign_jwt(material: &keys::KeyMaterial, aud: &str, now_secs: u64) -> Result<String, PushError> {
    let header = serde_json::to_vec(&JwtHeader {
        typ: "JWT",
        alg: "ES256",
    })
    .map_err(|_| PushError::Storage("the push authorization could not be encoded".to_owned()))?;
    let exp = now_secs.saturating_add(VAPID_EXPIRY_SECS);
    let claims = serde_json::to_vec(&VapidClaims {
        aud,
        exp,
        sub: VAPID_SUBJECT,
    })
    .map_err(|_| PushError::Storage("the push authorization could not be encoded".to_owned()))?;
    let signing_input = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(header),
        URL_SAFE_NO_PAD.encode(claims)
    );
    // `ECDSA_P256_SHA256_FIXED_SIGNING` returns the raw r||s P1363 form, which
    // is what JWS ES256 requires (never DER).
    let signature = material
        .pair
        .sign(&SystemRandom::new(), signing_input.as_bytes())
        .map_err(|_| PushError::Storage("the push authorization could not be signed".to_owned()))?;
    if signature.as_ref().len() != ES256_SIGNATURE_BYTES {
        return Err(PushError::Storage(
            "the push authorization signature had an unexpected length".to_owned(),
        ));
    }
    Ok(format!(
        "{}.{}",
        signing_input,
        URL_SAFE_NO_PAD.encode(signature.as_ref())
    ))
}
