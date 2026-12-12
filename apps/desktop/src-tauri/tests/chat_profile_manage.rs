//! Renaming, duplicating and deleting a profile from the Profile tab
//! (profile-management T3, S5, S8, S9): the intent names ONE chat and ONE
//! profile, the write is a per-chat command over that chat's own child, the
//! action is disabled while it is in flight, and an action that did not finish
//! leaves ONE line naming what it was and the first write that did not happen.
//!
//! Three things are the contract's and are pinned here rather than in the runtime:
//! both names travel exactly as the page built them; a manage action holds the
//! SAME one-save slot a mode, chain, row, pin or create write holds (L18); and
//! none of the three ever builds an apply (S8): a profile write STORES the
//! definition.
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
    ChatProfileManageActionView, ChatProfileManageStepView, OrchestratorModeView, UiIntent,
    ViewState,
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

/// The tab's ask to rename one profile.
fn rename(chat: &ChatId, profile: &str, name: &str) -> UiIntent {
    UiIntent::RenameChatProfile {
        chat_id: chat.as_str().to_owned(),
        profile: profile.to_owned(),
        name: name.to_owned(),
    }
}

/// The tab's ask to duplicate one profile.
fn duplicate(chat: &ChatId, profile: &str, name: &str) -> UiIntent {
    UiIntent::DuplicateChatProfile {
        chat_id: chat.as_str().to_owned(),
        profile: profile.to_owned(),
        name: name.to_owned(),
    }
}

/// The tab's ask to delete one profile, naming the default it chose when the
/// deleted profile is the default.
fn delete(chat: &ChatId, profile: &str, default: Option<&str>) -> UiIntent {
    UiIntent::DeleteChatProfile {
        chat_id: chat.as_str().to_owned(),
        profile: profile.to_owned(),
        default: default.map(str::to_owned),
    }
}

/// A refusal the owner words itself, as the typed outcome names it.
fn conflict() -> ManageWriteResult {
    ManageWriteResult::failed(SetConfigOutcome::RevisionConflict(DesktopError {
        code: "revision_conflict".to_owned(),
        message: "Config changed since expectedRevision was read".to_owned(),
    }))
}

/// A rename that stopped at its second write: the profiles document landed and
/// the chains did not.
fn stopped_at_chains() -> ManageWriteResult {
    ManageWriteResult::Stopped(
        ManageStep::Chains,
        Box::new(SetConfigOutcome::InvalidData(DesktopError {
            code: "invalid_data".to_owned(),
            message: "the document is not canonical".to_owned(),
        })),
    )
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
fn the_rename_intent_asks_that_chats_own_child_with_both_names() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(rename(&chat, "team", "renamed"));

    assert_eq!(
        commands,
        vec![ChatCommand::SetChatProfileRename {
            chat: chat.clone(),
            from: "team".to_owned(),
            to: "renamed".to_owned(),
        }],
        "one write, for the one chat and the two names the intent named"
    );
}

#[test]
fn the_both_names_travel_exactly_as_the_user_typed_them() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(rename(&chat, "team", "team.v2-local_9"));

    let ChatCommand::SetChatProfileRename { from, to, .. } = &commands[0] else {
        panic!("expected the rename");
    };
    assert_eq!(from, "team", "the store's own key, as the tab named it");
    assert_eq!(
        to, "team.v2-local_9",
        "the shell checks the new name against the store's own rule; the page does not \
         translate it on the way"
    );
}

#[test]
fn the_duplicate_intent_carries_the_source_and_the_new_name() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(duplicate(&chat, "team", "copy"));

    assert_eq!(
        commands,
        vec![ChatCommand::SetChatProfileDuplicate {
            chat: chat.clone(),
            source: "team".to_owned(),
            name: "copy".to_owned(),
        }]
    );
}

#[test]
fn the_delete_intent_carries_the_chosen_default_only_when_the_dialog_asked() {
    let (holder, chat) = open_stored();

    let (_view, with_default) = holder.dispatch_commands(delete(&chat, "team", Some("solo")));
    assert_eq!(
        with_default,
        vec![ChatCommand::SetChatProfileDelete {
            chat: chat.clone(),
            profile: "team".to_owned(),
            default: Some("solo".to_owned()),
        }],
        "L11(b): the dialog names which profile becomes the default before it confirms"
    );

    let (holder, chat) = open_stored();
    let (_view, without) = holder.dispatch_commands(delete(&chat, "solo", None));
    let ChatCommand::SetChatProfileDelete { default, .. } = &without[0] else {
        panic!("expected the delete");
    };
    assert_eq!(
        default, &None,
        "a delete the dialog did not ask about a default for carries none: the runtime \
         decides from the store whether one is needed"
    );
}

#[test]
fn no_manage_intent_builds_an_apply() {
    for intent in [
        UiIntent::RenameChatProfile {
            chat_id: String::new(),
            profile: "team".to_owned(),
            name: "renamed".to_owned(),
        },
        UiIntent::DuplicateChatProfile {
            chat_id: String::new(),
            profile: "team".to_owned(),
            name: "copy".to_owned(),
        },
        UiIntent::DeleteChatProfile {
            chat_id: String::new(),
            profile: "team".to_owned(),
            default: Some("solo".to_owned()),
        },
    ] {
        let (holder, chat) = open_stored();
        let intent = match intent {
            UiIntent::RenameChatProfile { profile, name, .. } => rename(&chat, &profile, &name),
            UiIntent::DuplicateChatProfile { profile, name, .. } => {
                duplicate(&chat, &profile, &name)
            }
            UiIntent::DeleteChatProfile {
                profile, default, ..
            } => delete(&chat, &profile, default.as_deref()),
            other => panic!("not a manage intent: {other:?}"),
        };

        let (_view, commands) = holder.dispatch_commands(intent);

        assert_eq!(commands.len(), 1, "the action asks for one command");
        assert!(
            !commands
                .iter()
                .any(|command| matches!(command, ChatCommand::ApplyChatProfile { .. })),
            "S8: a manage action STORES the definition and applies nothing"
        );
    }
}

#[test]
fn the_slice_the_intent_answers_with_disables_the_action() {
    let (holder, chat) = drawn();

    let (view, _commands) = holder.dispatch_commands(rename(&chat, "team", "renamed"));

    let drawn = view.chat_profile.expect("the chat's own view");
    assert!(
        drawn.saving,
        "a write is in flight: the menu's actions are drawn disabled until it answers"
    );
    assert!(
        drawn.manage_notice.is_none(),
        "nothing has failed yet: no line before an answer"
    );
}

#[test]
fn a_finished_rename_leaves_no_line() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_rename(&chat, &ManageWriteResult::Saved, &read())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the chat's own view");
    assert!(
        view.manage_notice.is_none(),
        "a rename that worked says nothing"
    );
    assert!(!view.saving, "the answer enabled the action again");
}

#[test]
fn a_rename_that_stopped_at_the_chains_says_what_was_done_and_what_was_not() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_rename(&chat, &stopped_at_chains(), &read())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the chat's own view");
    let notice = view.manage_notice.expect("one line says what happened");
    assert_eq!(
        notice.action,
        ChatProfileManageActionView::Rename,
        "the line names the action, so it never says 'deleted' about a rename"
    );
    assert_eq!(
        notice.step,
        ChatProfileManageStepView::Chains,
        "and the first write that did not happen: the rename itself landed"
    );
    assert!(!view.saving);
}

#[test]
fn a_delete_that_stopped_at_the_pin_says_so_in_its_own_line() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_delete(
            &chat,
            &ManageWriteResult::Stopped(
                ManageStep::Pin,
                Box::new(SetConfigOutcome::RevisionConflict(DesktopError {
                    code: "revision_conflict".to_owned(),
                    message: "stale".to_owned(),
                })),
            ),
            &read(),
        )
        .expect("the attempt's answer is pushed");

    let notice = pushed
        .chat_profile
        .expect("the view")
        .manage_notice
        .expect("one line");
    assert_eq!(notice.action, ChatProfileManageActionView::Delete);
    assert_eq!(notice.step, ChatProfileManageStepView::Pin);
}

#[test]
fn a_manage_line_never_lights_another_control() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_duplicate(&chat, &conflict(), &read())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the chat's own view");
    let notice = view.manage_notice.expect("the duplicate did not happen");
    assert_eq!(notice.action, ChatProfileManageActionView::Duplicate);
    assert_eq!(
        notice.step,
        ChatProfileManageStepView::Profiles,
        "the profiles write is the one that did not happen, so nothing was written"
    );
    assert!(!view.save_failed, "not the mode switch's line");
    assert!(!view.chain_failed, "not a chain's");
    assert!(!view.agents_failed, "not an agent row's");
    assert!(!view.pin_failed, "not the pin's");
    assert!(!view.new_profile_failed, "not the create's");
    assert!(!view.new_chain_failed, "nor the new-chain dialog's");
    assert!(
        !view.profiles.is_empty(),
        "the ledger still draws the store's own truth, re-read after the attempt"
    );
}

#[test]
fn the_line_goes_away_on_the_next_successful_read() {
    let (holder, chat) = drawn();
    holder.note_chat_rename(&chat, &stopped_at_chains(), &read());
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
        "the next successful read clears the line, with no timer and no toast"
    );
}

#[test]
fn a_read_that_reached_no_store_does_not_clear_the_line() {
    let (holder, chat) = drawn();
    holder.note_chat_rename(&chat, &stopped_at_chains(), &read());

    assert!(holder
        .note_chat_profile(&chat, &ChatConfigRead::unasked())
        .is_none());
    assert!(
        holder
            .view()
            .chat_profile
            .expect("the view")
            .manage_notice
            .is_some(),
        "and it is not the successful read the line waits for"
    );
}

#[test]
fn the_answer_enables_the_action_even_when_the_reread_reached_no_store() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_delete(&chat, &conflict(), &ChatConfigRead::unasked())
        .expect("the attempt's own answer is pushed");

    let view = pushed.chat_profile.expect("the previous view stays");
    assert!(!view.saving, "the action is usable again");
    assert!(
        view.manage_notice.is_some(),
        "and the line reaches the page"
    );
}

#[test]
fn a_read_in_flight_does_not_block_a_manage_action() {
    let (holder, chat) = open_stored();
    let (_view, reads) = holder.dispatch_commands(UiIntent::RefreshChatProfile {
        chat_id: chat.as_str().to_owned(),
    });
    assert_eq!(
        reads.len(),
        1,
        "the read is in flight, holding the READ slot"
    );

    let (_view, commands) = holder.dispatch_commands(rename(&chat, "team", "renamed"));

    assert_eq!(
        commands.len(),
        1,
        "a manage action holds the SAVE slot: it never waits on a read (L18)"
    );
}

#[test]
fn a_second_manage_action_while_one_is_in_flight_is_dropped() {
    let (holder, chat) = drawn();
    let (first, commands) = holder.dispatch_commands(rename(&chat, "team", "renamed"));
    assert_eq!(commands.len(), 1, "the first action runs");

    let (second, dropped) = holder.dispatch_commands(delete(&chat, "solo", None));

    assert!(
        dropped.is_empty(),
        "a second action while one is in flight writes nothing"
    );
    assert_eq!(
        second, first,
        "and it answers the slice as it stands, its actions still disabled"
    );
}

#[test]
fn the_other_writes_of_the_tab_are_dropped_while_a_manage_action_runs() {
    let (holder, chat) = drawn();
    holder.dispatch_commands(rename(&chat, "team", "renamed"));

    let (_view, agent) = holder.dispatch_commands(UiIntent::SaveChatProfileAgent {
        chat_id: chat.as_str().to_owned(),
        profile: "team".to_owned(),
        agent: "worker".to_owned(),
        model: Some("openai/gpt-next".to_owned()),
        thinking: None,
    });
    let (_view, mode) = holder.dispatch_commands(UiIntent::SaveChatProfileMode {
        chat_id: chat.as_str().to_owned(),
        profile: "team".to_owned(),
        mode: OrchestratorModeView::FullDelegation,
    });
    let (_view, create) = holder.dispatch_commands(UiIntent::SaveChatProfileNew {
        chat_id: chat.as_str().to_owned(),
        name: "fresh".to_owned(),
        source: None,
    });

    assert!(
        agent.is_empty(),
        "one save per chat, whichever control started it"
    );
    assert!(mode.is_empty(), "the mode switch waits too");
    assert!(create.is_empty(), "and so does the create");
}

#[test]
fn a_manage_action_that_answered_frees_the_chat_for_the_next_one() {
    let (holder, chat) = drawn();
    holder.dispatch_commands(rename(&chat, "team", "renamed"));

    holder
        .note_chat_rename(&chat, &ManageWriteResult::Saved, &read())
        .expect("the rename's answer is pushed");

    let (_view, commands) = holder.dispatch_commands(duplicate(&chat, "team", "copy"));
    assert_eq!(commands.len(), 1, "the next action is accepted again");
}

#[test]
fn the_fold_carries_each_manage_answer_beside_the_inputs() {
    let (_holder, chat) = drawn();

    let fake = Fake::answering(Answer::ChatRename(
        Box::new(ManageWriteResult::Saved),
        Box::new(read()),
    ));
    let ran = effects::run_one(
        ChatCommand::SetChatProfileRename {
            chat: chat.clone(),
            from: "team".to_owned(),
            to: "renamed".to_owned(),
        },
        &fake,
    );
    assert!(
        ran.inputs.is_empty(),
        "the reducer knows nothing about a profile being renamed (L11-1)"
    );
    assert_eq!(ran.chat_rename.len(), 1, "one command, one answer");

    let fake = Fake::answering(Answer::ChatDuplicate(
        Box::new(ManageWriteResult::Saved),
        Box::new(read()),
    ));
    let ran = effects::run_one(
        ChatCommand::SetChatProfileDuplicate {
            chat: chat.clone(),
            source: "team".to_owned(),
            name: "copy".to_owned(),
        },
        &fake,
    );
    assert_eq!(ran.chat_duplicate.len(), 1);

    let fake = Fake::answering(Answer::ChatDelete(
        Box::new(ManageWriteResult::Saved),
        Box::new(read()),
    ));
    let ran = effects::run_one(
        ChatCommand::SetChatProfileDelete {
            chat: chat.clone(),
            profile: "team".to_owned(),
            default: Some("solo".to_owned()),
        },
        &fake,
    );
    assert_eq!(ran.chat_delete.len(), 1);
    let (named, result, _read) = ran.chat_delete.into_iter().next().expect("the answer");
    assert_eq!(named, chat);
    assert_eq!(result, ManageWriteResult::Saved);
}

#[test]
fn a_manage_action_that_could_not_start_reenables_the_action_and_says_so() {
    for intent in [
        rename(&stored(), "team", "renamed"),
        duplicate(&stored(), "team", "copy"),
        delete(&stored(), "team", Some("solo")),
    ] {
        let (holder, chat) = drawn();
        let (_view, commands) = holder.dispatch_commands(intent);
        assert!(holder.view().chat_profile.expect("the view").saving);
        let (emit, pushed) = recorder();

        fold_spawn_failure(&holder, &emit, &commands[0]);

        let views = lock(&pushed);
        assert_eq!(
            views.len(),
            1,
            "one command that could not start answers the web with one slice"
        );
        let view = views[0]
            .chat_profile
            .clone()
            .expect("the slice carries that chat's own view");
        assert!(
            !view.saving,
            "the click is answered: the action may be used again"
        );
        let notice = view
            .manage_notice
            .expect("and the action did not happen, in one short line");
        assert_eq!(
            notice.step,
            ChatProfileManageStepView::Profiles,
            "nothing was written at all: {chat}"
        );
    }
}

#[test]
fn closing_the_chat_drops_the_manage_state_with_its_view() {
    let (holder, chat) = drawn();
    holder.dispatch_commands(rename(&chat, "team", "renamed"));
    assert!(holder.view().chat_profile.expect("the view").saving);

    holder.fold_input(Input::ChatClosed {
        chat: chat.clone(),
        expected: true,
    });

    assert!(
        holder.view().chat_profile.is_none(),
        "a closed chat's view is dropped (L11-4)"
    );
}

#[test]
fn a_manage_answer_after_its_chat_closed_is_dropped() {
    let (holder, chat) = drawn();
    holder.fold_input(Input::Intent(Intent::CloseChat(chat.clone())));
    holder.fold_input(Input::ChatClosed {
        chat: chat.clone(),
        expected: true,
    });

    assert!(
        holder
            .note_chat_rename(&chat, &conflict(), &read())
            .is_none(),
        "a write that answers after its chat closed changes nothing and pushes nothing"
    );
}
