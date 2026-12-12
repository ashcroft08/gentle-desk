//! Clearing this chat's session binding from the Profile tab (profile-management
//! T5, S7): the intent names ONE chat, the clear is a per-chat command over that
//! chat's own child, the two apply controls and the clear are drawn disabled while
//! it is in flight, a clear that did not happen leaves ONE line of its own, and an
//! answer that ran installs the re-read - including the profile the tab says this
//! chat uses, which comes from the session file the owner just wrote.
//!
//! No child and no window run here: the executor is the recording fake of
//! `chat_seam`, the reads arrive as the channel's documented frames, and the
//! session file is the seam `chat_profile_view` already fakes.

mod chat_seam;
use chat_seam::{stored, Answer, Fake};

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use gentle_app::{ChatCommand, ChatId, Input, Intent};
use gentle_core::i18n::Language;
use gentle_core::rpc::config_store::{self, SetConfigOutcome, StoreId, StoreValue};
use gentle_core::rpc::profile_binding::{
    ClearBindingOutcome, ProfileClearAnswer, ProfileClearStatus,
};
use gentle_core::rpc::{DesktopError, NoAnswer};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::commands::{fold_spawn_failure, Emit};
use gentle_desk_lib::contract::{UiIntent, ViewState};
use gentle_desk_lib::effects;
use gentle_desk_lib::settings::FileRead;
use gentle_runtime::chat_runtime::{ChatBindingClear, ChatConfigRead, StoreRead};

/// The channel's own documented frames, quoted from `desktop-rpc.md` in that
/// fixture: the profiles document this tab draws.
const FRAMES: &str =
    include_str!("../../../../crates/gentle-core/tests/fixtures/desktop-rpc-profiles.json");

/// A session file whose newest profile entry binds `team` to this chat (the
/// runtime's own documented fixture).
const BOUND: &str = include_str!("../../../../crates/runtime/tests/fixtures/session-profile.jsonl");

/// The same file after the owner's clear: the record that takes the binding away.
const CLEARED: &str = concat!(
    r#"{"type":"custom","customType":"gentle-pi.session-profile/v1","data":{"kind":"clear"}}"#,
    "\n",
);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// One profiles store read, typed by the channel's own parser.
fn profiles() -> StoreRead<config_store::ProfilesDocument> {
    let frames: serde_json::Value = serde_json::from_str(FRAMES).expect("the frames are JSON");
    let parsed = config_store::parse_store_value(StoreId::Profiles, &frames["profiles_data"])
        .expect("a documented profiles document");
    let StoreValue::Profiles(document) = parsed else {
        panic!("the profiles store answered a profiles document");
    };
    StoreRead::Read(document)
}

/// The documented read: the definitions the tab draws. The other two stores were
/// not asked (`Skipped`).
fn read() -> ChatConfigRead {
    ChatConfigRead {
        profiles: profiles(),
        ..ChatConfigRead::unasked()
    }
}

/// The sessions store `stored` lives in: the folder the session list of this run
/// enumerates.
fn sessions_store() -> PathBuf {
    PathBuf::from("/sessions")
}

/// A session-file reader the test can rewrite: the text the chat's file holds,
/// which is where the binding comes from (L9).
fn readable(text: &'static str) -> (FileRead, Arc<Mutex<&'static str>>) {
    let held = Arc::new(Mutex::new(text));
    let kept = Arc::clone(&held);
    let files: FileRead =
        Arc::new(move |_path: &Path, _language: Language| Ok(Some((*lock(&kept)).to_owned())));
    (files, held)
}

/// The holder with the stored chat opened and confirmed, its session file armed
/// with BOUND, and its view already drawn from that file.
fn drawn_bound() -> (Arc<AppStateHolder>, ChatId, Arc<Mutex<&'static str>>) {
    let holder = Arc::new(AppStateHolder::default());
    let chat = stored();
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });
    let (files, text) = readable(BOUND);
    holder.arm_session_files(files, sessions_store());
    let drawn = holder
        .note_chat_profile(&chat, &read())
        .expect("the read that draws the tab");
    assert_eq!(
        drawn.chat_profile.expect("the view").bound.as_deref(),
        Some("team"),
        "the fixture's chat is bound to `team` before anything is cleared"
    );
    (holder, chat, text)
}

/// The tab's ask to clear this chat's binding.
fn unbind(chat: &ChatId) -> UiIntent {
    UiIntent::UnbindChatProfile {
        chat_id: chat.as_str().to_owned(),
    }
}

/// The command that ask must answer with.
fn unbind_command(chat: &ChatId) -> ChatCommand {
    ChatCommand::ClearChatProfileBinding { chat: chat.clone() }
}

/// The documented answer of one clear: the session went back to what it started
/// with.
fn cleared() -> ChatBindingClear {
    ChatBindingClear {
        result: ClearBindingOutcome::Cleared(ProfileClearAnswer {
            status: ProfileClearStatus::Cleared,
            changed: true,
            binding: gentle_core::rpc::profile_binding::ProfileBinding {
                kind: gentle_core::rpc::profile_binding::ProfileBindingKind::Inherited,
                profile: None,
                origin: None,
            },
        }),
        read: Some(read()),
    }
}

/// A clear the owner refused because another apply is running.
fn busy() -> ChatBindingClear {
    ChatBindingClear {
        result: ClearBindingOutcome::Busy(DesktopError {
            code: "profile_apply_busy".to_owned(),
            message: "A profile apply is in progress".to_owned(),
        }),
        read: None,
    }
}

/// The emit seam of a test: every slice pushed, in the order it was pushed.
fn recorder() -> (Emit, Arc<Mutex<Vec<ViewState>>>) {
    let views = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&views);
    let emit: Emit = Arc::new(move |view: &ViewState| {
        lock(&kept).push(view.clone());
        Ok(())
    });
    (emit, views)
}

#[test]
fn the_unbind_intent_asks_that_chats_own_child_to_clear_the_binding() {
    let (holder, chat, _text) = drawn_bound();

    let (_view, commands) = holder.dispatch_commands(unbind(&chat));

    assert_eq!(
        commands,
        vec![unbind_command(&chat)],
        "one clear, for the one chat the intent named and no other"
    );
}

#[test]
fn a_clear_never_writes_a_store_and_never_applies() {
    let (holder, chat, _text) = drawn_bound();

    let (_view, commands) = holder.dispatch_commands(unbind(&chat));

    assert!(
        !commands.iter().any(|command| matches!(
            command,
            ChatCommand::ApplyChatProfile { .. }
                | ChatCommand::SetChatProfileMode { .. }
                | ChatCommand::SetChatProfileChain { .. }
                | ChatCommand::SetChatProfileAgent { .. }
                | ChatCommand::SetChatProfileDelete { .. }
                | ChatCommand::SetChatProfilePin { .. }
        )),
        "S7: the clear is one session record - no store write and no apply"
    );
}

#[test]
fn the_slice_the_intent_answers_with_disables_the_apply_controls() {
    let (holder, chat, _text) = drawn_bound();

    let (view, _commands) = holder.dispatch_commands(unbind(&chat));

    let drawn = view.chat_profile.expect("the chat's own view");
    assert!(
        drawn.applying,
        "the clear takes the apply slot: both apply buttons and the clear are drawn disabled"
    );
    assert!(
        !drawn.binding_failed,
        "nothing has failed yet: no notice before an answer"
    );
}

#[test]
fn a_second_clear_while_one_is_in_flight_is_dropped() {
    let (holder, chat, _text) = drawn_bound();
    let (first, commands) = holder.dispatch_commands(unbind(&chat));
    assert_eq!(commands.len(), 1, "the first clear runs");

    let (second, dropped) = holder.dispatch_commands(unbind(&chat));

    assert!(
        dropped.is_empty(),
        "a second clear while one is in flight clears nothing"
    );
    assert_eq!(second, first, "and it answers the slice as it stands");
}

#[test]
fn an_apply_while_a_clear_is_in_flight_is_dropped() {
    let (holder, chat, _text) = drawn_bound();
    holder.dispatch_commands(unbind(&chat));

    let (_view, dropped) = holder.dispatch_commands(UiIntent::ApplyChatProfile {
        chat_id: chat.as_str().to_owned(),
        profile: "team".to_owned(),
        mode: gentle_desk_lib::contract::ApplyModeView::Session,
        confirmation: None,
    });

    assert!(
        dropped.is_empty(),
        "the owner serves one apply or clear at a time, so the app does not send two"
    );
}

#[test]
fn a_failed_clear_leaves_one_line_of_its_own() {
    let (holder, chat, _text) = drawn_bound();

    let pushed = holder
        .note_chat_unbind(&chat, &busy())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the chat's own view");
    assert!(
        view.binding_failed,
        "the binding was not cleared and the tab says so"
    );
    assert!(!view.applying, "the answer enabled the controls again");
    assert!(
        view.manage_notice.is_none(),
        "a clear is not one of the profile menu's actions"
    );
    assert!(!view.save_failed, "nor is it the mode switch's failure");
    assert!(!view.chain_failed, "nor a chain's");
    assert!(!view.agents_failed, "nor a row's");
    assert!(!view.pin_failed, "nor the pin's");
    assert!(!view.new_profile_failed, "nor the create's");
    assert!(
        view.apply_notice.is_none(),
        "nor the apply's: no apply was attempted"
    );
}

#[test]
fn an_owner_with_no_owner_at_all_is_the_same_one_line() {
    let (holder, chat, _text) = drawn_bound();

    let pushed = holder
        .note_chat_unbind(
            &chat,
            &ChatBindingClear {
                result: ClearBindingOutcome::NoAnswer(NoAnswer::TimedOut),
                read: None,
            },
        )
        .expect("the attempt's answer is pushed");

    assert!(
        pushed.chat_profile.expect("the view").binding_failed,
        "no answer is a clear that did not happen, in one honest line"
    );
}

#[test]
fn a_clear_that_worked_leaves_no_notice() {
    let (holder, chat, _text) = drawn_bound();
    holder.note_chat_unbind(&chat, &busy());
    assert!(holder.view().chat_profile.expect("the view").binding_failed);

    let pushed = holder
        .note_chat_unbind(&chat, &cleared())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the view");
    assert!(
        !view.binding_failed,
        "a clear that worked says nothing, and clears the line the last one left"
    );
    assert!(!view.applying);
}

#[test]
fn the_answer_that_ran_installs_the_reread_including_the_binding() {
    let (holder, chat, text) = drawn_bound();
    // The owner's clear writes the session record; the tab's own view of the
    // binding comes from that file, so the re-read is what makes it truthful.
    *lock(&text) = CLEARED;

    let pushed = holder
        .note_chat_unbind(&chat, &cleared())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the view");
    assert_eq!(
        view.bound, None,
        "the tab re-read the store AND the session file: this chat no longer binds a profile"
    );
    assert!(!view.bound_from_session_file);
    assert_eq!(
        view.default_profile.as_deref(),
        Some("team"),
        "and the profile the chat now follows is the default, which still exists"
    );
}

#[test]
fn a_clear_that_did_not_run_installs_nothing() {
    let (holder, chat, text) = drawn_bound();
    *lock(&text) = CLEARED;

    let pushed = holder
        .note_chat_unbind(&chat, &busy())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the previous view stays");
    assert_eq!(
        view.bound.as_deref(),
        Some("team"),
        "nothing was read, so the tab keeps exactly what it drew"
    );
    assert!(view.binding_failed);
}

#[test]
fn the_notice_goes_away_on_the_next_successful_read() {
    let (holder, chat, _text) = drawn_bound();
    holder.note_chat_unbind(&chat, &busy());
    assert!(holder.view().chat_profile.expect("the view").binding_failed);

    let pushed = holder
        .note_chat_profile(&chat, &read())
        .expect("a read that reached a store is a view");

    assert!(
        !pushed.chat_profile.expect("the view").binding_failed,
        "the next successful read clears the notice, with no timer and no toast"
    );
}

#[test]
fn a_clear_that_could_not_start_reenables_the_controls_and_says_so() {
    let (holder, chat, _text) = drawn_bound();
    let (view, commands) = holder.dispatch_commands(unbind(&chat));
    assert_eq!(commands.len(), 1);
    assert!(view.chat_profile.expect("the view").applying);

    let (emit, pushed) = recorder();
    fold_spawn_failure(
        &holder,
        &emit,
        &ChatCommand::ClearChatProfileBinding { chat: chat.clone() },
    );

    let view = pushed
        .lock()
        .unwrap()
        .last()
        .cloned()
        .expect("the failure is pushed");
    let drawn = view.chat_profile.expect("the view");
    assert!(
        !drawn.applying,
        "the controls that never ran are usable again"
    );
    assert!(
        drawn.binding_failed,
        "and one line says the clear did not happen"
    );
}

#[test]
fn the_fold_carries_the_clear_beside_the_inputs() {
    let (_holder, chat, _text) = drawn_bound();

    let fake = Fake::answering(Answer::ChatUnbind(Box::new(cleared())));
    let ran = effects::run_one(
        ChatCommand::ClearChatProfileBinding { chat: chat.clone() },
        &fake,
    );

    assert!(
        ran.inputs.is_empty(),
        "the reducer knows nothing about a session binding (L11-1)"
    );
    assert_eq!(ran.chat_unbind.len(), 1, "one command, one answer");
    let (named, attempt) = ran.chat_unbind.into_iter().next().expect("the answer");
    assert_eq!(named, chat);
    assert!(matches!(attempt.result, ClearBindingOutcome::Cleared(_)));
    assert!(
        ran.chat_apply.is_empty() && ran.chat_default.is_empty(),
        "a clear is its own answer, never an apply's or a default choice's"
    );
}

#[test]
fn a_clear_answer_reaches_the_page_through_the_fold() {
    let (holder, chat, text) = drawn_bound();
    holder.dispatch_commands(unbind(&chat));
    *lock(&text) = CLEARED;

    let pushed = holder
        .note_chat_unbind(&chat, &cleared())
        .expect("the answer is pushed");

    assert_eq!(
        pushed.chat_profile.expect("the view").chat_id,
        chat.as_str(),
        "the answer belongs to the chat whose child performed it"
    );
}

#[test]
fn a_clear_of_a_chat_that_closed_while_it_ran_is_dropped() {
    let (holder, chat, _text) = drawn_bound();
    holder.fold_input(Input::Intent(Intent::CloseChat(chat.clone())));

    assert!(
        holder.note_chat_unbind(&chat, &cleared()).is_none(),
        "a view may not outlive the chat it was read for (L11-4)"
    );
}

#[test]
fn a_store_the_read_did_not_reach_still_frees_the_controls() {
    let (holder, chat, _text) = drawn_bound();
    holder.dispatch_commands(unbind(&chat));

    let pushed = holder
        .note_chat_unbind(
            &chat,
            &ChatBindingClear {
                result: ClearBindingOutcome::Unchanged(ProfileClearAnswer {
                    status: ProfileClearStatus::Unchanged,
                    changed: false,
                    binding: gentle_core::rpc::profile_binding::ProfileBinding {
                        kind: gentle_core::rpc::profile_binding::ProfileBindingKind::Inherited,
                        profile: None,
                        origin: None,
                    },
                }),
                read: Some(ChatConfigRead::unasked()),
            },
        )
        .expect("the attempt's own answer is pushed");

    let view = pushed.chat_profile.expect("the view");
    assert!(!view.applying, "the controls are usable again");
    assert!(
        !view.binding_failed,
        "there was nothing to clear, which is not a failure (S7)"
    );
    assert!(
        view.stores.profiles == gentle_desk_lib::contract::ChatProfileAvailabilityView::Read,
        "and a read that reached no store leaves the view the tab drew"
    );
}

#[test]
fn an_unknown_profile_result_never_touches_the_unbinds_line() {
    // The default choice's own result is another action's answer; a clear that
    // failed changes nothing of the manage line.
    let (holder, chat, _text) = drawn_bound();
    holder.dispatch_commands(unbind(&chat));

    let pushed = holder
        .note_chat_unbind(&chat, &busy())
        .expect("the answer is pushed");

    assert!(
        pushed
            .chat_profile
            .expect("the view")
            .manage_notice
            .is_none(),
        "one notice per control: the menu's line is not the unbind's"
    );
    let _ = SetConfigOutcome::Unsupported;
}
