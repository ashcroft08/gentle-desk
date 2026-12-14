//! What the phone's chrome draws with (phone-access S5): the language this app
//! words itself in and the theme this run paints, carried by EVERY snapshot.
//!
//! A page opened at a deep link - a chat, an agent's thread - never asks for the
//! inbox, so a chrome carried by the inbox alone would leave that page in the
//! wrong theme and the wrong words until the reader went back. This file pins
//! the three snapshots against each other and against the two sources: the
//! language of the app state (the config's, which the window's own notices follow
//! too) and the one read of the theme the app hands the phone at startup.
//!
//! The theme source is armed by ONE test in this binary ([`OnceLock`]): the
//! process that runs these tests arms it once and every later snapshot answers
//! with it, which is exactly how the app behaves - `run`'s setup step arms it once.

use std::sync::Arc;

use gentle_app::{ChatId, Input, Intent, SessionItem};
use gentle_core::rpc::{decode_line, Decoded, RpcEvent, UiRequest};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::{
    LanguageView, PhoneAgentThreadView, PhoneChatDetailView, PhoneInboxView, ThemeView,
};
use gentle_desk_lib::phone::{watch_theme, Topic};
use gentle_runtime::app_config::Theme;

const CHAT: &str = "/sessions/only.jsonl";

/// The inbox as the hub would publish it, parsed back into the contract's shape.
fn inbox(holder: &AppStateHolder) -> PhoneInboxView {
    let json = holder
        .phone_snapshot(&Topic::Inbox)
        .expect("the inbox always exists");
    serde_json::from_str(&json).expect("the inbox is the contract's shape")
}

/// One chat as the hub would publish it.
fn chat(holder: &AppStateHolder, id: &ChatId) -> PhoneChatDetailView {
    let json = holder
        .phone_snapshot(&Topic::Chat(id.as_str().to_owned()))
        .expect("an open chat is a topic");
    serde_json::from_str(&json).expect("a chat is the contract's shape")
}

/// One agent's thread as the hub would publish it.
fn agent_thread(holder: &AppStateHolder, id: &ChatId, agent: &str) -> PhoneAgentThreadView {
    let json = holder
        .phone_snapshot(&Topic::Agent {
            chat: id.as_str().to_owned(),
            agent: agent.to_owned(),
        })
        .expect("a listed agent is a topic");
    serde_json::from_str(&json).expect("an agent thread is the contract's shape")
}

/// An open chat whose child answered, with one agent on its task list.
fn open_with_agent(holder: &AppStateHolder) -> ChatId {
    holder.fold_input(Input::SessionsLoaded(vec![SessionItem {
        path: CHAT.to_owned(),
        title: "Seguimos con gentle-desk".to_owned(),
        cwd: "/home/me/gentle-desk".to_owned(),
        modified_ms: 1_000,
        message_count: 3,
    }]));
    let id = ChatId::of_session(CHAT);
    holder.fold_input(Input::Intent(Intent::OpenChat(id.clone())));
    holder.fold_input(Input::ChatOpened { chat: id.clone() });
    holder.fold_input(Input::ChatEvent {
        chat: id.clone(),
        event: RpcEvent::UiRequest(UiRequest::FireAndForget {
            id: "w".to_owned(),
            method: "setWidget".to_owned(),
            raw: serde_json::json!({
                "type": "extension_ui_request", "id": "w", "method": "setWidget",
                "widgetKey": "gentle-agents",
                "widgetLines": [serde_json::json!({
                    "schema": "gentle-agents.activity/v1",
                    "summary": {"running": 1, "queued": 0, "waiting": 0, "finished": 0},
                    "tasks": [{
                        "summary": {
                            "id": "h1",
                            "agent": "gentle-ai-verify",
                            "label": "h1 job",
                            "prompt": "Do the h1 thing",
                            "status": "running",
                            "createdAt": 1_765_000_000_000i64,
                            "startedAt": 1_765_000_000_000i64,
                            "turns": 4,
                            "toolCalls": 12,
                            "lastStep": "bash netstat -ano",
                        },
                        "thread": {
                            "version": 1,
                            "dropped": 0,
                            "items": [{"kind": "text", "text": "h1 reporting."}],
                        },
                    }],
                }).to_string()],
            }),
        }),
    });
    // One decoded child event, so the agent's thread really carries something.
    let reply = match decode_line(
        r#"{"type":"response","command":"get_state","success":true,
            "data":{"sessionId":"s","model":{"id":"m","name":"Claude","provider":"anthropic"}}}"#,
    ) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    };
    holder.fold_input(Input::ChatEvent {
        chat: id.clone(),
        event: RpcEvent::AgentStart,
    });
    holder.fold_input(Input::ChatEvent {
        chat: id.clone(),
        event: reply,
    });
    id
}

#[test]
fn every_snapshot_carries_the_apps_language_and_the_theme_this_run_paints() {
    // A temp dir holds the config file, so the user's own is never touched.
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = dir.path().join("config.json");
    let holder =
        AppStateHolder::with_config(gentle_desk_lib::config::ConfigSnapshot::at(Some(&path)));
    let id = open_with_agent(&holder);

    // A run that stored no preference, and a phone that was armed nothing: English
    // and `system` - the two defaults every other side uses for "chose none".
    let first = inbox(&holder);
    assert_eq!(first.chrome.language, LanguageView::En);
    assert_eq!(first.chrome.theme, ThemeView::System);

    // The language the app is set to is the language of the PHONE's chrome too:
    // the config's own value, which the window's notices are worded through.
    holder.set_language(LanguageView::Es);
    // The state learns the config's language on the next fold, which is the step
    // the intent that moved it answers with (`bridge::speak`).
    holder.fold_input(Input::Intent(Intent::OpenChat(id.clone())));
    assert_eq!(inbox(&holder).chrome.language, LanguageView::Es);
    assert_eq!(chat(&holder, &id).chrome.language, LanguageView::Es);
    assert_eq!(
        agent_thread(&holder, &id, "h1").chrome.language,
        LanguageView::Es,
        "an agent's thread is the page a deep link opens most directly"
    );

    // The theme comes from the app's one read of its config. Arming it is the
    // startup step this test stands in for; it is armed once per process.
    watch_theme(Arc::new(|| Theme::Gentle));

    for theme in [inbox(&holder).chrome.theme, chat(&holder, &id).chrome.theme] {
        assert_eq!(theme, ThemeView::Gentle);
    }
    assert_eq!(
        agent_thread(&holder, &id, "h1").chrome.theme,
        ThemeView::Gentle
    );

    // The chrome is the same value on every route: one look, one set of words.
    assert_eq!(inbox(&holder).chrome, chat(&holder, &id).chrome);
}
