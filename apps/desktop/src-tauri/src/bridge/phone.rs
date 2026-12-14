//! The phone section's switch as the holder keeps it (phone-access S2, S3, T1b).
//!
//! Two rules, and they are the reason this module exists:
//!
//! 1. The saved switch and the RUNNING server are one decision. Turning it on
//!    starts the loopback server in the same answer - no restart - and turning it
//!    off closes the port before the answer travels (S2). The config edit is the
//!    same ONE step every other setting takes ([`AppStateHolder::update_config`]),
//!    so the choice survives the run.
//! 2. The reads of the machine are never under a lock and never on this thread.
//!    `tailscale status --json` and `tailscale serve status --json` are processes
//!    with their own deadlines, so a switch, a rotation or a re-read starts a
//!    thread and pushes what it found when it lands - the branch chip's own
//!    pattern (`bridge::AppStateHolder::arm_branch_push`). The switch itself
//!    answers at once, with the server already listening.
//!
//! A start that fails (a port another process holds, a secret that cannot be
//! kept) is the section's own line ([`PhoneView::notice`]), never an error: the
//! app keeps running, the switch stays as the user left it, and the section says
//! why nothing is listening.

use std::sync::Arc;

use super::{lock, AppStateHolder};
use crate::contract::{PhoneView, ViewState};
use crate::phone::Topic;

/// Installs the phone's projection on the hub this run serves from (phone-access
/// S4, T2).
///
/// The hub is handed a Weak handle, exactly as the bridge's other sinks are: the
/// service that owns it is owned by the holder, so a strong handle here would keep
/// the run alive for the phone's sake. Nothing is built until a stream asks for a
/// topic, and what IS built comes from the app's own state
/// ([`AppStateHolder::phone_snapshot`]).
pub fn arm_phone_live(holder: &Arc<AppStateHolder>) {
    let weak = Arc::downgrade(holder);
    holder
        .phone()
        .live_hub()
        .arm(Arc::new(move |topic: &Topic| {
            weak.upgrade()
                .and_then(|holder| holder.phone_snapshot(topic))
        }));
}

impl AppStateHolder {
    /// The snapshot one phone topic carries right now (phone-access S4, T2).
    ///
    /// Built from the app's FULL state - every chat it has open, not the one the
    /// window shows - under the state's own lock, on whatever thread asked (the
    /// phone's publisher, or the thread of a stream that just opened). `None` for
    /// a topic the app does not hold: an unknown chat id, an agent that is not in
    /// that chat's list.
    pub fn phone_snapshot(&self, topic: &Topic) -> Option<String> {
        let app = lock(&self.app);
        crate::phone::snapshot(&app, &self.images, topic)
    }

    /// Installs what pushes the slice once a phone read answers. Armed with the
    /// window's emit step; before it exists the read still lands in the service's
    /// cache and the next push carries it.
    pub fn arm_phone_push(&self, push: super::PhonePush) {
        *lock(&self.phone_push) = Some(push);
    }

    /// The phone service of this run, cloned out so no lock is held while the
    /// server starts, stops or is read.
    pub fn phone(&self) -> Arc<crate::phone::Service> {
        Arc::clone(&lock(&self.phone))
    }

    /// The service a test drives, instead of the one this run built from the
    /// environment: nothing of a test starts a real CLI or opens a real port.
    pub fn set_phone_service(&self, service: Arc<crate::phone::Service>) {
        *lock(&self.phone) = service;
    }

    /// Turn the phone's access on or off (S2): the config edit first, then the
    /// server's own start or stop. Answers the re-emitted slice, which already
    /// says whether the port is open.
    pub fn set_phone_access(&self, on: bool) -> ViewState {
        self.update_config(|config| config.set_phone_access(on));
        // Starting twice is a no-op, so this runs whether or not the config
        // moved: a switch that is already on must still recover from a start
        // that failed the last time.
        self.apply_phone_switch();
        self.view()
    }

    /// Read the machine again, now (T1b): the facts and the serve status, on a
    /// thread of their own. The slice this answers is the one the state already
    /// holds; what the read finds arrives as the push that carries it.
    pub fn recheck_phone_access(&self) -> ViewState {
        // A server that failed to start gets its second chance here too: the
        // user may have closed whatever held the port.
        self.apply_phone_switch();
        self.view()
    }

    /// Give the phone a new secret (S3, L7). Nothing is read: the serve entries
    /// the last read holds are still there, and the new prefix is what makes the
    /// published one stop matching - the steps come back in this same answer.
    pub fn rotate_phone_prefix(&self) -> ViewState {
        // The failure is the service's own: a secret that cannot be written
        // leaves the old one working and the section says nothing new.
        let _ = self.phone().rotate();
        self.view()
    }

    /// The first thing a run does with the switch (S2): when the config says on,
    /// the server opens at launch, exactly as the switch does - and a read of
    /// the machine starts beside it, so the section is worded by facts and not
    /// by a guess.
    pub fn start_phone_at_launch(&self) {
        self.apply_phone_switch();
    }

    /// The slice's phone part, from the switch the config holds and what the
    /// service is doing.
    pub fn phone_view(&self) -> PhoneView {
        let on = self.config_snapshot().config.phone_access;
        self.phone().view(on)
    }

    /// Start or stop the server to match the saved switch, and start the read
    /// that words the section when it is on.
    fn apply_phone_switch(&self) {
        let on = self.config_snapshot().config.phone_access;
        let phone = self.phone();
        if on {
            // The reason a start failed is inside the service, and the next view
            // carries it.
            let _ = phone.start();
            self.start_phone_read();
        } else {
            phone.stop();
        }
    }

    /// One read of the machine, off this thread and with no lock held.
    fn start_phone_read(&self) {
        let phone = self.phone();
        let push = lock(&self.phone_push).clone();
        std::thread::spawn(move || {
            phone.refresh();
            if let Some(push) = push {
                push();
            }
        });
    }
}
