//! Timestamps and the derived online rule.
//!
//! Time is an input, never read here: callers pass epoch seconds, so the hub
//! core stays IO-free and tests control the clock exactly.

/// Epoch seconds, supplied by the caller.
pub type Timestamp = u64;

/// How recently a machine must have been seen to count as online.
pub const ONLINE_WINDOW_SECS: Timestamp = 90;

/// Whether a machine is online at `now`.
///
/// Derived from an observed `last_seen` only: a machine never seen, or seen
/// longer ago than [`ONLINE_WINDOW_SECS`], is offline. Nothing fabricates
/// presence.
pub fn is_online(last_seen: Option<Timestamp>, now: Timestamp) -> bool {
    matches!(last_seen, Some(seen) if now.saturating_sub(seen) <= ONLINE_WINDOW_SECS)
}

#[cfg(test)]
mod tests;
