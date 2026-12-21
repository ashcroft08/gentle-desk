//! The app's composer catalog, as the phone reads it for a NEW chat
//! (pwa-parity S6).
//!
//! A chat that does not exist yet has no child to ask, so the phone's new-chat
//! sheet offers the choices the app's own chip knows right now: the foreground
//! chat's model list and thinking levels, with the current model and level. The
//! lists are whatever the app has answered so far - empty until the desktop's
//! own child answered them - and the phone hides the pickers when there is
//! nothing to choose from. The answer is one [`PhoneComposerView`] and never
//! carries a path.

use std::sync::{Arc, Mutex, MutexGuard};

use super::refusal::Refusal;
use crate::contract::PhoneComposerView;

/// What builds the catalog: the app's composer data as it is right now.
pub type ComposerIndex = Arc<dyn Fn() -> PhoneComposerView + Send + Sync>;

/// The composer catalog cell of one run: the app's own source behind one
/// closure, armed once by the bridge and shared by every server it starts.
#[derive(Default)]
pub struct ComposerCatalog {
    index: Mutex<Option<ComposerIndex>>,
}

impl ComposerCatalog {
    /// A cell with nothing armed: the read answers
    /// [`Refusal::ComposerUnavailable`] until the bridge installs its source.
    pub fn new() -> Self {
        Self::default()
    }

    /// Installs the app's composer source.
    pub fn arm(&self, index: ComposerIndex) {
        *lock(&self.index) = Some(index);
    }

    /// The JSON body of `GET api/composer`.
    pub fn read(&self) -> Result<String, Refusal> {
        let index = lock(&self.index)
            .clone()
            .ok_or(Refusal::ComposerUnavailable)?;
        serde_json::to_string(&index()).map_err(|_| Refusal::ComposerUnavailable)
    }
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// phone from reading the catalog.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}
