//! The phone's safe Settings read and safe document export (pwa-parity S11,
//! T13a).
//!
//! The source closures are armed by the bridge from the app's own config and
//! auth rules, exactly like the composer and workspaces cells: a run with
//! nothing armed answers [`Refusal::SettingsUnavailable`] instead of an empty
//! settings object that would read as "all defaults". The cell never builds a
//! path or secret into its answer; `PhoneSettingsView` carries the safe
//! preferences, account names/statuses and push devices only.
//!
//! Each push device is identified on the wire by the same stable key the
//! desktop removal uses, rendered as `<label>|<created_at>`: the label is the
//! fixed-vocabulary device label and `created_at` the epoch-millisecond number
//! the device view carries. The endpoint and browser keys are never part of it.

use std::sync::{Arc, Mutex, MutexGuard};

use super::refusal::Refusal;
use crate::contract::{AuthView, PhoneAccountView, PhoneSettingsView};

/// What builds the safe settings view from the app's live config, auth and push
/// store.
pub type SettingsRead = Arc<dyn Fn() -> Result<PhoneSettingsView, Refusal> + Send + Sync>;

/// What builds the safe settings export document, using the desktop's own pure
/// export rule.
pub type SettingsExport = Arc<dyn Fn() -> Result<String, Refusal> + Send + Sync>;

/// The phone settings cell of one run.
#[derive(Default)]
pub struct Settings {
    read: Mutex<Option<SettingsRead>>,
    export: Mutex<Option<SettingsExport>>,
}

impl Settings {
    /// A cell with nothing armed: both reads answer
    /// [`Refusal::SettingsUnavailable`] until the bridge installs its sources.
    pub fn new() -> Self {
        Self::default()
    }

    /// Installs the app's settings view and export sources.
    pub fn arm(&self, read: SettingsRead, export: SettingsExport) {
        *lock(&self.read) = Some(read);
        *lock(&self.export) = Some(export);
    }

    /// The JSON body of `GET api/settings`.
    pub fn read(&self) -> Result<String, Refusal> {
        let read = lock(&self.read)
            .clone()
            .ok_or(Refusal::SettingsUnavailable)?;
        let view = read()?;
        serde_json::to_string(&view).map_err(|_| Refusal::SettingsUnavailable)
    }

    /// The safe exported settings document of `GET api/settings/export`.
    pub fn export(&self) -> Result<String, Refusal> {
        let export = lock(&self.export)
            .clone()
            .ok_or(Refusal::SettingsUnavailable)?;
        export()
    }
}

/// Maps the desktop's auth view into the phone's account rows: names, statuses
/// and reasons only, with any reason that names a machine path dropped (the
/// desktop account pane may word a file or launcher failure with its path; the
/// phone answer never carries one).
pub fn accounts_of(auth: AuthView) -> Vec<PhoneAccountView> {
    auth.providers
        .into_iter()
        .map(|provider| PhoneAccountView {
            name: provider.name,
            status: provider.status,
            reason: provider.reason.filter(|reason| safe_reason(reason)),
        })
        .collect()
}

fn safe_reason(reason: &str) -> bool {
    !reason.is_empty()
        && !reason
            .chars()
            .any(|glyph| glyph == '/' || glyph == '\\' || glyph.is_control())
}

/// The stable phone id of one push device: `<label>|<created_at>`.
pub fn push_device_id(label: &str, created_at: f64) -> String {
    format!("{label}|{}", created_at as u64)
}

/// Parses a push device id back into its label and epoch-millisecond timestamp.
/// `None` for any shape the canonical id does not have.
pub fn parse_push_device_id(id: &str) -> Option<(String, f64)> {
    let (label, at) = id.rsplit_once('|')?;
    if label.is_empty()
        || label
            .chars()
            .any(|glyph| glyph.is_control() || glyph == '|')
    {
        return None;
    }
    if at.is_empty() || !at.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    // Canonical decimal only: the PWA writes `Math.trunc(created_at)`, so a
    // padded timestamp like `0179` is not one of our ids.
    if at.len() > 1 && at.starts_with('0') {
        return None;
    }
    let ms: u64 = at.parse().ok()?;
    Some((label.to_owned(), ms as f64))
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// phone from reading its settings.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_id_round_trips_and_refuses_other_shapes() {
        let id = push_device_id("Android · Chrome", 1_765_000_000_000.0);
        assert_eq!(id, "Android · Chrome|1765000000000");
        assert_eq!(
            parse_push_device_id(&id),
            Some(("Android · Chrome".to_owned(), 1_765_000_000_000.0))
        );
        for bad in [
            "",
            "Android · Chrome",
            "|123",
            "Android · Chrome|",
            "Android · Chrome|-1",
            "Android · Chrome|abc",
            "Android|Chrome|1",
            "Android · Chrome|1\u{0000}",
            "Android · Chrome|01765000000000",
        ] {
            assert_eq!(parse_push_device_id(bad), None, "`{bad}`");
        }
    }

    #[test]
    fn account_reasons_with_machine_paths_are_dropped() {
        let view = accounts_of(AuthView {
            status: crate::contract::AuthStatusView::Ready,
            providers: vec![
                crate::contract::AuthProviderView {
                    name: "anthropic".to_owned(),
                    status: crate::contract::ProviderStatusView::NotReady,
                    reason: Some("OAuth token expired".to_owned()),
                },
                crate::contract::AuthProviderView {
                    name: "commandcode".to_owned(),
                    status: crate::contract::ProviderStatusView::Error,
                    reason: Some("C:\\Users\\me\\auth.json could not be read".to_owned()),
                },
            ],
        });
        assert_eq!(view[0].reason.as_deref(), Some("OAuth token expired"));
        assert_eq!(view[1].reason, None);
    }
}
