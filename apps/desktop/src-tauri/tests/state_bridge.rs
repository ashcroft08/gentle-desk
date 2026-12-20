//! Windowless tests of the state bridge: the intents of the contract go
//! through the same pure reducer in `gentle-app`, and what comes back is the
//! slice the contract pushes to the web side. No Tauri app, no child process:
//! the holder is a `Mutex<AppState>` the reducer folds into.
//!
//! The reducer is ODD-source-of-truth: nothing here re-implements what
//! `Input` does; the tests seed state through the reducer's public inputs.

use gentle_app::{ChatId, Input, Intent};
use gentle_desk_lib::bridge::AppStateHolder;
use gentle_desk_lib::contract::{
    AuthView, ContextUsageView, EditorPrefsView, FontSizeView, FontView, InstallView,
    ListStatusView, ModelChipView, ModelListStatusView, NoticeLevel, NotificationsMode, PanelView,
    PanelWidthsView, PhoneView, ShellView, TerminalPrefsView, ThemeView, UiIntent, UpdatesView,
    UsageView, ViewState, WelcomeView,
};

#[test]
fn new_chat_clears_the_foreground_chat() {
    let holder = AppStateHolder::default();
    // Seed through the reducer: a later slice emits OpenChat from the sidebar.
    holder.fold_input(Input::Intent(Intent::OpenChat(ChatId::fresh())));
    let before = holder.view();
    assert!(before.foreground_chat.is_some());

    let after = holder.dispatch(UiIntent::NewChat);

    assert_ne!(after, before);
    assert_eq!(after.foreground_chat, None);
    // The command returns exactly the slice the state-changed event carries.
    assert_eq!(holder.view(), after);
}

#[test]
fn dismiss_notice_removes_only_that_notice() {
    let holder = AppStateHolder::default();
    // Two deaths, two notices: each unexpected close leaves one notice (S3).
    holder.fold_input(Input::ChatClosed {
        chat: ChatId::of_session("first.json"),
        expected: false,
    });
    holder.fold_input(Input::ChatClosed {
        chat: ChatId::of_session("second.json"),
        expected: false,
    });

    let before = holder.view();
    assert_eq!(before.notices.len(), 2);
    let dismissed = before.notices[0].clone();
    let other = before.notices[1].clone();
    // The death notice is an error, and the level enum matches the app's kinds.
    assert_eq!(dismissed.level, NoticeLevel::Error);

    let after = holder.dispatch(UiIntent::DismissNotice { id: dismissed.id });

    assert_eq!(after.notices, vec![other], "only the dismissed notice goes");
}

#[test]
fn blank_send_prompt_is_rejected_and_leaves_the_view_unchanged() {
    let holder = AppStateHolder::default();
    let before = holder.view();

    let after = holder.dispatch(UiIntent::SendPrompt {
        text: "   ".to_owned(),
    });

    assert_eq!(after, before, "a blank prompt folds to no change");
}

#[test]
fn the_view_state_slice_has_no_invented_fields() {
    // The contract pushes exactly the fields the slice defines; the compiler
    // fixes the shape, so this check pins the default: an empty holder has no
    // foreground chat, no notices and no chat to show activity for.
    let holder = AppStateHolder::default();
    assert_eq!(
        holder.view(),
        ViewState {
            // A run that chose no theme follows the reader's own setting.
            theme: ThemeView::System,
            // Nor a font: the whole window is drawn in the system family
            // (typography S4) at the size it always had.
            font: FontView::System,
            font_size: FontSizeView::S100,
            // The resizable panels open at their defaults (panel-resize).
            panel_widths: PanelWidthsView::default(),
            // No language was chosen yet, so the web side starts from the
            // system's own locale.
            language: None,
            // Nothing was turned off, so a chat that needs the user says so
            // while the window is not in front (notifications S4).
            notifications: NotificationsMode::WhenUnfocused,
            terminal_prefs: TerminalPrefsView::default(),
            editor_prefs: EditorPrefsView::default(),
            // The phone's access is off, nothing listens and nothing was read:
            // the state of a run that never turned the switch on (phone-access
            // S2, T1b).
            phone: PhoneView::default(),
            // Nothing looked for the launcher, so none is claimed missing.
            shell: ShellView {
                launcher_found: true,
                install: InstallView::Idle,
            },
            foreground_chat: None,
            // No chat is open, so no chat is still fresh either.
            foreground_fresh: false,
            // No chat is open, so no header title is drawn either.
            foreground_title: None,
            // And no chat means no folder for the composer's chip.
            foreground_folder: None,
            // Nor a branch for the chip beside it (design/composer-dock S2, R3).
            foreground_branch: None,
            list_status: ListStatusView::Loading { done: 0, total: 0 },
            sessions_revision: 0,
            total_sessions: 0,
            // No chat was started, so the Updates pane's gate is free (S4).
            open_chats: 0,
            // No chat is open, so the transcript holds no row either.
            items: Vec::new(),
            // And no row was read from a session file: nothing is provisional.
            transcript_provisional: false,
            // No chat is open, so there is no session to index and no history
            // window on a thread nobody is drawing (thread-navigation T1).
            user_index: None,
            thread_window: None,
            notices: Vec::new(),
            // No chat is open, so no extension is waiting for an answer.
            dialog: None,
            // No chat is open, so there is no helpers panel and nothing to
            // select in one.
            helpers: None,
            selected_helper: None,
            // No helper is selected, so no thread is open either.
            helper_thread: None,
            activity: Vec::new(),
            // Nothing was dropped, so the chat holds no image and nothing was
            // refused.
            images: Vec::new(),
            images_notice: None,
            // No prompt waits above the composer with no chat open.
            queued_prompts: Vec::new(),
            // No child has answered anything yet, so the chip starts unknown.
            model_chip: ModelChipView {
                status: ModelListStatusView::Unknown,
                models: Vec::new(),
                current: None,
                thinking_level: None,
                thinking_levels: Vec::new(),
            },
            // No chat has answered a statistics ask, so the context chip has no
            // reading at all - every field null, never a zero (0.1.12, S5).
            context_usage: ContextUsageView::default(),
            // No file was read and no check ran before the pane asked, so both
            // panes start unknown and the next chats start on gentle-pi's own
            // default mode (0.1.12).
            // No chat has asked for its own profile yet, and no read of one
            // answered, so the Profile tab has nothing of its own to draw
            // (profiles-editor T2b-2).
            chat_profile: None,
            // Nor has any chat answered for its session mode, so there is no
            // mode label to draw (design/composer-dock T3b).
            session_mode: None,
            // No child answered for the status panel yet, so its four tabs are
            // all absent (status-panel S4-S8).
            panel: PanelView::default(),
            // Nor did any child say anything about voice, so the composer has no
            // status to draw (voice-dictation S2).
            voice: None,
            auth: AuthView::default(),
            updates: UpdatesView::default(),
            // No update action ran in-app yet (gentle-shell-only T3).
            update_run: None,
            // Nothing asked the shell's usage sources anything yet, so the
            // Usage pane has no reading and draws its quiet line.
            usage: UsageView::default(),
            config_notice: None,
            // The shell-owned line a refused workspace action sets: nothing was
            // refused here, so it carries nothing.
            workspace_notice: None,
            // The same kind of line for a refused session action (T2's rename):
            // nothing was refused here either.
            sessions_notice: None,
            // A holder that never ran the what's-new step of a run pushed no
            // notes, so there is no modal to draw.
            whats_new: None,
            // And the run that never ran it named no version either, so the
            // About section says it does not know one (settings-dialog S5).
            app_version: None,
            // The launcher is resolved on the first command, so a run that has
            // asked for nothing yet has no fatal bar.
            fatal: None,
            // View A of a run with no chat open and no configured workspace:
            // there is nothing to have been last in, so it names no workspace
            // and links to none (welcome-screen T1, R3).
            welcome: Some(WelcomeView {
                last: None,
                recents: Vec::new(),
                others: Vec::new(),
            }),
        }
    );
}
