//! The persisted boolean phone switches (phone-access S2, T1b; web-push S3,
//! T3): whether the app opens its loopback server for the phone, and whether
//! the phone's Web Push routes and subscription store are enabled.
//!
//! A BOOLEAN, not a mode enum, because there are exactly two states and the
//! off one is the absence of a server rather than a behavior: nothing listens,
//! nothing is read from the machine and nothing runs (S2). The field is
//! additive on purpose, like the theme, the language and the notifications
//! setting: an absent key reads as off, and a value this version does not know
//! - `"on"`, `1`, an object, a list - reads as off too, so a file another build
//!   wrote is never turned into a damaged one and the workspaces under it
//!   survive (`or_default`).
//!
//! Writing follows the other additive fields: `store::document` writes the key
//! only once the switch is ON, so a file of a user who never turned it on stays
//! byte-for-byte what older builds wrote, and an absent key reads back as off.

use serde::{Deserialize, Deserializer};

/// Reads the stored switch leniently: the JSON flag `true` or `false` is the
/// switch, and anything else - absent, a string, a number, a list, an object,
/// `null` - is off.
///
/// Never the derived deserializer: a value this version does not know must read
/// as "the port is closed" instead of turning the whole document into a damaged
/// one, which is the rule every additive field of this file follows.
pub(crate) fn or_default<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    let stored = Option::<serde_json::Value>::deserialize(deserializer)?;
    Ok(stored
        .as_ref()
        .and_then(serde_json::Value::as_bool)
        .unwrap_or_default())
}
