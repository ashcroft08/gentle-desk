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
//!
//! It also holds what the phone's three actions run (phone-access S6 P2, T4):
//! [`arm_phone_actions`] installs one actor, and
//! [`phone_action`](AppStateHolder::phone_action) is that actor. An action is the
//! reducer intent the desktop's own composer, Stop and dialog answer produce,
//! folded through the SAME path - so the phone can never do more than the desktop
//! can - plus the two things the phone needs: it names its chat (the desktop's
//! intents act on the foreground one, and the window may not move because the
//! phone acted), and it answers what happened instead of a slice.

use std::sync::Arc;

use gentle_app::{ChatId, Intent};
use gentle_core::chat::Dialog;
use gentle_core::rpc::UiAnswer;

use super::{lock, AppStateHolder};
use crate::contract::{PhoneView, ViewState};
use crate::phone::{Action, Actor, Complaint, Outcome, Topic};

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

/// Installs what runs the phone's three actions (phone-access S6 P2, T4) on the
/// run's phone service.
///
/// The actor is the holder and nothing else: an action is a reducer intent folded
/// through the same path the window's own intents take
/// ([`AppStateHolder::phone_action`]), so the phone can reach exactly what the
/// desktop can, and every refusal the app already has stays where it is. Armed
/// weak, like the bridge's other sinks: the holder owns the service this cell
/// lives in.
pub fn arm_phone_actions(holder: &Arc<AppStateHolder>) {
    let weak = Arc::downgrade(holder);
    let actor: Actor = Arc::new(move |action: Action| match weak.upgrade() {
        Some(holder) => holder.phone_action(action),
        None => Err(Complaint::NotReady),
    });
    holder.phone().actions().arm(actor);
}

/// What an action answers when the fold answers no command of its own, decided
/// from the state the action was planned against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fallback {
    /// The prompt waited for a working slot: the S7 queue took it.
    Queued,
    /// The chat had something to stop, and stopping it is the whole effect.
    Stopped,
    /// There was nothing to stop.
    Idle,
    /// The answer should have produced a command: if it did not, the question
    /// stopped waiting between the check and the fold.
    Stale,
}

impl AppStateHolder {
    /// One action of the phone, folded through the app's own rules (phone-access
    /// S6 P2, T4).
    ///
    /// The three of them name ONE intent each, the very ones the desktop produces:
    /// the composer's prompt (with the `S7` queue), the Stop button's abort (and the
    /// queued prompt a stop cancels), and the answer to a question. What the phone
    /// adds is the chat, named in the request and never taken from the foreground:
    /// the desktop does not switch chats because the phone acted (T4).
    ///
    /// The checks are the app's own, read from the state and answered as status
    /// codes, and each one is made BEFORE anything is folded: an action that cannot
    /// happen changes nothing at all - no user message, no queue entry, no dialog
    /// dropped. Once it can happen, the slice the fold produced is pushed (so the
    /// window shows the phone's prompt as it shows its own) and the fold's per-chat
    /// commands go to the armed runner, which starts a worker per command: this
    /// thread never waits on a child's pipe.
    pub fn phone_action(&self, action: Action) -> Result<Outcome, Complaint> {
        let (chat, intent, fallback) = self.plan_action(action)?;
        // The slice this fold answers is not what the phone receives (its answer is
        // one small object saying what happened); what the WINDOW draws is the push
        // below, the same one a phone read pushes with.
        let (_slice, commands) = self.apply(gentle_app::Input::Intent(intent));
        // Show first, then run: the order the window's own intent path keeps.
        self.push_phone();
        let outcome = self.outcome_of(&chat, &commands, fallback)?;
        self.deliver_chat_commands(commands);
        Ok(outcome)
    }

    /// What one action is about to do, or why it cannot: the chat's own id, the
    /// reducer intent it maps to, and what to answer if the fold answers no
    /// command of its own.
    fn plan_action(&self, action: Action) -> Result<(ChatId, Intent, Fallback), Complaint> {
        match action {
            Action::Send { chat, text } => {
                let chat = self.phone_chat(&chat)?;
                // The composer's own rule, read before the fold so a refused prompt
                // leaves the state exactly as it was: one turn at a time, a child
                // that is still coming up, and a child that is gone take nothing.
                let busy = {
                    let app = lock(&self.app);
                    app.chats.is_working(&chat)
                        || app.chats.is_queued(&chat)
                        || app.chats.is_opening(&chat)
                        || app.chats.is_ended(&chat)
                };
                if busy {
                    return Err(Complaint::Busy);
                }
                Ok((
                    chat.clone(),
                    Intent::SendPromptTo { chat, text },
                    Fallback::Queued,
                ))
            }
            Action::Stop { chat } => {
                let chat = self.phone_chat(&chat)?;
                // A chat that only waits for a slot is stopped by cancelling its
                // queued prompt, which answers no command (the composer's own Stop
                // on a Queued chat, S7), so the answer is decided here.
                let stopping = {
                    let app = lock(&self.app);
                    if app.chats.is_queued(&chat) || app.chats.is_working(&chat) {
                        Fallback::Stopped
                    } else {
                        Fallback::Idle
                    }
                };
                Ok((chat.clone(), Intent::AbortChat(chat), stopping))
            }
            Action::Answer {
                chat,
                dialog,
                answer,
            } => {
                let chat = self.phone_chat(&chat)?;
                // The question must be the FIRST one that chat waits on, and the
                // answer's shape must be the one its kind takes: a stale id, another
                // chat's id, or a Yes/No asked of a select are refused before
                // anything is folded (T4).
                let asked = {
                    let app = lock(&self.app);
                    app.chats.dialogs(&chat).first().cloned()
                };
                let Some(asked) = asked else {
                    return Err(Complaint::StaleDialog);
                };
                if dialog_id(&asked) != dialog {
                    return Err(Complaint::StaleDialog);
                }
                if !takes(&asked, &answer) {
                    return Err(Complaint::WrongAnswer);
                }
                Ok((
                    chat.clone(),
                    Intent::AnswerDialogOf {
                        chat,
                        id: dialog,
                        answer,
                    },
                    Fallback::Stale,
                ))
            }
        }
    }

    /// The chat one id TEXT names, if the app has it OPEN: the same round trip the
    /// phone's snapshots use, so a chat the phone could read is a chat it can act
    /// on, and one it could not is the bare 404 everything unknown is.
    fn phone_chat(&self, id: &str) -> Result<ChatId, Complaint> {
        let chat = ChatId::of_text(id).ok_or(Complaint::NoChat)?;
        let app = lock(&self.app);
        app.chats.state(&chat).ok_or(Complaint::NoChat)?;
        Ok(chat)
    }

    /// What the fold really did, read from the ONE chat's commands and from the
    /// state it produced - never from what was asked for.
    ///
    /// The plan read the app BEFORE the fold, and the fold is its own critical
    /// section (`AppStateHolder::apply`), so the two can disagree: a chat that
    /// closed in between answers no command at all, and its absence is invisible in
    /// the commands themselves. The state the fold produced is what settles it, and
    /// a chat that is gone there is the bare 404 an unknown chat is - for all three
    /// actions, never a `stopped:true` that stopped nothing and never a 409 about a
    /// chat that no longer exists (L13's verifier).
    fn outcome_of(
        &self,
        chat: &ChatId,
        commands: &[gentle_app::ChatCommand],
        fallback: Fallback,
    ) -> Result<Outcome, Complaint> {
        for command in commands {
            match command {
                gentle_app::ChatCommand::Send { chat: named, rpc }
                    if named == chat && rpc.prompt_text().is_some() =>
                {
                    return Ok(Outcome::Sent);
                }
                gentle_app::ChatCommand::Send {
                    chat: named,
                    rpc: gentle_core::rpc::RpcCommand::UiResponse { .. },
                } if named == chat => return Ok(Outcome::Answered),
                _ => {}
            }
        }
        // One lock, and the state the fold left: whether the chat is still there is
        // read here and nowhere earlier, which is the whole point of the re-check.
        let app = lock(&self.app);
        if app.chats.state(chat).is_none() {
            return Err(Complaint::NoChat);
        }
        match fallback {
            // A prompt no command carries is a prompt the queue took, and the chat
            // says so; anything else means the reducer refused a prompt these
            // checks said it could take.
            Fallback::Queued => {
                if app.chats.is_queued(chat) {
                    Ok(Outcome::Queued)
                } else {
                    Err(Complaint::Busy)
                }
            }
            Fallback::Stopped => Ok(Outcome::Stopped),
            Fallback::Idle => Ok(Outcome::Idle),
            Fallback::Stale => Err(Complaint::StaleDialog),
        }
    }

    /// Pushes the slice after one of the phone's actions, exactly as the phone's
    /// own reads push theirs (`PhonePush`). Nothing is pushed before it is armed,
    /// which is a run with no window.
    fn push_phone(&self) {
        let push = lock(&self.phone_push).clone();
        if let Some(push) = push {
            push();
        }
    }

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

/// The id of one pending question, read the way `crates/app` reads it: the four
/// kinds carry the id the child gave them, and `crates/app` keeps that one rule.
fn dialog_id(dialog: &Dialog) -> &str {
    match dialog {
        Dialog::Select { id, .. }
        | Dialog::Confirm { id, .. }
        | Dialog::Input { id, .. }
        | Dialog::Editor { id, .. } => id,
    }
}

/// Whether `answer` is the shape the question `asked` takes (phone-access T4).
///
/// Yes/No is a confirm's answer, and a value is what a select option, a typed line
/// and an edited text answer. `Cancelled` is taken by every kind, because every
/// dialog of the desktop has a way out - Escape, Cancel, the dialog's own close -
/// and the extension decides what that means.
fn takes(asked: &Dialog, answer: &UiAnswer) -> bool {
    matches!(
        (asked, answer),
        (Dialog::Confirm { .. }, UiAnswer::Confirmed(_))
            | (
                Dialog::Select { .. } | Dialog::Input { .. } | Dialog::Editor { .. },
                UiAnswer::Value(_)
            )
            | (_, UiAnswer::Cancelled)
    )
}

#[cfg(test)]
mod tests {
    //! What one action answers, read from the state the fold produced (phone-access
    //! S6 P2, T4; L13's verifier).
    //!
    //! The plan reads the app before the fold and the fold runs under the app's own
    //! lock, so the two can disagree: a chat that closed in between answers no
    //! command at all, exactly like a chat that had something to cancel. The answer
    //! is therefore read from the fold's OWN state, and a chat that is gone there is
    //! the bare 404 an unknown chat is - for all three actions, never a
    //! `stopped:true` that stopped nothing and never a 409 about a chat that does
    //! not exist.

    use super::*;
    use gentle_app::Input;

    const FIRST: &str = "/sessions/phone-first.jsonl";
    const SECOND: &str = "/sessions/phone-second.jsonl";

    /// A holder with `FIRST` open and confirmed.
    fn opened() -> (AppStateHolder, ChatId) {
        let holder = AppStateHolder::default();
        let chat = ChatId::of_session(FIRST);
        holder.fold_input(Input::Intent(gentle_app::Intent::OpenChat(chat.clone())));
        holder.fold_input(Input::ChatOpened { chat: chat.clone() });
        (holder, chat)
    }

    #[test]
    fn a_chat_gone_when_the_fold_answers_is_the_bare_404_for_all_three() {
        let (holder, chat) = opened();
        // The window closes the chat: the plan of an action that already ran saw it
        // open, and the fold answered nothing.
        holder.fold_input(Input::Intent(gentle_app::Intent::CloseChat(chat.clone())));

        for fallback in [
            Fallback::Queued,
            Fallback::Stopped,
            Fallback::Idle,
            Fallback::Stale,
        ] {
            assert_eq!(
                holder.outcome_of(&chat, &[], fallback),
                Err(Complaint::NoChat),
                "{fallback:?} of a chat that is gone"
            );
        }
        assert_eq!(Complaint::NoChat.refusal().status(), 404);
        assert_eq!(Complaint::NoChat.refusal().reason(), "not found");
    }

    #[test]
    fn a_chat_that_is_still_there_keeps_the_answer_its_fold_deserves() {
        // The rule above must not turn a chat that IS there into a 404: the three
        // answers a fold with no command keeps are the ones the plan already
        // established.
        let holder = AppStateHolder::default();
        let first = ChatId::of_session(FIRST);
        let second = ChatId::of_session(SECOND);
        for chat in [&first, &second] {
            holder.fold_input(Input::Intent(gentle_app::Intent::OpenChat(chat.clone())));
            holder.fold_input(Input::ChatOpened { chat: chat.clone() });
        }
        // One working slot, taken by the first chat: a prompt for the second waits.
        holder.fold_input(gentle_app::Input::SetWorkingCap(1));
        holder.fold_input(gentle_app::Input::ChatEvent {
            chat: first.clone(),
            event: gentle_core::rpc::RpcEvent::AgentStart,
        });
        let (_, commands) = holder.apply(gentle_app::Input::Intent(
            gentle_app::Intent::SendPromptTo {
                chat: second.clone(),
                text: "esperá tu turno".to_owned(),
            },
        ));
        assert!(
            commands.is_empty(),
            "the slot is taken, so nothing goes out"
        );

        assert_eq!(
            holder.outcome_of(&second, &[], Fallback::Queued),
            Ok(Outcome::Queued)
        );
        assert_eq!(
            holder.outcome_of(&second, &[], Fallback::Idle),
            Ok(Outcome::Idle)
        );
        assert_eq!(
            holder.outcome_of(&second, &[], Fallback::Stale),
            Err(Complaint::StaleDialog)
        );
    }
}
