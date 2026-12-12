//! Choosing the default profile from the Profile tab (profile-management T4, S6):
//! the intent names ONE chat and ONE profile, the write is a per-chat command over
//! that chat's own child, the action is disabled while the write is in flight, and
//! a choice that did not happen leaves ONE line naming that action - beside the
//! mode, chain, row, pin, create and manage notices, never lighting them.
//!
//! Three things are the contract's and are pinned here rather than in the runtime:
//! the name the page sends is the name the command carries, the choice holds the
//! SAME save slot every other profile write does (profiles-editor L18), and it
//! applies nothing at all (S6): `Make default` is the apply's action and no
//! `apply_profile` command is ever built from this.
//!
//! No child and no window run here: the executor is the recording fake of
//! `chat_seam`, and the reads arrive as the channel's documented frames.

mod chat_seam;
use chat_seam::{stored, Answer, Fake};

use std::sync::{Arc, Mutex, MutexGuard};

use gentle_app::{ChatCommand, ChatId, Input, Intent};
use gentle_core::rpc::config_store::{self, SetConfigOutcome, StoreId, StoreValue};
use gentle_core::rpc::DesktopError;
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::commands::{fold_spawn_failure, Emit};
use gentle_desk_lib::contract::{
    ChatProfileManageActionView, ChatProfileManageStepView, UiIntent, ViewState,
};
use gentle_desk_lib::effects;
use gentle_runtime::chat_runtime::{ChatConfigRead, ManageStep, ManageWriteResult, StoreRead};

/// The channel's own documented frames, quoted from `desktop-rpc.md` in that
/// fixture: the profiles document this tab draws.
const FRAMES: &str =
    include_str!("../../../../crates/gentle-core/tests/fixtures/desktop-rpc-profiles.json");

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// One profiles store read, typed by the channel's own parser, with `active` as
/// the test names it.
fn profiles_with(active: &str) -> StoreRead<config_store::ProfilesDocument> {
    let frames: serde_json::Value = serde_json::from_str(FRAMES).expect("the frames are JSON");
    let mut value = frames["profiles_data"].clone();
    value["active"] = serde_json::json!(active);
    let parsed =
        config_store::parse_store_value(StoreId::Profiles, &value).expect("a profiles document");
    let StoreValue::Profiles(document) = parsed else {
        panic!("the profiles store answered a profiles document");
    };
    StoreRead::Read(document)
}

/// The documented read: the definitions the tab draws.
fn read() -> ChatConfigRead {
    ChatConfigRead {
        profiles: profiles_with("team"),
        ..ChatConfigRead::unasked()
    }
}

/// The holder with the stored chat opened and confirmed: foreground and idle.
fn open_stored() -> (Arc<AppStateHolder>, ChatId) {
    let holder = Arc::new(AppStateHolder::default());
    let chat = stored();
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });
    (holder, chat)
}

/// A holder whose chat already has its view, so the action it draws can be told
/// to disable itself.
fn drawn() -> (Arc<AppStateHolder>, ChatId) {
    let (holder, chat) = open_stored();
    holder
        .note_chat_profile(&chat, &read())
        .expect("the read that draws the tab");
    (holder, chat)
}

/// The tab's ask to choose a profile as the default.
fn choose(chat: &ChatId, profile: &str) -> UiIntent {
    UiIntent::DefaultChatProfile {
        chat_id: chat.as_str().to_owned(),
        profile: profile.to_owned(),
    }
}

/// The command that ask must answer with (`active` names `team` in the fixture,
/// so `solo` is a real choice).
fn choose_command(chat: &ChatId, profile: &str) -> ChatCommand {
    ChatCommand::SetChatProfileDefault {
        chat: chat.clone(),
        profile: profile.to_owned(),
    }
}

/// A refusal the owner words itself, as the typed outcome names it.
fn conflict() -> ManageWriteResult {
    ManageWriteResult::failed(SetConfigOutcome::RevisionConflict(DesktopError {
        code: "revision_conflict".to_owned(),
        message: "Config changed since expectedRevision was read".to_owned(),
    }))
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
fn the_choice_intent_asks_that_chats_own_child_to_write_the_default() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(choose(&chat, "solo"));

    assert_eq!(
        commands,
        vec![choose_command(&chat, "solo")],
        "one write, for the one chat and the one name the intent named"
    );
}

#[test]
fn the_name_travels_exactly_as_the_page_named_it() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(choose(&chat, "team.v2-local_9"));

    let ChatCommand::SetChatProfileDefault { profile, .. } = &commands[0] else {
        panic!("expected the choice");
    };
    assert_eq!(
        profile, "team.v2-local_9",
        "the runtime checks the name against the document it reads; the page does not \
         translate it on the way"
    );
}

#[test]
fn a_choice_never_builds_an_apply() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(choose(&chat, "solo"));

    assert!(
        !commands
            .iter()
            .any(|command| matches!(command, ChatCommand::ApplyChatProfile { .. })),
        "S6: choosing the default STORES the definition; `Make default` is the apply's action"
    );
}

#[test]
fn the_slice_the_intent_answers_with_disables_the_action() {
    let (holder, chat) = drawn();

    let (view, _commands) = holder.dispatch_commands(choose(&chat, "solo"));

    let drawn = view.chat_profile.expect("the chat's own view");
    assert!(
        drawn.saving,
        "a write is in flight: the menu that started it is drawn disabled until it answers"
    );
    assert!(
        drawn.manage_notice.is_none(),
        "nothing has failed yet: no notice before an answer"
    );
}

#[test]
fn a_second_choice_while_one_is_in_flight_is_dropped() {
    let (holder, chat) = drawn();
    let (first, commands) = holder.dispatch_commands(choose(&chat, "solo"));
    assert_eq!(commands.len(), 1, "the first choice runs");

    let (second, dropped) = holder.dispatch_commands(choose(&chat, "other"));

    assert!(
        dropped.is_empty(),
        "a second choice while one is in flight writes nothing"
    );
    assert_eq!(
        second, first,
        "and it answers the slice as it stands, its action still disabled"
    );
}

#[test]
fn a_read_in_flight_does_not_block_the_choice() {
    let (holder, chat) = open_stored();
    let (_view, reads) = holder.dispatch_commands(UiIntent::RefreshChatProfile {
        chat_id: chat.as_str().to_owned(),
    });
    assert_eq!(
        reads.len(),
        1,
        "the read is in flight, holding the READ slot"
    );

    let (_view, commands) = holder.dispatch_commands(choose(&chat, "solo"));

    assert_eq!(
        commands,
        vec![choose_command(&chat, "solo")],
        "the choice holds the SAVE slot: it never waits on a read (L18)"
    );
}

#[test]
fn a_failed_choice_leaves_one_line_that_names_that_action() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_default(&chat, &conflict(), &read())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the chat's own view");
    let notice = view.manage_notice.expect("the one line a failure leaves");
    assert_eq!(
        notice.action,
        ChatProfileManageActionView::Default,
        "the line says WHICH action did not happen: marking the default, not a rename"
    );
    assert_eq!(
        notice.step,
        ChatProfileManageStepView::Profiles,
        "the choice has exactly one write, the profiles document"
    );
    assert!(!view.saving, "the answer enabled the action again");
    assert!(
        !view.save_failed,
        "and it says nothing about the mode switch, which was not what was written"
    );
    assert!(!view.chain_failed, "nor about a fallback chain");
    assert!(!view.agents_failed, "nor about an agent row");
    assert!(!view.pin_failed, "nor about the pin");
    assert!(!view.new_profile_failed, "nor about the create");
    assert!(
        !view.binding_failed,
        "nor about the unbind, which is another control"
    );
}

#[test]
fn a_name_the_store_does_not_define_names_the_action_too() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_default(&chat, &ManageWriteResult::UnknownProfile, &read())
        .expect("the attempt's answer is pushed");

    assert_eq!(
        pushed
            .chat_profile
            .expect("the view")
            .manage_notice
            .expect("one line"),
        gentle_desk_lib::contract::ChatProfileManageNoticeView {
            action: ChatProfileManageActionView::Default,
            step: ChatProfileManageStepView::Profiles,
        },
        "a name the store does not define does not happen either, and says so"
    );
}

#[test]
fn a_choice_that_worked_leaves_no_notice() {
    let (holder, chat) = drawn();
    holder.note_chat_default(&chat, &conflict(), &read());
    assert!(holder
        .view()
        .chat_profile
        .expect("the view")
        .manage_notice
        .is_some());

    let pushed = holder
        .note_chat_default(&chat, &ManageWriteResult::Saved, &read())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the view");
    assert!(
        view.manage_notice.is_none(),
        "a choice that worked says nothing, and clears the line the last one left"
    );
    assert!(!view.saving);
}

#[test]
fn the_reread_is_installed_so_the_tab_draws_the_default_the_store_holds() {
    let (holder, chat) = drawn();
    assert_eq!(
        holder
            .view()
            .chat_profile
            .expect("the view")
            .default_profile
            .as_deref(),
        Some("team"),
        "the fixture's default before the write"
    );

    let read = ChatConfigRead {
        profiles: profiles_with("solo"),
        ..ChatConfigRead::unasked()
    };
    let pushed = holder
        .note_chat_default(&chat, &ManageWriteResult::Saved, &read)
        .expect("the attempt's answer is pushed");

    assert_eq!(
        pushed
            .chat_profile
            .expect("the view")
            .default_profile
            .as_deref(),
        Some("solo"),
        "the re-read is the truth the tab draws, not what the click hoped for"
    );
}

#[test]
fn the_notice_goes_away_on_the_next_successful_read() {
    let (holder, chat) = drawn();
    holder.note_chat_default(&chat, &conflict(), &read());
    assert!(holder
        .view()
        .chat_profile
        .expect("the view")
        .manage_notice
        .is_some());

    let pushed = holder
        .note_chat_profile(&chat, &read())
        .expect("a read that reached a store is a view");

    assert!(
        pushed
            .chat_profile
            .expect("the view")
            .manage_notice
            .is_none(),
        "the next successful read clears the notice, with no timer and no toast"
    );
}

#[test]
fn a_choice_that_could_not_start_reenables_the_action_and_says_so() {
    let (holder, chat) = drawn();
    let (_view, commands) = holder.dispatch_commands(choose(&chat, "solo"));
    assert_eq!(commands.len(), 1);

    let (emit, pushed) = recorder();
    fold_spawn_failure(
        &holder,
        &emit,
        &ChatCommand::SetChatProfileDefault {
            chat: chat.clone(),
            profile: "solo".to_owned(),
        },
    );

    let view = pushed
        .lock()
        .unwrap()
        .last()
        .cloned()
        .expect("the failure is pushed");
    let drawn = view.chat_profile.expect("the view");
    assert!(!drawn.saving, "the action that never ran is usable again");
    assert_eq!(
        drawn.manage_notice.expect("one line").action,
        ChatProfileManageActionView::Default
    );
}

#[test]
fn the_fold_carries_the_choice_beside_the_inputs() {
    let (_holder, chat) = drawn();

    let fake = Fake::answering(Answer::ChatDefault(
        Box::new(ManageWriteResult::Saved),
        Box::new(read()),
    ));
    let ran = effects::run_one(
        ChatCommand::SetChatProfileDefault {
            chat: chat.clone(),
            profile: "solo".to_owned(),
        },
        &fake,
    );

    assert!(
        ran.inputs.is_empty(),
        "the reducer knows nothing about a default profile (L11-1)"
    );
    assert_eq!(ran.chat_default.len(), 1, "one command, one answer");
    let (named, result, _read) = ran.chat_default.into_iter().next().expect("the answer");
    assert_eq!(named, chat);
    assert_eq!(result, ManageWriteResult::Saved);
    assert!(
        ran.chat_rename.is_empty() && ran.chat_duplicate.is_empty() && ran.chat_delete.is_empty(),
        "a choice is its own answer, never one of the other menu actions'"
    );
}

#[test]
fn a_choice_answer_reaches_the_page_through_the_fold() {
    let (holder, chat) = drawn();
    holder.dispatch_commands(choose(&chat, "solo"));

    // The command's own answer, folded exactly as the runner folds it.
    let pushed = holder
        .note_chat_default(&chat, &ManageWriteResult::Saved, &read())
        .expect("the answer is pushed");

    assert_eq!(
        pushed.chat_profile.expect("the view").chat_id,
        chat.as_str(),
        "the answer belongs to the chat whose child performed it"
    );
}

#[test]
fn a_step_other_than_the_profiles_document_is_still_named_as_it_is() {
    // The choice has one step, so this never happens for a real attempt; the line
    // must still say what it was given rather than inventing a step.
    let (holder, chat) = drawn();

    let stopped = ManageWriteResult::stopped(ManageStep::Chains, SetConfigOutcome::Unsupported);
    let pushed = holder
        .note_chat_default(&chat, &stopped, &read())
        .expect("the answer is pushed");

    assert_eq!(
        pushed
            .chat_profile
            .expect("the view")
            .manage_notice
            .expect("one line")
            .step,
        ChatProfileManageStepView::Chains
    );
}

#[test]
fn the_store_read_still_carries_the_definition_the_tab_draws() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_default(&chat, &ManageWriteResult::Saved, &read())
        .expect("the answer is pushed");

    let view = pushed.chat_profile.expect("the view");
    assert!(
        !view.profiles.is_empty(),
        "choosing a default never empties the ledger the tab draws"
    );
    assert_eq!(
        view.profiles.len(),
        {
            let StoreRead::Read(document) = profiles_with("team") else {
                panic!("the fixture answers a document");
            };
            document.profiles.len()
        },
        "every profile the document defines is still drawn"
    );
}
