//! Creating a profile from the Profile tab (profile-management T1, S1, S4): the
//! intent names ONE chat and ONE name, the write is a per-chat command over that
//! chat's own child, the action is disabled while the write is in flight, and a
//! write that did not happen leaves one short notice that the next successful read
//! clears - beside the mode switch's, the chain editor's, the agent rows' and the
//! pin's, never lighting them.
//!
//! Three things are the contract's and are pinned here rather than in the runtime:
//! the name the page sends is the name the command carries, a create holds the SAME
//! save slot a mode, chain, row or pin save does (profiles-editor L18), and a create
//! STORES the definition without applying anything (S1, S8): no `apply_profile`
//! command is ever built from it.
//!
//! No child and no window run here: the executor is the recording fake of
//! `chat_seam`, and the reads arrive as the channel's documented frames.

mod chat_seam;
use chat_seam::{stored, Answer, Fake};

use std::sync::{Arc, Mutex, MutexGuard};

use gentle_app::{ChatCommand, ChatId, Input, Intent};
use gentle_core::rpc::config_store::{self, NewProfileInvalid, StoreId, StoreValue};
use gentle_core::rpc::DesktopError;
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::commands::{fold_spawn_failure, Emit};
use gentle_desk_lib::contract::{OrchestratorModeView, UiIntent, ViewState};
use gentle_desk_lib::effects;
use gentle_runtime::chat_runtime::{ChatConfigRead, NewProfileWriteResult, StoreRead};

/// The channel's own documented frames, quoted from `desktop-rpc.md` in that
/// fixture: the profiles document and the fallback chains this tab draws.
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

/// The tab's ask to create one profile, naming the profile this chat uses.
fn create(chat: &ChatId, name: &str) -> UiIntent {
    create_from(chat, name, Some("team"))
}

/// The same ask, from a chat that uses `source` (or uses no profile at all).
fn create_from(chat: &ChatId, name: &str, source: Option<&str>) -> UiIntent {
    UiIntent::SaveChatProfileNew {
        chat_id: chat.as_str().to_owned(),
        name: name.to_owned(),
        source: source.map(str::to_owned),
    }
}

/// The command that ask must answer with.
fn create_command(chat: &ChatId, name: &str) -> ChatCommand {
    ChatCommand::SetChatProfileNew {
        chat: chat.clone(),
        name: name.to_owned(),
        source: Some("team".to_owned()),
    }
}

/// A refusal the owner words itself, as the typed outcome names it.
fn conflict() -> NewProfileWriteResult {
    NewProfileWriteResult::failed(config_store::SetConfigOutcome::RevisionConflict(
        DesktopError {
            code: "revision_conflict".to_owned(),
            message: "Config changed since expectedRevision was read".to_owned(),
        },
    ))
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
fn the_create_intent_asks_that_chats_own_child_to_add_the_profile() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(create(&chat, "fresh"));

    assert_eq!(
        commands,
        vec![create_command(&chat, "fresh")],
        "one write, for the one chat and the one name the intent named"
    );
}

#[test]
fn the_name_travels_exactly_as_the_user_typed_it() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(create(&chat, "team.v2-local_9"));

    let ChatCommand::SetChatProfileNew { name, .. } = &commands[0] else {
        panic!("expected the create");
    };
    assert_eq!(
        name, "team.v2-local_9",
        "the shell checks the name against the store's own rule; the page does not \
         translate it on the way"
    );
}

#[test]
fn the_profile_the_chat_uses_travels_as_the_only_thing_the_agents_come_from() {
    let (holder, chat) = open_stored();

    // The page names the profile in use; which AGENTS that profile records is the
    // store's own business, so only the name crosses the seam (L5(a), L6).
    let (_view, commands) = holder.dispatch_commands(create_from(&chat, "fresh", Some("team")));

    let ChatCommand::SetChatProfileNew { source, .. } = &commands[0] else {
        panic!("expected the create");
    };
    assert_eq!(
        source.as_deref(),
        Some("team"),
        "the create copies the agent keys of the profile this chat uses"
    );
}

#[test]
fn a_chat_that_uses_no_profile_sends_no_source() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(create_from(&chat, "fresh", None));

    let ChatCommand::SetChatProfileNew { source, .. } = &commands[0] else {
        panic!("expected the create");
    };
    assert_eq!(
        source, &None,
        "no profile in use means no agent key to copy: the new profile is born empty"
    );
}

#[test]
fn a_create_never_builds_an_apply() {
    let (holder, chat) = open_stored();

    let (_view, commands) = holder.dispatch_commands(create(&chat, "fresh"));

    assert!(
        !commands
            .iter()
            .any(|command| matches!(command, ChatCommand::ApplyChatProfile { .. })),
        "S1: a create STORES the definition and applies nothing"
    );
}

#[test]
fn the_slice_the_intent_answers_with_disables_the_action() {
    let (holder, chat) = drawn();

    let (view, _commands) = holder.dispatch_commands(create(&chat, "fresh"));

    let drawn = view.chat_profile.expect("the chat's own view");
    assert!(
        drawn.saving,
        "a write is in flight: the create action is drawn disabled until it answers"
    );
    assert!(
        !drawn.new_profile_failed,
        "nothing has failed yet: no notice before an answer"
    );
}

#[test]
fn a_failed_create_says_so_in_its_own_notice_and_keeps_the_reread_view() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_new_profile(&chat, &conflict(), &read())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the chat's own view");
    assert!(
        view.new_profile_failed,
        "the profile could not be created and the tab says so"
    );
    assert!(!view.saving, "the answer enabled the action again");
    assert!(
        !view.save_failed,
        "and it says nothing about the mode switch, which was not what was written"
    );
    assert!(
        !view.chain_failed,
        "nor about a fallback chain, which is another control"
    );
    assert!(
        !view.agents_failed,
        "nor about an agent row, which is this create's nearest neighbour"
    );
    assert!(!view.pin_failed, "nor about the pin, which is a fourth one");
    assert!(
        !view.profiles.is_empty(),
        "the ledger still draws the store's own truth, re-read after the attempt"
    );
}

#[test]
fn a_create_that_worked_leaves_no_notice() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_new_profile(&chat, &NewProfileWriteResult::Saved, &read())
        .expect("the attempt's answer is pushed");

    let view = pushed.chat_profile.expect("the chat's own view");
    assert!(
        !view.new_profile_failed,
        "a create that worked says nothing"
    );
    assert!(!view.saving);
}

#[test]
fn a_name_the_owner_refuses_is_reported_as_not_created() {
    for result in [
        NewProfileInvalid::Taken {
            name: "team".to_owned(),
        },
        NewProfileInvalid::Reserved {
            name: "__proto__".to_owned(),
        },
        NewProfileInvalid::UnsafeChar { character: ' ' },
    ] {
        let (holder, chat) = drawn();

        let pushed = holder
            .note_chat_new_profile(&chat, &NewProfileWriteResult::Invalid(result), &read())
            .expect("the attempt's answer is pushed");

        assert!(
            pushed.chat_profile.expect("the view").new_profile_failed,
            "a name the store's own rule refuses was not created either"
        );
    }
}

#[test]
fn the_notice_goes_away_on_the_next_successful_read() {
    let (holder, chat) = drawn();
    holder.note_chat_new_profile(&chat, &conflict(), &read());
    assert!(
        holder
            .view()
            .chat_profile
            .expect("the view")
            .new_profile_failed
    );

    let pushed = holder
        .note_chat_profile(&chat, &read())
        .expect("a read that reached a store is a view");

    assert!(
        !pushed.chat_profile.expect("the view").new_profile_failed,
        "the next successful read clears the notice, with no timer and no toast"
    );
}

#[test]
fn a_read_that_reached_no_store_does_not_clear_the_notice() {
    let (holder, chat) = drawn();
    holder.note_chat_new_profile(&chat, &conflict(), &read());

    assert!(holder
        .note_chat_profile(&chat, &ChatConfigRead::unasked())
        .is_none());
    assert!(
        holder
            .view()
            .chat_profile
            .expect("the view")
            .new_profile_failed,
        "and it is not the successful read the notice waits for"
    );
}

#[test]
fn the_answer_enables_the_action_even_when_the_reread_reached_no_store() {
    let (holder, chat) = drawn();

    let pushed = holder
        .note_chat_new_profile(&chat, &conflict(), &ChatConfigRead::unasked())
        .expect("the attempt's own answer is pushed");

    let view = pushed.chat_profile.expect("the previous view stays");
    assert!(!view.saving, "the action is usable again");
    assert!(view.new_profile_failed, "and the notice reaches the page");
}

#[test]
fn a_read_in_flight_does_not_block_the_create() {
    let (holder, chat) = open_stored();
    let (_view, reads) = holder.dispatch_commands(UiIntent::RefreshChatProfile {
        chat_id: chat.as_str().to_owned(),
    });
    assert_eq!(
        reads.len(),
        1,
        "the read is in flight, holding the READ slot"
    );

    let (_view, commands) = holder.dispatch_commands(create(&chat, "fresh"));

    assert_eq!(
        commands,
        vec![create_command(&chat, "fresh")],
        "a create holds the SAVE slot: it never waits on a read (L18)"
    );
}

#[test]
fn a_second_create_while_one_is_in_flight_is_dropped() {
    let (holder, chat) = drawn();
    let (first, commands) = holder.dispatch_commands(create(&chat, "fresh"));
    assert_eq!(commands.len(), 1, "the first create runs");

    let (second, dropped) = holder.dispatch_commands(create(&chat, "other"));

    assert!(
        dropped.is_empty(),
        "a second create while one is in flight writes nothing"
    );
    assert_eq!(
        second, first,
        "and it answers the slice as it stands, its action still disabled"
    );
}

#[test]
fn an_agent_save_while_a_create_is_in_flight_is_dropped() {
    let (holder, chat) = drawn();
    holder.dispatch_commands(create(&chat, "fresh"));

    let (_view, dropped) = holder.dispatch_commands(UiIntent::SaveChatProfileAgent {
        chat_id: chat.as_str().to_owned(),
        profile: "team".to_owned(),
        agent: "worker".to_owned(),
        model: Some("openai/gpt-next".to_owned()),
        thinking: None,
    });

    assert!(
        dropped.is_empty(),
        "the create action and the agent editor hold the SAME save slot"
    );
}

#[test]
fn a_mode_save_while_a_create_is_in_flight_is_dropped() {
    let (holder, chat) = drawn();
    holder.dispatch_commands(create(&chat, "fresh"));

    let (_view, dropped) = holder.dispatch_commands(UiIntent::SaveChatProfileMode {
        chat_id: chat.as_str().to_owned(),
        profile: "team".to_owned(),
        mode: OrchestratorModeView::FullDelegation,
    });

    assert!(
        dropped.is_empty(),
        "one save per chat in flight, whichever control started it"
    );
}

#[test]
fn a_create_that_answered_frees_the_chat_for_the_next_one() {
    let (holder, chat) = drawn();
    holder.dispatch_commands(create(&chat, "fresh"));

    holder
        .note_chat_new_profile(&chat, &NewProfileWriteResult::Saved, &read())
        .expect("the create's answer is pushed");

    let (_view, commands) = holder.dispatch_commands(create(&chat, "other"));
    assert_eq!(commands.len(), 1, "the next create is accepted again");
}

#[test]
fn the_fold_carries_the_create_beside_the_inputs() {
    let (_holder, chat) = drawn();
    let fake = Fake::answering(Answer::ChatNewProfile(
        Box::new(NewProfileWriteResult::Saved),
        Box::new(read()),
    ));

    let ran = effects::run_one(create_command(&chat, "fresh"), &fake);

    assert!(
        ran.inputs.is_empty(),
        "the reducer knows nothing about a profile being created (L11-1)"
    );
    assert_eq!(ran.chat_new_profile.len(), 1, "one command, one answer");
    let (named, result, _read) = ran.chat_new_profile.into_iter().next().expect("the answer");
    assert_eq!(named, chat);
    assert_eq!(result, NewProfileWriteResult::Saved);
    assert_eq!(
        fake.asked(),
        vec![create_command(&chat, "fresh")],
        "the command that ran is the one the intent asked for"
    );
}

#[test]
fn closing_the_chat_drops_the_save_state_with_its_view() {
    let (holder, chat) = drawn();
    holder.dispatch_commands(create(&chat, "fresh"));
    assert!(holder.view().chat_profile.expect("the view").saving);

    holder.fold_input(Input::ChatClosed {
        chat: chat.clone(),
        expected: true,
    });

    assert!(
        holder.view().chat_profile.is_none(),
        "a closed chat's view is dropped (L11-4)"
    );
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    assert!(
        holder.view().chat_profile.is_none(),
        "and a reopened chat starts with no save in flight: the write died with it"
    );
}

#[test]
fn a_create_that_answers_after_its_chat_closed_is_dropped() {
    let (holder, chat) = drawn();
    holder.fold_input(Input::Intent(Intent::CloseChat(chat.clone())));
    holder.fold_input(Input::ChatClosed {
        chat: chat.clone(),
        expected: true,
    });

    assert!(
        holder
            .note_chat_new_profile(&chat, &conflict(), &read())
            .is_none(),
        "a write that answers after its chat closed changes nothing and pushes nothing"
    );
}

#[test]
fn a_create_that_could_not_start_reenables_the_action_and_says_so() {
    let (holder, chat) = drawn();
    let (_view, commands) = holder.dispatch_commands(create(&chat, "fresh"));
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
    assert!(
        view.new_profile_failed,
        "and the profile could not be created, in one short line the tab draws"
    );
}
