//! The phone's projection (phone-access S4, T2): what the three GET streams
//! carry, built from the app's FULL state.
//!
//! Every test folds real reducer inputs through [`AppStateHolder`] and reads the
//! JSON the hub would publish (`AppStateHolder::phone_snapshot`), so what is
//! asserted is the payload a phone really receives - no child, no window and no
//! socket. The point of the whole slice is the BACKGROUND chat: the desktop shows
//! one chat and the phone may open any of them.

use gentle_app::{ChatId, Input, Intent, SessionItem};
use gentle_core::rpc::config_store::{self, StoreId, StoreValue};
use gentle_core::rpc::{decode_line, Decoded, RpcEvent, UiRequest};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::{
    ChatItemView, PanelTodoMark, PhoneAgentThreadView, PhoneChatDetailView, PhoneInboxView,
    PhoneMarkView, MAX_PHONE_CHATS,
};
use gentle_desk_lib::phone::{Topic, PREVIEW_CHARS, THREAD_ITEMS};
use gentle_runtime::chat_runtime::{ChatConfigRead, StoreRead};

const FIRST: &str = "/sessions/first.jsonl";
const SECOND: &str = "/sessions/second.jsonl";

fn chat(path: &str) -> ChatId {
    ChatId::of_session(path)
}

/// A stored chat the app has open and whose child answered its open. It is idle
/// until an event says otherwise.
fn open(holder: &AppStateHolder, path: &str) -> ChatId {
    let id = chat(path);
    holder.fold_input(Input::Intent(Intent::OpenChat(id.clone())));
    holder.fold_input(Input::ChatOpened { chat: id.clone() });
    id
}

/// The stored chats the app lists: one title and one folder each, which is where
/// the phone's title and workspace label come from.
fn list(holder: &AppStateHolder) {
    holder.fold_input(Input::SessionsLoaded(vec![
        SessionItem {
            path: FIRST.to_owned(),
            title: "Seguimos con gentle-desk".to_owned(),
            cwd: "/home/me/gentle-desk".to_owned(),
            modified_ms: 1_000,
            message_count: 3,
        },
        SessionItem {
            path: SECOND.to_owned(),
            title: "Revisá la migración del perfil".to_owned(),
            cwd: "/home/me/curriculum".to_owned(),
            modified_ms: 2_000,
            message_count: 8,
        },
    ]));
}

/// One reply of a chat's own child, decoded the way the pump decodes it.
fn reply(holder: &AppStateHolder, id: &ChatId, line: &str) {
    let event = match decode_line(line) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    };
    holder.fold_input(Input::ChatEvent {
        chat: id.clone(),
        event,
    });
}

/// A user turn and a reply, so the chat's thread holds a preview line.
fn says(holder: &AppStateHolder, id: &ChatId) {
    holder.fold_input(Input::Intent(Intent::SendPrompt(
        "Corré los tests del core".to_owned(),
    )));
    holder.fold_input(Input::ChatEvent {
        chat: id.clone(),
        event: agent(true),
    });
    reply(
        holder,
        id,
        r#"{"type":"response","command":"get_state","success":true,
            "data":{"sessionId":"s","model":{"id":"claude-sonnet-5.5","name":"Claude Sonnet 5.5","provider":"anthropic"}}}"#,
    );
    holder.fold_input(Input::ChatEvent {
        chat: id.clone(),
        event: agent(false),
    });
}

fn agent(start: bool) -> RpcEvent {
    if start {
        RpcEvent::AgentStart
    } else {
        RpcEvent::AgentSettled
    }
}

/// The `setWidget` request carrying one `gentle-agents` activity frame.
fn agents(tasks: serde_json::Value, summary: serde_json::Value) -> RpcEvent {
    let lines = serde_json::json!({
        "schema": "gentle-agents.activity/v1",
        "summary": summary,
        "tasks": tasks,
    });
    let raw = serde_json::json!({
        "type": "extension_ui_request", "id": "w", "method": "setWidget",
        "widgetKey": "gentle-agents", "widgetLines": [lines.to_string()],
    });
    RpcEvent::UiRequest(UiRequest::FireAndForget {
        id: "w".to_owned(),
        method: "setWidget".to_owned(),
        raw,
    })
}

/// One agent task as the stand-in publishes it: the child's own start and end
/// times, and the step it is on.
/// One task as the child publishes it: the `lastStep` phrase is the child's own
/// status note (never a step, status-panel S12), and the step a card draws is the
/// last tool call of the thread beside it.
fn task(id: &str, status: &str, extra: serde_json::Value) -> serde_json::Value {
    let mut summary = serde_json::json!({
        "id": id,
        "agent": "gentle-ai-worker",
        "label": format!("{id} job"),
        "prompt": format!("Do the {id} thing"),
        "status": status,
        "createdAt": 1_765_000_000_000i64,
        "turns": 4,
        "toolCalls": 12,
        "lastStep": status,
    });
    let (Some(fields), Some(extra)) = (summary.as_object_mut(), extra.as_object()) else {
        panic!("a task is an object");
    };
    for (key, value) in extra {
        fields.insert(key.clone(), value.clone());
    }
    serde_json::json!({
        "summary": summary,
        "thread": {
            "version": 1,
            "dropped": 0,
            "items": [
                {"kind": "text", "text": format!("{id} reporting.")},
                {
                    "kind": "tool",
                    "name": "bash",
                    "args": "{\"command\":\"cargo test -p gentle-core\"}",
                    "output": "",
                    "running": false,
                    "isError": false,
                },
            ],
        },
    })
}

/// The inbox as the hub would publish it, parsed back into the contract's own
/// shape: the payload the PWA reads, never a view built by the test.
fn inbox(holder: &AppStateHolder) -> PhoneInboxView {
    let json = holder
        .phone_snapshot(&Topic::Inbox)
        .expect("the inbox always exists");
    serde_json::from_str(&json).expect("the inbox is the contract's shape")
}

/// One chat as the hub would publish it.
fn detail(holder: &AppStateHolder, id: &ChatId) -> Option<PhoneChatDetailView> {
    let json = holder.phone_snapshot(&Topic::Chat(id.as_str().to_owned()))?;
    Some(serde_json::from_str(&json).expect("a chat is the contract's shape"))
}

/// One agent's thread, as the hub would publish it.
fn agent_thread(holder: &AppStateHolder, id: &ChatId, agent: &str) -> Option<PhoneAgentThreadView> {
    let json = holder.phone_snapshot(&Topic::Agent {
        chat: id.as_str().to_owned(),
        agent: agent.to_owned(),
    })?;
    Some(serde_json::from_str(&json).expect("an agent thread is the contract's shape"))
}

#[test]
fn a_background_chat_is_projected_whole_while_the_desktop_is_on_another() {
    // Two chats the app has open; the SECOND is the one on screen, and both have
    // answered their own child.
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);
    // Each chat says something while IT is the one on screen: a prompt goes to
    // the foreground chat, which is the app's own rule.
    says(&holder, &first);
    let second = open(&holder, SECOND);
    says(&holder, &second);

    // The desktop moved on: the first chat is in the background from here.
    holder.fold_input(Input::Intent(Intent::OpenChat(first.clone())));
    holder.fold_input(Input::Intent(Intent::OpenChat(second.clone())));
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: agents(
            serde_json::json!([task(
                "h1",
                "running",
                serde_json::json!({"startedAt": 1_765_000_000_000i64})
            )]),
            serde_json::json!({"running": 1, "queued": 0, "waiting": 0, "finished": 0}),
        ),
    });

    // The view the window draws carries the foreground chat's rows only.
    let view = holder.view();
    assert_eq!(view.foreground_chat.as_deref(), Some(second.as_str()));

    // The phone's projection of the BACKGROUND chat is whole: its own thread,
    // its own model, its own agents, its own workspace label.
    let first_view = detail(&holder, &first).expect("the background chat is served");
    assert!(
        !first_view.items.is_empty(),
        "the background chat's thread travels"
    );
    assert!(
        first_view
            .items
            .iter()
            .any(|item| matches!(item, ChatItemView::Message(message) if message.text == "Corré los tests del core")),
        "the prompt the user sent to the background chat is there"
    );
    assert_eq!(
        first_view.chat.model.as_deref(),
        Some("Claude Sonnet 5.5"),
        "each chat carries the model ITS child reported"
    );
    assert_eq!(first_view.chat.title, "Seguimos con gentle-desk");
    assert_eq!(
        first_view.chat.workspace.as_deref(),
        Some("gentle-desk"),
        "the workspace label the desktop draws, and never its path"
    );
    assert!(!first_view.chat.foreground);
    assert_eq!(first_view.agents.total, 1);
    assert_eq!(first_view.agents.rows[0].id, "h1");
    assert!(
        first_view.agents.rows[0].last_step.is_some(),
        "the agent's own step is carried"
    );

    // The chat on screen is served as such, and the two never mix.
    let second_view = detail(&holder, &second).expect("the foreground chat is served");
    assert!(second_view.chat.foreground);
    assert_eq!(second_view.agents.total, 0);
}

#[test]
fn the_inbox_lists_every_open_chat_and_its_mark_follows_the_desktops_rule() {
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);
    let second = open(&holder, SECOND);

    // The second chat runs a turn; the first one is idle and in the background.
    holder.fold_input(Input::ChatEvent {
        chat: second.clone(),
        event: agent(true),
    });

    let listed = inbox(&holder);
    assert_eq!(listed.chats.len(), 2, "every open chat is listed");
    assert_eq!(listed.total, 2);
    let mark = |id: &ChatId| {
        listed
            .chats
            .iter()
            .find(|row| row.id == id.as_str())
            .map(|row| row.mark)
            .expect("every open chat has a row")
    };
    assert_eq!(mark(&second), PhoneMarkView::Working);
    assert_eq!(mark(&first), PhoneMarkView::Idle);
    assert!(listed.chats.iter().any(|row| row.foreground));

    // The desktop's own rule for the same state: a working chat is Working, and
    // an idle one has no badge at all.
    let view = holder.view();
    assert!(view
        .activity
        .iter()
        .any(|row| row.chat_id == second.as_str() && row.activity == mark_of("Working")));
    assert!(
        !view
            .activity
            .iter()
            .any(|row| row.chat_id == first.as_str()),
        "the desktop draws no badge for an idle chat, and the phone draws Idle"
    );

    // A finished background turn is the inbox's "Respuesta nueva".
    holder.fold_input(Input::Intent(Intent::OpenChat(first.clone())));
    holder.fold_input(Input::ChatEvent {
        chat: second.clone(),
        event: agent(false),
    });
    assert_eq!(
        inbox(&holder)
            .chats
            .iter()
            .find(|row| row.id == second.as_str())
            .expect("still open")
            .mark,
        PhoneMarkView::NewReply
    );
}

/// The desktop's mark for one activity, read through the contract's own names:
/// the phone's `PhoneMarkView` must be the same meaning, so this test states the
/// mapping the same way the window's badge list does.
fn mark_of(mark: &str) -> gentle_desk_lib::contract::ChatActivityMark {
    match mark {
        "Working" => gentle_desk_lib::contract::ChatActivityMark::Working,
        other => panic!("the fixture names an unknown mark: {other}"),
    }
}

#[test]
fn a_pending_question_is_what_the_inbox_says_and_the_chat_carries_it_whole() {
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);
    // A background chat's question: the app queues it for that chat, and the
    // phone has to be able to answer it in phase 2 (S6).
    holder.fold_input(Input::Intent(Intent::OpenChat(chat(SECOND))));
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: RpcEvent::UiRequest(UiRequest::Confirm {
            id: "q1".to_owned(),
            title: "¿Marco Sí o No en QA Tester RU?".to_owned(),
            message: "¿Sigo?".to_owned(),
            timeout: None,
        }),
    });

    let chat_view = detail(&holder, &first).expect("the chat is served");
    let dialog = chat_view.dialog.expect("the question travels");
    assert_eq!(dialog_id(&dialog), "q1");
    let row = inbox(&holder)
        .chats
        .iter()
        .find(|row| row.id == first.as_str())
        .expect("the chat is listed")
        .clone();
    assert_eq!(row.mark, PhoneMarkView::NeedsAttention);
    assert_eq!(
        row.preview.as_deref(),
        Some("¿Sigo?"),
        "the card says what the question says, in the question's own words"
    );
}

fn dialog_id(dialog: &gentle_desk_lib::contract::DialogView) -> &str {
    match dialog {
        gentle_desk_lib::contract::DialogView::Confirm { id, .. }
        | gentle_desk_lib::contract::DialogView::Select { id, .. }
        | gentle_desk_lib::contract::DialogView::Input { id, .. }
        | gentle_desk_lib::contract::DialogView::Editor { id, .. } => id,
    }
}

#[test]
fn an_unknown_chat_or_agent_is_no_topic_at_all() {
    let holder = AppStateHolder::default();
    let first = open(&holder, FIRST);

    assert!(detail(&holder, &chat("/sessions/never-opened.jsonl")).is_none());
    assert!(agent_thread(&holder, &first, "no-such-agent").is_none());
    assert!(
        detail(&holder, &first).is_some(),
        "the chat the app holds is served, so the 404 above is about the id"
    );
}

#[test]
fn a_chats_preview_is_one_bounded_line_of_what_it_last_did() {
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);

    // No thread yet: nothing is claimed.
    assert!(inbox(&holder).chats[0].preview.is_none());

    // A reply line is the preview once the chat has said something.
    says(&holder, &first);
    let preview = inbox(&holder).chats[0]
        .preview
        .clone()
        .expect("a chat that answered has a line");
    assert!(
        preview.chars().count() <= PREVIEW_CHARS,
        "the preview is bounded"
    );

    // A tool call is the last REAL step, and it reads `tool · subject`.
    let long = "cargo test -p gentle-core ".to_owned() + &"x".repeat(400);
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: RpcEvent::ToolExecutionStart {
            tool_call_id: "c1".to_owned(),
            tool_name: "bash".to_owned(),
            args: Some(serde_json::json!({"command": long})),
        },
    });
    let preview = inbox(&holder).chats[0]
        .preview
        .clone()
        .expect("a chat running a step has a line");
    assert!(
        preview.starts_with("bash · cargo test -p gentle-core"),
        "{preview}"
    );
    assert!(
        preview.chars().count() <= PREVIEW_CHARS,
        "a long command is cut to the bound, not carried whole"
    );
}

#[test]
fn the_thread_window_is_bounded_and_keeps_the_newest_rows_last() {
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);
    // More user turns than the window carries.
    for index in 0..(THREAD_ITEMS + 5) {
        holder.fold_input(Input::Intent(Intent::SendPrompt(format!("turn {index}"))));
    }

    let detail = detail(&holder, &first).expect("the chat is served");
    assert_eq!(detail.items.len(), THREAD_ITEMS, "the window is bounded");
    assert_eq!(
        detail.dropped, 5,
        "the rows the window left out are counted, not silently lost"
    );
    let last = detail.items.last().expect("the newest row is last");
    assert!(
        matches!(last, ChatItemView::Message(message) if message.text == format!("turn {}", THREAD_ITEMS + 4)),
        "the NEWEST row is the last one, as a thread reads"
    );
}

#[test]
fn an_agents_thread_carries_the_panels_own_items_and_the_chats_own_id() {
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: agents(
            serde_json::json!([task(
                "h1",
                "running",
                serde_json::json!({"startedAt": 1_765_000_000_000i64})
            )]),
            serde_json::json!({"running": 1, "queued": 0, "waiting": 0, "finished": 0}),
        ),
    });

    let thread = agent_thread(&holder, &first, "h1").expect("the agent is served");
    assert_eq!(thread.chat_id, first.as_str());
    assert_eq!(thread.thread.id, "h1");
    assert_eq!(thread.thread.agent, "gentle-ai-worker");
    assert!(
        !thread.thread.items.is_empty(),
        "the panel's own thread slice travels"
    );
    // The clock is the child's own: the phone never invents one.
    let card = &detail(&holder, &first).expect("the chat").agents.rows[0];
    assert_eq!(card.started_at, Some(1_765_000_000_000.0));
    assert_eq!(card.ended_at, None, "a running agent has not ended");

    // Screen D's header writes the SAME meta as the card (phone-access S5): the
    // agent's own row and the child's clock travel in the thread snapshot too, so
    // the header never derives a second line of its own.
    assert_eq!(
        thread.agent, *card,
        "the thread carries the agents screen's own card"
    );
    assert_eq!(thread.agent.turns, 4);
    assert_eq!(thread.agent.tool_calls, 12);
    assert_eq!(thread.agent.started_at, Some(1_765_000_000_000.0));
    assert_eq!(
        thread.agent.ended_at, None,
        "a running agent's own clock has not ended"
    );
}

#[test]
fn the_inbox_is_bounded_even_with_more_chats_than_it_carries() {
    let holder = AppStateHolder::default();
    for index in 0..(MAX_PHONE_CHATS + 2) {
        open(&holder, &format!("/sessions/{index}.jsonl"));
    }

    let inbox = inbox(&holder);
    assert_eq!(inbox.chats.len(), MAX_PHONE_CHATS);
    assert_eq!(inbox.total as usize, MAX_PHONE_CHATS + 2);
}

#[test]
fn the_chat_says_how_many_questions_wait_behind_the_first() {
    // Artboard 03-pwa-actions (G, L12: «Pregunta 1 de 2»): the chat screen draws
    // ONE question at a time, so a snapshot that carried only the first could never
    // say another waits. The count is the chat's own (`pending_dialogs`), and the
    // question is the first of them.
    let holder = AppStateHolder::default();
    let first = open(&holder, FIRST);

    let empty = detail(&holder, &first).expect("the chat is served");
    assert_eq!(empty.dialogs, 0, "no question waits");
    assert!(empty.dialog.is_none());

    let ask = |id: &str| {
        holder.fold_input(Input::ChatEvent {
            chat: first.clone(),
            event: RpcEvent::UiRequest(UiRequest::Confirm {
                id: id.to_owned(),
                title: format!("¿Sigo con {id}?"),
                message: String::new(),
                timeout: None,
            }),
        })
    };
    ask("q1");
    let one = detail(&holder, &first).expect("the chat is served");
    assert_eq!(one.dialogs, 1, "one question waits");
    assert_eq!(
        dialog_id(one.dialog.as_ref().expect("the question travels")),
        "q1"
    );

    ask("q2");
    let two = detail(&holder, &first).expect("the chat is served");
    assert_eq!(two.dialogs, 2, "the second one waits behind the first");
    assert_eq!(
        dialog_id(two.dialog.as_ref().expect("the first is still the one")),
        "q1",
        "the snapshot still carries the FIRST question, and its count says another waits"
    );
}

/// One chat snapshot as the raw JSON value the phone receives, so a new contract
/// field can be pinned by name before its typed accessor exists.
fn detail_json(holder: &AppStateHolder, id: &ChatId) -> serde_json::Value {
    let json = holder
        .phone_snapshot(&Topic::Chat(id.as_str().to_owned()))
        .expect("an open chat is a topic");
    serde_json::from_str(&json).expect("a chat snapshot is JSON")
}

#[test]
fn rows_loaded_follows_the_history_answer_not_the_opening_mark() {
    // S6 (phone-loading-thumbs): the first snapshot of an opening chat arrives
    // with no rows, and the Opening mark may already be gone (a `ChatOpened`
    // confirmation, a `get_state` reply) while the history is still on its way.
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);

    let opening = detail_json(&holder, &first);
    assert_eq!(
        opening["items"].as_array().map(Vec::len),
        Some(0),
        "the opening snapshot carries no rows"
    );
    assert_eq!(
        opening["rows_loaded"],
        serde_json::json!(false),
        "opening a stored chat has not loaded its rows yet"
    );
    assert_ne!(
        opening["chat"]["mark"],
        serde_json::json!("Opening"),
        "the mark alone cannot tell an opening chat from a loaded one"
    );

    // The child's empty `get_messages` answer is still an answer: rows loaded,
    // zero rows, so the phone draws the honest empty text and not the spinner.
    reply(
        &holder,
        &first,
        r#"{"type":"response","command":"get_messages","success":true,"data":{"messages":[]}}"#,
    );
    let empty = detail_json(&holder, &first);
    assert_eq!(empty["rows_loaded"], serde_json::json!(true));
    assert_eq!(empty["items"].as_array().map(Vec::len), Some(0));

    // A chat whose history brought rows is loaded too.
    let second = open(&holder, SECOND);
    reply(
        &holder,
        &second,
        r#"{"type":"response","command":"get_messages","success":true,"data":{"messages":[{"role":"user","content":[{"type":"text","text":"hola"}]}]}}"#,
    );
    let with_rows = detail_json(&holder, &second);
    assert_eq!(with_rows["rows_loaded"], serde_json::json!(true));
    assert!(
        !with_rows["items"]
            .as_array()
            .expect("items is an array")
            .is_empty(),
        "the history's row travels in the snapshot"
    );
}

#[test]
fn a_new_chat_and_an_ended_chat_do_not_stay_loading_forever() {
    let holder = AppStateHolder::default();
    holder.fold_input(Input::Intent(Intent::OpenNewChat));
    let fresh_text = holder
        .view()
        .foreground_chat
        .expect("the new chat is the foreground chat");
    let fresh = ChatId::of_text(&fresh_text).expect("the foreground id is a chat id");
    let opening = detail_json(&holder, &fresh);
    assert_eq!(
        opening["rows_loaded"],
        serde_json::json!(false),
        "a new chat whose child is still opening shows the loading screen"
    );

    holder.fold_input(Input::ChatOpened {
        chat: fresh.clone(),
    });
    let ready = detail_json(&holder, &fresh);
    assert_eq!(
        ready["rows_loaded"],
        serde_json::json!(true),
        "a new chat has no stored history to wait for"
    );
    assert_eq!(ready["items"].as_array().map(Vec::len), Some(0));

    // A stored chat whose child died before answering history is not left
    // waiting for an answer that can never arrive.
    let stored = open(&holder, FIRST);
    assert_eq!(
        detail_json(&holder, &stored)["rows_loaded"],
        serde_json::json!(false)
    );
    holder.fold_input(Input::ChatClosed {
        chat: stored.clone(),
        expected: false,
    });
    assert_eq!(
        detail_json(&holder, &stored)["rows_loaded"],
        serde_json::json!(true),
        "an ended chat will receive no history answer"
    );
}

/// One desk-rpc response the child pushes as a `setWidget` frame.
fn desktop_answer(request_id: &str, data: serde_json::Value) -> RpcEvent {
    let payload = serde_json::json!({
        "schema": "gentle-shell.desktop-rpc/v1", "kind": "response",
        "requestId": request_id, "ok": true,
        "data": data,
    });
    let request = serde_json::json!({
        "type": "extension_ui_request", "id": "ui-1", "method": "setWidget",
        "widgetKey": "gentle-desktop-rpc",
        "widgetLines": [payload.to_string()],
    });
    match decode_line(&request.to_string()) {
        Decoded::Event(event) => event,
        Decoded::Unknown(raw) => panic!("not an event: {raw}"),
    }
}

/// The `setWidget` frame pi pushes for one desk panel snapshot: the child's
/// Tareas section travels inside its own desktop-rpc response.
fn panel_widget(todo: serde_json::Value) -> RpcEvent {
    desktop_answer(
        "desk-panel-get_snapshot-1",
        serde_json::json!({ "todo": todo }),
    )
}

#[test]
fn a_chats_todo_is_projected_like_the_desktop_with_every_mark_and_note() {
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);

    let before = detail(&holder, &first).expect("the chat is served");
    assert!(
        before.todo.is_none(),
        "a child that answered no todo carries none"
    );
    assert!(holder.view().panel.todo.is_none());

    let todo = serde_json::json!({
        "items": [
            {"id": 1, "title": "Read it", "state": "done", "note": null},
            {"id": 2, "title": "Wire it", "state": "in_progress", "note": "the channel"},
            {"id": 3, "title": "Review it", "state": "blocked", "note": "waiting on QA"},
            {"id": 4, "title": "Ship it", "state": "pending", "note": null},
            {"id": 5, "title": "Old one", "state": "dropped", "note": null},
            {"id": 6, "title": "Mystery", "state": "future-state", "note": "still shown"}
        ],
        "progress": {"done": 1, "total": 6, "open": 4},
        "current": "Wire it",
        "truncated": true
    });
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: panel_widget(todo),
    });

    let desktop = holder
        .view()
        .panel
        .todo
        .clone()
        .expect("the desktop panel carries the todo");
    let phone = detail(&holder, &first)
        .expect("the chat is served")
        .todo
        .expect("the phone carries the todo");
    assert_eq!(
        phone, desktop,
        "the phone carries the desktop's own todo projection"
    );
    assert_eq!(phone.done, 1);
    assert_eq!(phone.total, 6);
    assert_eq!(phone.open, 4);
    assert_eq!(phone.current.as_deref(), Some("Wire it"));
    assert!(phone.truncated);
    let marks: Vec<_> = phone.items.iter().map(|item| item.mark).collect();
    assert_eq!(
        marks,
        vec![
            PanelTodoMark::Done,
            PanelTodoMark::InProgress,
            PanelTodoMark::Blocked,
            PanelTodoMark::Pending,
            PanelTodoMark::Dropped,
            PanelTodoMark::Other,
        ]
    );
    assert_eq!(phone.items[0].id, 1.0);
    assert_eq!(phone.items[0].title, "Read it");
    assert_eq!(phone.items[0].note, None);
    assert_eq!(phone.items[1].note.as_deref(), Some("the channel"));
    assert_eq!(phone.items[2].note.as_deref(), Some("waiting on QA"));
    assert_eq!(phone.items[5].note.as_deref(), Some("still shown"));
}

#[test]
fn a_todo_with_no_items_travels_as_an_empty_list_not_absent() {
    let holder = AppStateHolder::default();
    let first = open(&holder, FIRST);
    let empty = serde_json::json!({
        "items": [],
        "progress": {"done": 0, "total": 0, "open": 0},
        "current": null,
        "truncated": false
    });
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: panel_widget(empty),
    });

    let todo = detail(&holder, &first)
        .expect("the chat is served")
        .todo
        .expect("the child answered a todo");
    assert!(todo.items.is_empty());
    assert_eq!(todo.done, 0);
    assert_eq!(todo.total, 0);
    assert_eq!(todo.open, 0);
    assert_eq!(todo.current, None);
    assert!(!todo.truncated);
}

#[test]
fn the_todo_updates_live_as_the_child_folds_snapshots_and_stays_on_its_chat() {
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);
    let second = open(&holder, SECOND);

    let first_snapshot = serde_json::json!({
        "items": [
            {"id": 1, "title": "Read it", "state": "done", "note": null},
            {"id": 2, "title": "Wire it", "state": "in_progress", "note": "the channel"}
        ],
        "progress": {"done": 1, "total": 2, "open": 1},
        "current": "Wire it",
        "truncated": false
    });
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: panel_widget(first_snapshot),
    });
    let updated = detail(&holder, &first).expect("the first chat is served");
    let todo = updated.todo.expect("the first chat carries its todo");
    assert_eq!(todo.done, 1);
    assert_eq!(todo.total, 2);
    assert_eq!(todo.current.as_deref(), Some("Wire it"));
    assert!(
        detail(&holder, &second)
            .expect("the second chat is served")
            .todo
            .is_none(),
        "another chat never receives the first chat's todo"
    );
    assert!(
        holder.view().panel.todo.is_none(),
        "the foreground chat's own panel is still the second chat's"
    );

    let next_snapshot = serde_json::json!({
        "items": [
            {"id": 1, "title": "Read it", "state": "done", "note": null},
            {"id": 2, "title": "Wire it", "state": "done", "note": null}
        ],
        "progress": {"done": 2, "total": 2, "open": 0},
        "current": null,
        "truncated": false
    });
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: panel_widget(next_snapshot),
    });
    let updated = detail(&holder, &first).expect("the first chat is served");
    let todo = updated.todo.expect("the first chat still carries its todo");
    assert_eq!(todo.done, 2, "the folded snapshot replaces the old counts");
    assert_eq!(todo.total, 2);
    assert_eq!(todo.open, 0);
    assert_eq!(todo.current, None);
    assert_eq!(todo.items[1].mark, PanelTodoMark::Done);
    assert!(detail(&holder, &second)
        .expect("the second chat is served")
        .todo
        .is_none());

    holder.fold_input(Input::Intent(Intent::OpenChat(first.clone())));
    assert_eq!(
        holder.view().panel.todo,
        detail(&holder, &first)
            .expect("the first chat is served")
            .todo,
        "the desktop panel and the phone snapshot still agree after the update"
    );
}

#[test]
fn a_chats_changes_jobs_and_review_are_its_own_and_match_the_desktop() {
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);
    let second = open(&holder, SECOND);

    // The second (foreground) child has answered nothing: all three are absent.
    let empty = detail_json(&holder, &second);
    assert!(
        empty.get("changes").is_none(),
        "no changes answer, no changes field: {empty}"
    );
    assert!(
        empty.get("jobs").is_none(),
        "no jobs answer, no jobs field: {empty}"
    );
    assert!(
        empty.get("review").is_none(),
        "no review answer, no review field: {empty}"
    );

    // The first (background) child answers changes, jobs, the live review status
    // and the review mode, plus the answer of its last review-mode change.
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: desktop_answer(
            "desk-panel-get_changes-1",
            serde_json::json!({
                "roots": [{"id": "root-1", "label": "gentle-desk"}],
                "files": [
                    {"root": "root-1", "path": "crates/a.rs", "status": "modified", "added": 12, "deleted": 3},
                    {"root": "root-1", "path": "docs/b.md", "status": "deleted", "added": 0, "deleted": 41}
                ],
                "truncated": false,
                "countsPending": true,
            }),
        ),
    });
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: desktop_answer(
            "desk-panel-list_jobs-1",
            serde_json::json!({
                "jobs": [
                    {"id": "job-1", "label": "cargo test", "status": "running", "startedAt": 1765000000000i64},
                    {"id": "job-2", "label": "vite build", "status": "failed", "startedAt": 1765000000001i64, "endedAt": 1765000001000i64, "exitCode": 1}
                ],
            }),
        ),
    });
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: desktop_answer(
            "desk-panel-get_snapshot-1",
            serde_json::json!({
                "review": {"state": "ready", "label": "Not reviewed yet", "scope": "Candidate scope unavailable"}
            }),
        ),
    });
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: desktop_answer(
            "desk-panel-get_review_mode-1",
            serde_json::json!({
                "effective": "enabled",
                "source": "clone",
                "scopes": {"global": "unset", "clone": "enabled"}
            }),
        ),
    });
    holder.fold_input(Input::ChatEvent {
        chat: first.clone(),
        event: desktop_answer(
            "desk-review-set-1",
            serde_json::json!({
                "status": "confirmation_required",
                "enabled": true,
                "scope": "clone",
                "confirmation": {
                    "title": "Turn on review?",
                    "message": "Writes the clone setting.",
                    "token": "tok-secret"
                }
            }),
        ),
    });

    let json = detail_json(&holder, &first);
    assert_eq!(json["changes"]["count"], 2);
    assert_eq!(json["changes"]["added"], 12);
    assert_eq!(json["changes"]["deleted"], 44);
    assert_eq!(json["changes"]["truncated"], false);
    assert_eq!(json["changes"]["counts_pending"], true);
    assert_eq!(json["changes"]["roots"][0]["label"], "gentle-desk");
    assert_eq!(json["changes"]["files"][0]["path"], "crates/a.rs");
    assert_eq!(json["changes"]["files"][0]["mark"], "modified");
    assert_eq!(json["changes"]["files"][0]["added"], 12);
    assert_eq!(json["changes"]["files"][1]["mark"], "deleted");

    assert_eq!(json["jobs"]["jobs"][0]["id"], "job-1");
    assert_eq!(json["jobs"]["jobs"][0]["label"], "cargo test");
    assert_eq!(json["jobs"]["jobs"][0]["status"], "running");
    assert_eq!(json["jobs"]["jobs"][0]["started_at"], 1765000000000.0);
    assert!(json["jobs"]["jobs"][0]["ended_at"].is_null());
    assert!(json["jobs"]["jobs"][0]["exit_code"].is_null());
    assert_eq!(json["jobs"]["jobs"][1]["id"], "job-2");
    assert_eq!(json["jobs"]["jobs"][1]["ended_at"], 1765000001000.0);
    assert_eq!(json["jobs"]["jobs"][1]["exit_code"], 1.0);

    assert_eq!(json["review"]["effective"], "enabled");
    assert_eq!(json["review"]["source"], "clone");
    assert_eq!(json["review"]["global"], "unset");
    assert_eq!(json["review"]["clone"], "enabled");
    assert_eq!(json["review"]["state"], "ready");
    assert_eq!(json["review"]["label"], "Not reviewed yet");
    assert_eq!(json["review"]["scope"], "Candidate scope unavailable");
    assert_eq!(json["review"]["change"]["status"], "confirmation-required");
    assert_eq!(json["review"]["change"]["enabled"], true);
    assert_eq!(json["review"]["change"]["scope"], "clone");
    assert_eq!(json["review"]["change"]["title"], "Turn on review?");
    assert_eq!(
        json["review"]["change"]["message"],
        "Writes the clone setting."
    );
    assert!(
        json["review"]["change"].get("token").is_none(),
        "the confirmation token never leaves Rust"
    );

    // The other chat is still empty: the panel never leaks from the background.
    let other = detail_json(&holder, &second);
    assert!(other.get("changes").is_none());
    assert!(other.get("jobs").is_none());
    assert!(other.get("review").is_none());

    // Switch the window to the first chat: the desktop panel is the very same
    // projection the phone carries.
    holder.fold_input(Input::Intent(Intent::OpenChat(first.clone())));
    let desktop = holder.view().panel;
    assert_eq!(
        json["changes"],
        serde_json::to_value(&desktop.changes).expect("changes serialize")
    );
    assert_eq!(
        json["jobs"],
        serde_json::to_value(&desktop.jobs).expect("jobs serialize")
    );
    assert_eq!(
        json["review"],
        serde_json::to_value(&desktop.review).expect("review serialize")
    );
    let first_view = detail(&holder, &first).expect("the first chat is served");
    assert_eq!(first_view.changes, desktop.changes);
    assert_eq!(first_view.jobs, desktop.jobs);
    assert_eq!(first_view.review, desktop.review);
    let second_view = detail(&holder, &second).expect("the second chat is served");
    assert!(second_view.changes.is_none(), "absent changes read as none");
    assert!(second_view.jobs.is_none(), "absent jobs read as none");
    assert!(second_view.review.is_none(), "absent review reads as none");

    // A payload written before these fields existed still deserializes whole,
    // with all three read as none (the PWA's older snapshots keep working).
    let mut legacy = json.clone();
    let object = legacy.as_object_mut().expect("a snapshot is an object");
    object.remove("changes");
    object.remove("jobs");
    object.remove("review");
    let legacy: PhoneChatDetailView =
        serde_json::from_value(legacy).expect("an older snapshot is still a whole chat detail");
    assert!(legacy.changes.is_none());
    assert!(legacy.jobs.is_none());
    assert!(legacy.review.is_none());
}

#[test]
fn a_chat_carries_its_own_profile_and_another_chat_carries_none() {
    let holder = AppStateHolder::default();
    list(&holder);
    let first = open(&holder, FIRST);
    let second = open(&holder, SECOND);
    let document = serde_json::json!({
        "kind": "gentle-pi.agent_model_profiles",
        "version": 1,
        "active": "team",
        "profiles": {"team": {"orchestrator": {"model": "p/m"}}}
    });
    let parsed = config_store::parse_store_value(StoreId::Profiles, &document)
        .expect("a documented profiles document");
    let StoreValue::Profiles(document) = parsed else {
        panic!("the profiles store answered a profiles document");
    };
    let read = ChatConfigRead {
        profiles: StoreRead::Read(document),
        ..ChatConfigRead::unasked()
    };
    holder
        .note_chat_profile(&first, &read)
        .expect("an open chat's read is noted");

    let projected = detail_json(&holder, &first);
    assert_eq!(projected["profile"]["default_profile"], "team");
    assert_eq!(projected["profile"]["profiles"][0]["name"], "team");
    assert!(
        projected["profile"].get("apply_confirmation").is_some(),
        "the profile view carries the apply state fields"
    );
    assert!(
        detail_json(&holder, &second).get("profile").is_none(),
        "another chat's profile is never carried"
    );

    // The desktop window is on the second chat, so the first chat's profile is
    // still not what the window draws; switching to it carries its own.
    assert!(holder.view().chat_profile.is_none());
    holder.fold_input(Input::Intent(Intent::OpenChat(first.clone())));
    assert_eq!(
        holder.view().chat_profile.map(|view| view.chat_id),
        Some(first.as_str().to_owned())
    );
}
