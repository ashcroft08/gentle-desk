//! The Usage view's in-memory cache: the last successful reading of the
//! shell's own usage sources and the instant it was fetched, kept for a short
//! TTL so opening the header's Usage view does not wait on a `node` run every
//! time.
//!
//! The cache only ever holds a reading that stands on its own (`Installed` or
//! `Missing`); a refresh that failed (`Failed` or `Unreadable`) is never stored
//! over the last good one, so the pane keeps the previous quota while the
//! failing read is reported only when there was nothing good to keep. The clock
//! is passed in on every call, so the TTL rules are proved without sleeping.

use crate::contract::{UsageStatusView, UsageView};

/// How long the last good reading answers without running the sources again.
pub const USAGE_TTL_MS: u64 = 5 * 60 * 1_000;

/// One fetched reading and the instant it was fetched.
#[derive(Debug, Clone)]
struct CachedReading {
    view: UsageView,
    fetched_ms: u64,
}

/// The bridge's usage cache: one last good reading, valid for `ttl_ms`.
#[derive(Debug, Clone)]
pub struct UsageCache {
    ttl_ms: u64,
    last: Option<CachedReading>,
}

impl Default for UsageCache {
    fn default() -> Self {
        Self::new(USAGE_TTL_MS)
    }
}

impl UsageCache {
    /// A cache whose reading is fresh for `ttl_ms` milliseconds.
    pub fn new(ttl_ms: u64) -> Self {
        Self { ttl_ms, last: None }
    }

    /// The cached reading when it is still fresh and the caller did not ask
    /// for a fresh read (`force`). A forced read always misses.
    pub fn get(&self, force: bool, now_ms: u64) -> Option<UsageView> {
        if force {
            return None;
        }
        let last = self.last.as_ref()?;
        (now_ms.saturating_sub(last.fetched_ms) < self.ttl_ms).then(|| last.view.clone())
    }

    /// The last successful reading, whatever its age: what a failed refresh
    /// answers instead of discarding a good quota.
    pub fn last(&self) -> Option<UsageView> {
        self.last.as_ref().map(|reading| reading.view.clone())
    }

    /// Records a reading fetched at `now_ms` when it is a successful one, and
    /// answers whether it was stored.
    pub fn record(&mut self, view: &UsageView, now_ms: u64) -> bool {
        if !successful(view) {
            return false;
        }
        self.last = Some(CachedReading {
            view: view.clone(),
            fetched_ms: now_ms,
        });
        true
    }
}

/// Whether a reading stands on its own: the sources answered or were simply
/// not installed. `Failed`, `Unreadable` and the waiting states do not.
fn successful(view: &UsageView) -> bool {
    matches!(
        view.status,
        UsageStatusView::Installed | UsageStatusView::Missing(_)
    )
}
