//! The one line a chat shows after its model changed (model-fallback T1, S3).
//!
//! The desk's own switch is made against the chat's child (the fallback runs in
//! `gentle-backend`, the layer that owns a child's pipe and the
//! `/gentle:desktop` channel into it). What the app owns is the SENTENCE: the
//! reply of `set_model` is the proof the chat really moved, and the failure the
//! reducer remembered is what the line is built from, so the user reads from ->
//! to and the cause instead of only the banner that stayed.
//!
//! Two replies deliberately say nothing:
//!
//! - one that lands on the model that failed (nothing moved), and
//! - one that follows the user's own pick, which is the switch the chip always
//!   allowed: [`Chats::note_manual_model`] forgets the failure as that intent is
//!   folded, so this notice never claims the desk did what the user did.

use gentle_core::chat::{notice, ChatState, Failure};
use gentle_core::i18n::Language;
use serde_json::Value;

use super::ChatId;
use super::Chats;
use crate::chip;

/// The fallback notice one `set_model` reply owes the thread it answers: from ->
/// to and the cause, in `language`, and the failure is consumed by it.
///
/// Shared by both shells, because the rule is the transcript's own: the failed
/// turn is remembered in [`ChatState`], whichever shell folded it.
pub(crate) fn chat_fallback_notice(
    chat: &mut ChatState,
    reply: &Value,
    language: Language,
) -> Option<String> {
    let to = chip::model_from_value(Some(reply))?;
    let to = format!("{}/{}", to.provider, to.model_id);
    if chat.provider_failure.as_ref()?.from == to {
        return None;
    }
    let failure = chat.provider_failure.take()?;
    Some(notice(language, &failure, &to))
}

impl Chats {
    /// The fallback notice this chat's `set_model` reply owes, if any: from ->
    /// to and the cause, in `language`.
    ///
    /// The remembered failure is CONSUMED by the line that names it, so one
    /// switch says one sentence. `None` when the reply names no model, names the
    /// model that failed, or the chat never failed - which is every switch of a
    /// healthy chat.
    pub(crate) fn take_fallback_notice(
        &mut self,
        chat: &ChatId,
        reply: &Value,
        language: Language,
    ) -> Option<String> {
        let entry = self.entries.get_mut(chat)?;
        chat_fallback_notice(&mut entry.state, reply, language)
    }

    /// A model was picked by the USER: the switch that follows is theirs, so no
    /// fallback notice follows it (S4 - nothing else changes).
    pub(crate) fn note_manual_model(&mut self, chat: &ChatId) {
        if let Some(entry) = self.entries.get_mut(chat) {
            entry.state.provider_failure = None;
        }
    }

    /// The failed turn a chat is still on, as the app remembered it: the model it
    /// came from and the cause. `None` once a switch was announced or a turn
    /// worked.
    pub fn provider_failure(&self, chat: &ChatId) -> Option<&Failure> {
        self.entries
            .get(chat)
            .and_then(|entry| entry.state.provider_failure.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use gentle_core::chat::ErrorCategory;
    use gentle_core::i18n::Language;
    use gentle_core::rpc::{RpcEvent, RpcMessage, RpcResponse};
    use serde_json::json;

    use crate::input::{ChatCommand, Input, Intent};
    use crate::state::{AppState, NoticeLevel};
    use crate::{update_chats, ChatId};

    /// A chat with a child, which is what every fold below acts on.
    fn opened() -> (AppState, ChatId) {
        let chat = ChatId::fresh();
        let (state, _) = update_chats(
            AppState::default(),
            Input::Intent(Intent::OpenChat(chat.clone())),
        );
        (state, chat)
    }

    /// One assistant turn that Claude itself ended on its spent five-hour window.
    fn failed_turn() -> Vec<RpcEvent> {
        vec![
            RpcEvent::MessageStart(RpcMessage {
                role: "assistant".to_owned(),
                raw: json!({"role": "assistant", "content": []}),
            }),
            RpcEvent::MessageEnd(RpcMessage {
                role: "assistant".to_owned(),
                raw: json!({
                    "role": "assistant",
                    "content": [],
                    "provider": "anthropic",
                    "model": "claude-opus-4",
                    "stopReason": "error",
                    "errorMessage": "Claude quota exceeded - rate limit (five_hour)",
                }),
            }),
        ]
    }

    /// The reply a child answers `set_model` with: pi's own Model object.
    fn switched_to(provider: &str, id: &str) -> RpcEvent {
        RpcEvent::Response(RpcResponse {
            id: None,
            command: "set_model".to_owned(),
            outcome: Ok(json!({"id": id, "name": id, "provider": provider, "reasoning": true})),
        })
    }

    fn fold_events(state: AppState, chat: &ChatId, events: Vec<RpcEvent>) -> AppState {
        events.into_iter().fold(state, |state, event| {
            update_chats(
                state,
                Input::ChatEvent {
                    chat: chat.clone(),
                    event,
                },
            )
            .0
        })
    }

    /// The chat as it stands after one provider failure and nothing else.
    fn failed() -> (AppState, ChatId) {
        let (state, chat) = opened();
        let state = fold_events(state, &chat, failed_turn());
        (state, chat)
    }

    #[test]
    fn a_switch_after_a_failed_turn_says_from_to_and_the_cause() {
        let (state, chat) = failed();
        let state = fold_events(state, &chat, vec![switched_to("openai", "gpt-5")]);

        assert_eq!(
            state
                .notices
                .iter()
                .map(|notice| (notice.level, notice.text.as_str()))
                .collect::<Vec<_>>(),
            vec![(
                NoticeLevel::Warning,
                "anthropic/claude-opus-4 hit its usage limit; continuing on openai/gpt-5."
            )],
            "one warning names from, to and the cause"
        );
        assert_eq!(
            state.chats.provider_failure(&chat),
            None,
            "the failure the line named is consumed"
        );

        // A second switch of the same chat says nothing: one episode, one line.
        let state = fold_events(state, &chat, vec![switched_to("openai", "gpt-5-mini")]);
        assert_eq!(state.notices.len(), 1, "no second notice");
    }

    /// The same switch in the app's other language: the sentence is the app's
    /// own, so the config's language words it.
    #[test]
    fn the_notice_is_worded_in_the_language_the_app_speaks() {
        let (mut state, chat) = failed();
        state.language = Some(Language::Es);
        let state = fold_events(state, &chat, vec![switched_to("openai", "gpt-5")]);
        assert_eq!(
            state.notices.first().map(|notice| notice.text.as_str()),
            Some("anthropic/claude-opus-4 alcanzó su límite de uso; sigue en openai/gpt-5.")
        );
    }

    #[test]
    fn the_users_own_switch_after_a_failure_says_nothing() {
        let (state, chat) = failed();
        let (state, effects) = update_chats(
            state,
            Input::Intent(Intent::SelectModel {
                provider: "openai".to_owned(),
                model_id: "gpt-5".to_owned(),
            }),
        );
        assert_eq!(
            effects.chat_commands,
            vec![ChatCommand::Send {
                chat: chat.clone(),
                rpc: gentle_core::rpc::RpcCommand::SetModel {
                    provider: "openai".to_owned(),
                    model_id: "gpt-5".to_owned(),
                },
            }],
            "PRESERVE: the chip's own switch goes out exactly as it did"
        );

        let state = fold_events(state, &chat, vec![switched_to("openai", "gpt-5")]);
        assert_eq!(state.notices, Vec::new(), "the user's switch is not news");
    }

    #[test]
    fn a_switch_that_lands_on_the_model_that_failed_says_nothing() {
        let (state, chat) = failed();
        let state = fold_events(
            state,
            &chat,
            vec![switched_to("anthropic", "claude-opus-4")],
        );
        assert_eq!(
            state.notices,
            Vec::new(),
            "nothing moved, so nothing is said"
        );
        assert_eq!(
            state
                .chats
                .provider_failure(&chat)
                .map(|failure| failure.category),
            Some(ErrorCategory::Quota),
            "and the failed turn is still the one a later switch names"
        );
    }

    /// PRESERVE, verbatim (S3): a chat whose model has no chain keeps exactly
    /// today's screen - the provider's error row, no switch, no notice.
    #[test]
    fn without_a_chain_the_error_row_and_the_thread_stay_as_they_were() {
        let (state, chat) = failed();
        assert_eq!(state.notices, Vec::new(), "nothing is announced");
        assert!(
            !state.chats.is_working(&chat),
            "the turn is over, as it always was"
        );
        let thread = state
            .chats
            .state(&chat)
            .expect("the chat is open and its row is in it");
        assert_eq!(
            thread
                .items
                .iter()
                .filter_map(|item| match item {
                    gentle_core::chat::ChatItem::Text(message) => message.error.as_deref(),
                    _ => None,
                })
                .collect::<Vec<_>>(),
            vec!["Claude quota exceeded - rate limit (five_hour)"],
            "the banner is still the provider's own words"
        );
    }
}
