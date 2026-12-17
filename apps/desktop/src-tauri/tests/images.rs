//! Queued sends carry their pending images (S4), and a clean/new chat rekey
//! keeps its pending images (S5).

use std::path::Path;

use gentle_app::{ChatCommand, ChatId, Input, Intent};
use gentle_core::i18n::Language;
use gentle_core::rpc::{ImageContent, RpcCommand, RpcEvent};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::UiIntent;
use gentle_desk_lib::images::{self, Images};

const CHAT: &str = "/sessions/a.jsonl";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\none";

fn chat_id() -> ChatId {
    ChatId::of_session(CHAT)
}

fn scratch_png(dir: &Path, name: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, PNG).expect("the scratch image is writable");
    path.to_string_lossy().into_owned()
}

fn opened() -> (AppStateHolder, ChatId) {
    let holder = AppStateHolder::default();
    let chat = chat_id();
    holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
    holder.fold_input(Input::ChatOpened { chat: chat.clone() });
    (holder, chat)
}

#[test]
fn a_send_queued_while_working_keeps_its_images_until_dispatch_and_then_carries_them() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = scratch_png(dir.path(), "shot.png");
    let (holder, chat) = opened();

    holder.attach_images(std::slice::from_ref(&path));
    assert_eq!(holder.view().images.len(), 1);

    holder.fold_input(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentStart,
    });
    let (view, commands) = holder.dispatch_commands(UiIntent::SendPrompt {
        text: "mirá esto".into(),
    });

    assert!(
        commands.is_empty(),
        "the running turn keeps the child; the prompt waits in the queue: {commands:?}"
    );
    assert_eq!(
        view.images.len(),
        1,
        "the pending image is not cleared before the queued message dispatches"
    );
    assert_eq!(
        holder.images().pending(chat.as_str()).len(),
        1,
        "and the pending-images store still holds it"
    );

    let (_, released) = holder.fold_event(Input::ChatEvent {
        chat: chat.clone(),
        event: RpcEvent::AgentEnd { will_retry: None },
    });
    let send = released
        .into_iter()
        .find(|command| {
            matches!(
                command,
                ChatCommand::Send { chat: named, rpc }
                    if named == &chat && rpc.prompt_text().is_some()
            )
        })
        .expect("the queued prompt goes out when the turn ends");

    let attachments = holder.take_images(&chat);
    assert_eq!(attachments.len(), 1, "the dispatch takes the pending image");
    let merged = images::with_attachments(send, attachments);
    let ChatCommand::Send { rpc, .. } = merged else {
        panic!("a send stays a send");
    };
    assert_eq!(
        rpc,
        RpcCommand::prompt_with_images(
            format!("mirá esto\n\nAttached image: {path}"),
            vec![ImageContent {
                mime_type: "image/png".to_owned(),
                data: gentle_core::rpc::base64::encode(PNG),
            }],
        ),
        "the queued prompt carries its images through the same path as a direct send"
    );
    assert!(
        holder.images().pending(chat.as_str()).is_empty(),
        "only dispatch clears the pending-images store"
    );
}

#[test]
fn a_clean_chat_rekey_moves_its_pending_images_without_loss() {
    let dir = tempfile::tempdir().expect("a temp dir outside the worktree");
    let path = scratch_png(dir.path(), "shot.png");
    let images = Images::default();
    images.attach(Language::En, "new-1", std::slice::from_ref(&path));
    assert_eq!(images.pending("new-1").len(), 1);

    images.rekey("new-1", "session:/sessions/clean.jsonl");

    assert!(
        images.pending("new-1").is_empty(),
        "the old id keeps no orphan image"
    );
    assert_eq!(
        images.pending("session:/sessions/clean.jsonl").len(),
        1,
        "the pending image survives the rekey"
    );
}
