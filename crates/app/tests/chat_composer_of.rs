//! One chat's composer data (pwa-parity S6): the model, thinking level, model
//! list and thinking levels its OWN child answered are kept for that chat,
//! whichever chat the window is on, and the three chat-targeted intents act on
//! the chat they name without moving the foreground one.

use gentle_app::{update_chats, AppState, ChatCommand, ChatId, Effects, Input, Intent};
use gentle_core::rpc::{RpcCommand, RpcEvent, RpcResponse};

const SESSION_A: &str = "/sessions/a.jsonl";
const SESSION_B: &str = "/sessions/b.jsonl";

/// Opens one chat and confirms it, on top of `state`.
fn opened(state: AppState, path: &str) -> (AppState, ChatId) {
    let chat = ChatId::of_session(path);
    let state = update_chats(state, Input::Intent(Intent::OpenChat(chat.clone()))).0;
    let state = update_chats(state, Input::ChatOpened { chat: chat.clone() }).0;
    (state, chat)
}

/// Folds one child response of `chat`.
fn response(
    state: AppState,
    chat: &ChatId,
    command: &str,
    outcome: Result<serde_json::Value, &str>,
) -> (AppState, Effects) {
    update_chats(
        state,
        Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::Response(RpcResponse {
                id: None,
                command: command.to_owned(),
                outcome: outcome.map_err(str::to_owned),
            }),
        },
    )
}

/// Two chats open with `A` in front: what every test here needs.
fn two_chats() -> (AppState, ChatId, ChatId) {
    let (state, b) = opened(AppState::default(), SESSION_B);
    let (state, a) = opened(state, SESSION_A);
    // `opened` re-opens the chat it is given as the foreground one: A was opened
    // last so it is in front and B is the chat the phone acts on.
    (state, a, b)
}

#[test]
fn one_chats_child_answers_for_that_chat_while_another_is_in_front() {
    let (state, _a, b) = two_chats();

    let (state, _) = response(
        state,
        &b,
        "get_state",
        Ok(serde_json::json!({
            "model": {"id": "m2", "name": "Model Two", "provider": "prov", "reasoning": true},
            "thinkingLevel": "high",
        })),
    );
    let (state, _) = response(
        state,
        &b,
        "get_available_models",
        Ok(serde_json::json!({
            "models": [{"id": "m1", "name": "Model One", "provider": "prov"}],
        })),
    );
    let (state, _) = response(
        state,
        &b,
        "get_available_thinking_levels",
        Ok(serde_json::json!({ "levels": ["low", "high"] })),
    );

    assert_eq!(state.chats.thinking_level(&b), Some("high"));
    assert_eq!(
        state.chats.thinking_levels(&b),
        ["low".to_owned(), "high".to_owned()]
    );
    assert_eq!(state.chats.models(&b).len(), 1);
    assert_eq!(state.chats.models(&b)[0].name, "Model One");
    assert_eq!(
        state.chats.model(&b).map(|m| m.name.as_str()),
        Some("Model Two")
    );
    // The foreground chip's own fields were not filled by another chat's child.
    assert!(
        state.models.is_empty(),
        "the foreground chip keeps its own list"
    );
    assert!(state.thinking_levels.is_empty());
    assert!(state.thinking_level.is_none());
}

#[test]
fn the_three_intents_act_on_the_chat_they_name_and_never_the_foreground() {
    let (state, a, b) = two_chats();

    let (state, effects) = update_chats(
        state,
        Input::Intent(Intent::RequestComposerOf { chat: b.clone() }),
    );
    assert_eq!(
        effects.chat_commands,
        vec![
            ChatCommand::Send {
                chat: b.clone(),
                rpc: RpcCommand::GetState,
            },
            ChatCommand::Send {
                chat: b.clone(),
                rpc: RpcCommand::GetAvailableModels,
            },
            ChatCommand::Send {
                chat: b.clone(),
                rpc: RpcCommand::GetAvailableThinkingLevels,
            },
        ]
    );
    assert_eq!(
        state.chats.foreground(),
        Some(&a),
        "the window did not move"
    );

    let (state, effects) = update_chats(
        state,
        Input::Intent(Intent::SelectModelOf {
            chat: b.clone(),
            provider: "prov".to_owned(),
            model_id: "m2".to_owned(),
        }),
    );
    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: b.clone(),
            rpc: RpcCommand::SetModel {
                provider: "prov".to_owned(),
                model_id: "m2".to_owned(),
            },
        }]
    );

    let (state, effects) = update_chats(
        state,
        Input::Intent(Intent::SelectThinkingLevelOf {
            chat: b.clone(),
            level: "high".to_owned(),
        }),
    );
    assert_eq!(
        effects.chat_commands,
        vec![ChatCommand::Send {
            chat: b.clone(),
            rpc: RpcCommand::SetThinkingLevel {
                level: "high".to_owned(),
            },
        }]
    );
    assert_eq!(
        state.chats.thinking_level(&b),
        Some("high"),
        "the level is recorded optimistically on that chat"
    );
    assert!(
        state.thinking_level.is_none(),
        "the foreground chip is untouched"
    );
    assert_eq!(state.chats.foreground(), Some(&a));

    let ghost = ChatId::of_session("/sessions/ghost.jsonl");
    for intent in [
        Intent::RequestComposerOf {
            chat: ghost.clone(),
        },
        Intent::SelectModelOf {
            chat: ghost.clone(),
            provider: "prov".to_owned(),
            model_id: "m2".to_owned(),
        },
        Intent::SelectThinkingLevelOf {
            chat: ghost,
            level: "high".to_owned(),
        },
    ] {
        let (_state, effects) = update_chats(state.clone(), Input::Intent(intent));
        assert_eq!(
            effects.chat_commands,
            Vec::new(),
            "an unknown chat is asked nothing"
        );
    }
}

#[test]
fn a_failed_level_clears_it_and_a_model_switch_asks_its_levels() {
    let (state, _a, b) = two_chats();
    let (state, _) = update_chats(
        state,
        Input::Intent(Intent::SelectThinkingLevelOf {
            chat: b.clone(),
            level: "high".to_owned(),
        }),
    );
    let (state, _) = response(state, &b, "set_thinking_level", Err("not supported"));
    assert_eq!(
        state.chats.thinking_level(&b),
        None,
        "a failed level rolls back to unknown"
    );

    let (_state, effects) = response(
        state,
        &b,
        "set_model",
        Ok(serde_json::json!({"id": "m2", "name": "Model Two", "provider": "prov"})),
    );
    assert_eq!(
        effects.chat_commands,
        vec![
            ChatCommand::Send {
                chat: b.clone(),
                rpc: RpcCommand::GetState,
            },
            ChatCommand::Send {
                chat: b.clone(),
                rpc: RpcCommand::GetAvailableThinkingLevels,
            },
        ],
        "a switch asks that chat's own child for its levels again"
    );
}

#[test]
fn a_desktop_thinking_level_change_is_reflected_on_the_foreground_chat() {
    let (state, a) = opened(AppState::default(), SESSION_A);
    let (state, _) = response(
        state,
        &a,
        "get_state",
        Ok(serde_json::json!({ "thinkingLevel": "low" })),
    );
    assert_eq!(state.chats.thinking_level(&a), Some("low"));

    let (state, _) = update_chats(
        state,
        Input::Intent(Intent::SelectThinkingLevel {
            level: "high".to_owned(),
        }),
    );

    assert_eq!(state.thinking_level.as_deref(), Some("high"));
    assert_eq!(
        state.chats.thinking_level(&a),
        Some("high"),
        "the chat's own level follows the desktop chip at once"
    );
}
