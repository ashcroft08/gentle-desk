//! The phone section's switch as the holder keeps it (phone-access S2, S3, T1b).
//!
//! Two rules, and they are the reason this module exists:
//!
//! 1. The saved switch and the RUNNING server are one decision. Turning it on
//!    starts the loopback server in the same answer - no restart - and turning it
//!    off closes the port before the answer travels (S2). The config edit is the
//!    same ONE step every other setting takes ([`AppStateHolder::update_config`]),
//!    so the choice survives the run.
//! 2. The reads of the machine are never under a lock and never on this thread.
//!    `tailscale status --json` and `tailscale serve status --json` are processes
//!    with their own deadlines, so a switch, a rotation or a re-read starts a
//!    thread and pushes what it found when it lands - the branch chip's own
//!    pattern (`bridge::AppStateHolder::arm_branch_push`). The switch itself
//!    answers at once, with the server already listening.
//!
//! A start that fails (a port another process holds, a secret that cannot be
//! kept) is the section's own line ([`PhoneView::notice`]), never an error: the
//! app keeps running, the switch stays as the user left it, and the section says
//! why nothing is listening.
//!
//! It also holds what the phone's actions run (phone-access S6 P2, T4; the
//! history's own `continue` beside them, phone-sessions S4):
//! [`arm_phone_actions`] installs one actor, and
//! [`phone_action`](AppStateHolder::phone_action) is that actor. An action is the
//! reducer intent the desktop's own composer, Stop and dialog answer produce,
//! folded through the SAME path - so the phone can never do more than the desktop
//! can - plus the two things the phone needs: it names its chat (the desktop's
//! intents act on the foreground one, and the window may not move because the
//! phone acted), and it answers what happened instead of a slice.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use gentle_app::{AppState, ChatId, Intent};
use gentle_backend::chat_host::policy::{self, ChatView};
use gentle_backend::chat_host::{ChatKey, Limits as HostLimits};
use gentle_core::chat::Dialog;
use gentle_core::i18n::Language;
use gentle_core::rpc::UiAnswer;
use gentle_hub::MachineId;
use gentle_runtime::workspaces;

use super::{lock, AppStateHolder};
use crate::contract::{
    ApplyModeView, NotificationsMode, PhoneComposerView, PhoneHubMachineView, PhoneModelView,
    PhonePushSettingsView, PhoneSettingsView, PhoneView, ViewState,
};
use crate::images::{AttachError, AttachmentKind, DocumentType, Mime, MAX_IMAGES, MAX_TOTAL};
use crate::phone::{
    accounts_of, clear_agent_token, clear_hub_client as clear_hub_client_store, connect_hub_client,
    generate_agent_token, probe_machine, read_agent_token, read_hub_client, save_agent_token,
    save_hub_client as save_hub_client_store, validate_machine_input, verify_machine, workspace,
    Action, Actor, Complaint, ComposerIndex, FileHubDirectory, Files, HubClientError, HubForwarder,
    HubMachinesError, KnownWorkspace, NewAttachment, NewModel, Open, Outcome, Refusal,
    ReqwestForwarder, SavedFiles, SavedIndex, SavedIndexView, SavedSession, SettingsExport,
    SettingsRead, StoreOutcome, Topic, UploadKind, WorkspaceIndex, HUB_MACHINES_FILE,
};
use crate::settings::{FileRead, ProviderProbe, SettingsSeams};
use crate::workspace_remove::CloseFirst;

/// What a new chat created from the phone waits to apply once its child is up
/// (pwa-parity S6): the model and the thinking level its first message named.
#[derive(Debug, Clone, Default)]
pub(crate) struct NewChatOptions {
    pub model: Option<NewModel>,
    pub effort: Option<String>,
}

/// One typed notice completed by a hub worker thread (phone-hub T5b), drained
/// into the app's own notice list on the next built view.
#[derive(Debug, Clone)]
pub(crate) struct HubNotice {
    pub level: gentle_app::NoticeLevel,
    pub text: String,
}

/// The S2 moments one fold detects, computed under the app-state lock while
/// both the previous and the folded state are in hand (web-push T4).
///
/// Dialogs are detected as APPEARENCES: a kind present after the fold that was
/// absent before it. That is the per-(chat, kind) dedupe for dialogs - a second
/// Confirm while a Confirm already waits is the same moment - while answering
/// and later asking again is a new appearance and fires once more. A done
/// finish is event-driven (`AgentEnd` without retry / `AgentSettled`) and its
/// latch lives in the notifier, reset here for every chat whose turn is working
/// or whose event retries.
///
/// Only a kind, the chat id and the chat title travel: no dialog, message or
/// model text is even passed to this function.
pub(super) fn fold_push_moments(
    previous: &AppState,
    state: &AppState,
    event: Option<&(ChatId, crate::phone::EventMoment)>,
) -> crate::phone::FoldMoments {
    use crate::phone::{
        dialog_kind, dialog_kinds, dialog_message, EventMoment, FoldMoments, Moment, MomentKind,
    };

    let mut signals = FoldMoments::default();
    // Every chat working after the fold forgets its previous done latch; a
    // retrying end and an explicit start do the same.
    for chat in state.chats.ids() {
        if state.chats.is_working(chat) {
            signals.reset_done.push(chat.as_str().to_owned());
        }
    }
    if let Some((chat, EventMoment::Retry | EventMoment::Started)) = event {
        signals.reset_done.push(chat.as_str().to_owned());
    }

    // Dialog appearances: compare only the kind presence of the pending lists.
    for chat in state.chats.ids() {
        let new_kinds = dialog_kinds(state.chats.dialogs(chat));
        if new_kinds.is_empty() {
            continue;
        }
        let old_kinds = dialog_kinds(previous.chats.dialogs(chat));
        let appeared: Vec<MomentKind> = new_kinds
            .into_iter()
            .filter(|kind| !old_kinds.contains(kind))
            .collect();
        if appeared.is_empty() {
            continue;
        }
        let title = crate::sessions::view::header_title(state, chat);
        let workspace = crate::state_view::folder_of(state, chat).map(|folder| folder.name);
        let dialogs = state.chats.dialogs(chat);
        for kind in appeared {
            let message = dialogs
                .iter()
                .find(|dialog| dialog_kind(dialog) == kind)
                .and_then(dialog_message);
            signals.moments.push(Moment {
                kind,
                chat_id: chat.as_str().to_owned(),
                title: title.clone(),
                workspace: workspace.clone(),
                message,
            });
        }
    }

    if let Some((chat, EventMoment::Done)) = event {
        if state.chats.state(chat).is_some() {
            signals.moments.push(Moment {
                kind: MomentKind::Done,
                chat_id: chat.as_str().to_owned(),
                title: crate::sessions::view::header_title(state, chat),
                workspace: crate::state_view::folder_of(state, chat).map(|folder| folder.name),
                message: None,
            });
        }
    }
    signals
}

/// Installs the phone's projection on the hub this run serves from (phone-access
/// S4, T2), and what lists and reads the STORED sessions (phone-sessions S1, S2).
///
/// The hub is handed a Weak handle, exactly as the bridge's other sinks are: the
/// service that owns it is owned by the holder, so a strong handle here would keep
/// the run alive for the phone's sake. Nothing is built until a stream asks for a
/// topic, and what IS built comes from the app's own state
/// ([`AppStateHolder::phone_snapshot`]).
///
/// The saved-session cell is armed in this same step, because it is the same
/// switch: a phone that lists stored sessions asks two questions of this holder -
/// which sessions it has, and where one of them is read from - and neither is a
/// question the phone module can answer alone (the app's index and the run's
/// session-file seam are both here).
pub fn arm_phone_live(holder: &Arc<AppStateHolder>) {
    *lock(&holder.hub_dir) = holder.phone().dir().map(Path::to_path_buf);
    let weak = Arc::downgrade(holder);
    holder
        .phone()
        .live_hub()
        .arm(Arc::new(move |topic: &Topic| {
            weak.upgrade()
                .and_then(|holder| holder.phone_snapshot(topic))
        }));
    arm_phone_saved(holder);
    arm_phone_workspaces(holder);
    arm_phone_composer(holder);
    arm_phone_settings(holder);
}

/// Installs the safe settings read and document export (pwa-parity S11, T13a)
/// on the cell the running server shares through its actions. The auth read
/// reuses the desktop's own `settings::auth_view` rule over the process
/// environment, with both failure seams worded without a machine path so the
/// phone answer never carries one.
fn arm_phone_settings(holder: &Arc<AppStateHolder>) {
    let seams = SettingsSeams::new();
    let files = safe_auth_files(seams.files);
    let probe = safe_provider_probe(seams.probe);
    let auth = seams.paths.auth;
    let weak = Arc::downgrade(holder);
    let read: SettingsRead = Arc::new(move || match weak.upgrade() {
        Some(holder) => Ok(holder.phone_settings_view(&files, auth.as_deref(), &probe)),
        None => Err(Refusal::SettingsUnavailable),
    });
    let weak = Arc::downgrade(holder);
    let export: SettingsExport = Arc::new(move || match weak.upgrade() {
        Some(holder) => crate::settings_commands::export_settings_from(&holder.config_value())
            .map_err(|_| Refusal::SettingsUnavailable),
        None => Err(Refusal::SettingsUnavailable),
    });
    holder.phone().actions().settings().arm(read, export);
}

fn safe_auth_files(files: FileRead) -> FileRead {
    Arc::new(move |path, language| match files(path, language) {
        Ok(text) => Ok(text),
        Err(_) => Err(match language {
            Language::En => "the auth store could not be read".to_owned(),
            Language::Es => "no se pudo leer el almacén de autenticación".to_owned(),
        }),
    })
}

fn safe_provider_probe(probe: ProviderProbe) -> ProviderProbe {
    Arc::new(move |provider, language| match probe(provider, language) {
        Ok(answer) => Ok(answer),
        Err(_) => Err(match language {
            Language::En => "the shell's auth check could not run".to_owned(),
            Language::Es => "no se pudo ejecutar la comprobación de gentle-shell".to_owned(),
        }),
    })
}

fn view_notifications(mode: gentle_runtime::app_config::Notifications) -> NotificationsMode {
    match mode {
        gentle_runtime::app_config::Notifications::WhenUnfocused => {
            NotificationsMode::WhenUnfocused
        }
        gentle_runtime::app_config::Notifications::Off => NotificationsMode::Off,
    }
}

/// Installs the app's composer catalog (pwa-parity S6): what the phone's
/// new-chat sheet offers for a chat that does not exist yet - the foreground
/// chip's model list and thinking levels, read live on every request.
fn arm_phone_composer(holder: &Arc<AppStateHolder>) {
    let composer = Arc::clone(holder.phone().composer());
    let weak = Arc::downgrade(holder);
    composer.arm(Arc::new(move || match weak.upgrade() {
        Some(holder) => holder.phone_composer_defaults(),
        None => PhoneComposerView {
            model: None,
            thinking_level: None,
            thinking_levels: Vec::new(),
            models: Vec::new(),
            context: None,
        },
    }) as ComposerIndex);
}

/// Installs what the phone's saved-session routes read (phone-sessions S1, S2):
/// the app's own index of stored sessions, and the session-file seam of this run.
///
/// Both closures are asked on every request and hold nothing: the index is the
/// app's state as it is at that moment (a session the desktop opened between two
/// lists leaves the saved set at once), and the seam is the one the Profile tab
/// reads through, armed at startup with the store a path must stay inside. A run
/// that resolved no store arms no reader, and the phone is told so instead of
/// being served nothing.
fn arm_phone_saved(holder: &Arc<AppStateHolder>) {
    let saved = Arc::clone(holder.phone().saved());
    let weak = Arc::downgrade(holder);
    saved.arm_index(Arc::new(move || match weak.upgrade() {
        Some(holder) => holder.phone_saved_index(),
        // A run whose holder is gone holds no session: the list is empty and every
        // name it ever issued answers 404.
        None => SavedIndexView {
            sessions: Vec::new(),
            language: Language::En,
        },
    }) as SavedIndex);
    let weak = Arc::downgrade(holder);
    saved.arm_files(
        Arc::new(move || weak.upgrade().and_then(|holder| holder.phone_saved_files()))
            as SavedFiles,
    );
}

/// Installs what lists every workspace the app knows (phone-new-chat S2, T2):
/// the same config + session grouping the desktop sidebar draws, asked on every
/// request so the list is the state as it is at that moment. Weak, like the
/// other sinks: the holder owns the service this cell lives in.
fn arm_phone_workspaces(holder: &Arc<AppStateHolder>) {
    let workspaces = Arc::clone(holder.phone().workspaces());
    let weak = Arc::downgrade(holder);
    workspaces.arm(Arc::new(move || match weak.upgrade() {
        Some(holder) => holder.phone_workspaces(),
        None => Vec::new(),
    }) as WorkspaceIndex);
}

/// Installs what runs the phone's actions (phone-access S6 P2, T4) on the
/// run's phone service.
///
/// The actor is the holder and nothing else: an action is a reducer intent folded
/// through the same path the window's own intents take
/// ([`AppStateHolder::phone_action`]), so the phone can reach exactly what the
/// desktop can, and every refusal the app already has stays where it is. Armed
/// weak, like the bridge's other sinks: the holder owns the service this cell
/// lives in.
pub fn arm_phone_actions(holder: &Arc<AppStateHolder>) {
    let weak = Arc::downgrade(holder);
    let actor: Actor = Arc::new(move |action: Action| match weak.upgrade() {
        Some(holder) => holder.phone_action(action),
        None => Err(Complaint::NotReady),
    });
    holder.phone().actions().arm(actor);
    arm_phone_settings(holder);
    let prune_holder = Arc::downgrade(holder);
    holder
        .phone()
        .arm_prune_sink(Arc::new(move |paths: &[PathBuf]| {
            if let Some(holder) = prune_holder.upgrade() {
                holder.images.drop_missing(paths);
            }
        }));
}

/// What an action answers when the fold answers no command of its own, decided
/// from the state the action was planned against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fallback {
    /// The prompt waited for a working slot: the S7 queue took it.
    Queued,
    /// The chat had something to stop, and stopping it is the whole effect.
    Stopped,
    /// The phone's agent stop (pwa-parity S1): the fold answers one
    /// `StopHelper` command for that chat when the helper is running, and
    /// nothing at all otherwise - the desktop rule that a helper which is not
    /// running cannot be stopped. `Stopped` or `Idle`, read from that command.
    HelperStopped,
    /// The fold's answer is `{"ok":true}` whatever command it asked for (the
    /// composer's refresh, model and effort, pwa-parity S6): the chat's own
    /// snapshot carries what changed; a chat gone by then is still the 404.
    Accepted,
    /// There was nothing to stop.
    Idle,
    /// The answer should have produced a command: if it did not, the question
    /// stopped waiting between the check and the fold.
    Stale,
    /// A saved session's open (phone-sessions S4): the one command it can answer
    /// is `OpenProcess`, and its absence IS the idempotent "already open".
    Continue,
    /// The phone's close (phone-new-chat S5, T2b): the desktop close answered
    /// `CloseProcess`, and the chat left the open set on the way.
    Closed,
}

/// What one action is about to do, or what it answers without touching anything.
///
/// The second arm exists because `continue` has one answer that needs no fold: a
/// session the app already holds with a live child is `already_open`, which is a
/// fact about the state and never a command (phones-sessions S4's idempotence).
enum Plan {
    /// Fold this intent, then answer from the state and the commands it produced.
    Act {
        chat: ChatId,
        intent: Intent,
        fallback: Fallback,
    },
    /// Nothing is folded, because the action is already answered.
    Done(Outcome),
    /// A prompt to a chat that cannot take it yet but will: an ENDED chat is
    /// restarted first (the desktop's own RestartChat), and an OPENING chat is
    /// already coming up. The prompt waits in the same queue a new chat's first
    /// message uses and goes out once the child is up (phone-resume-dead S1, S2;
    /// T1).
    SendWhenReady {
        chat: ChatId,
        text: String,
        restart: bool,
    },
    /// A NEW chat in a known workspace (phone-new-chat S2, T2; phone-polish S7;
    /// pwa-parity S6): the path was resolved from the app's own workspace
    /// source, its validated attachments are ready to attach, and the planned
    /// model/effort wait to apply when the child is up. The plan has not touched
    /// the state yet.
    New {
        path: String,
        text: String,
        attachments: Vec<NewAttachment>,
        model: Option<NewModel>,
        effort: Option<String>,
    },
    /// A forced close of a busy chat (phone-new-chat S5, T2b): the phone's
    /// confirm sheet accepted stopping it, so the app's working mark is released
    /// and the desktop close intent then runs.
    ForceClose { chat: ChatId },
    /// The phone's rename (pwa-parity S2): the desktop sidebar's rename rule
    /// for the chat the phone names.
    Rename { chat: ChatId, name: String },
    /// The phone's delete (pwa-parity S2): the desktop sidebar's delete rule
    /// for the chat the phone names; the chat is then closed and the session
    /// list refreshed.
    Delete { chat: ChatId },
    /// The phone's review-mode change (pwa-parity S9): the desktop Revisión
    /// switch's own request, for the chat the phone names.
    ReviewMode {
        chat: ChatId,
        enabled: bool,
        scope: gentle_core::rpc::panel::ReviewScope,
    },
    /// The phone's confirmed resend of that chat's pending review-mode change.
    ReviewConfirm { chat: ChatId },
    /// The phone's profile read (pwa-parity S11, T13c): asks that chat's own
    /// child for its profile configuration.
    ProfileRefresh { chat: ChatId },
    /// The phone's profile apply: the named chat's child, that profile and mode,
    /// with no confirmation token (the first ask never carries one).
    ProfileApply {
        chat: ChatId,
        profile: String,
        mode: ApplyModeView,
    },
    /// The phone's confirmed resend of that chat's pending apply: the token is
    /// read from THAT chat's Rust-side profile work and never reaches the phone.
    ProfileConfirm { chat: ChatId },
    /// The phone's queued-prompt take or drop (pwa-parity S7): the chat, the
    /// queued prompt's id and whether its text is discarded (`drop`).
    QueueTake { chat: ChatId, id: u32, drop: bool },
    /// The phone's workspace creation (pwa-parity S5): the parent folder path
    /// (resolved from the opaque workspace id, or `None` for the home folder)
    /// and the folder name.
    WorkspaceCreate {
        parent: Option<String>,
        name: String,
    },
    /// The phone's adoption of an EXISTING folder (pwa-parity S10, T10): the
    /// base workspace's opaque id (or `None` for the home folder) and the
    /// normalized relative subpath inside it (`None` for the base itself). No
    /// chat is opened and the foreground is not moved.
    WorkspaceAdopt {
        workspace: Option<String>,
        path: Option<String>,
    },
    /// Attach one validated image to the resolved chat's pending images
    /// (phone-attachments S3, S5; T2).
    Upload {
        chat: ChatId,
        name: String,
        mime: Mime,
        bytes: Vec<u8>,
    },
    /// Write one validated document into the app-owned folder and attach it to
    /// the resolved chat's pending attachments (phone-attachments S4, S5; T3).
    UploadDocument {
        chat: ChatId,
        name: String,
        document: DocumentType,
        bytes: Vec<u8>,
    },
    /// Remove one pending attachment from the resolved chat, deleting its file
    /// when it is an owned document (phone-attachments T2, T3).
    RemoveImage { chat: ChatId, id: String },
}

/// One model choice in the contract's own shape (pwa-parity S6).
fn model_view(choice: &gentle_app::ModelChoice) -> PhoneModelView {
    PhoneModelView {
        provider: choice.provider.clone(),
        model_id: choice.model_id.clone(),
        name: choice.name.clone(),
    }
}

/// The desktop's Close chat for the holder alone (pwa-parity S2): the rename
/// rule closes the chat whose child loaded a detached chain when the rename
/// heals it. The phone has no blocking runner, so the close is folded and its
/// commands handed to the armed runner - the window is pushed first, in the
/// order the window's own intent path keeps.
struct PhoneClose<'a>(&'a AppStateHolder);

impl CloseFirst for PhoneClose<'_> {
    fn close(&self, session: &str) {
        let chat = ChatId::of_session(session);
        let (_view, commands) = self
            .0
            .apply(gentle_app::Input::Intent(Intent::CloseChat(chat)));
        self.0.push_phone();
        self.0.deliver_chat_commands(commands);
    }
}

impl AppStateHolder {
    /// The safe settings view for `GET api/settings` (pwa-parity S11, T13a):
    /// the config's safe preferences, the desktop auth rule's provider names and
    /// statuses (sanitized) and the push flag/devices, with no path or secret.
    fn phone_settings_view(
        &self,
        files: &FileRead,
        auth: Option<&std::path::Path>,
        probe: &ProviderProbe,
    ) -> PhoneSettingsView {
        let config = self.config_value();
        let language = self.language();
        let account = accounts_of(crate::settings::auth_view(files, auth, probe, language));
        let phone = self.phone_view();
        PhoneSettingsView {
            theme: crate::phone::view_theme(config.theme),
            font: super::font::view_font(config.font),
            font_size: super::font::view_font_size(config.font_size),
            language: config.language.map(crate::phone::view_language),
            notifications: view_notifications(config.notifications),
            terminal: super::prefs::view_terminal_prefs(config.terminal),
            editor: super::prefs::view_editor_prefs(config.editor),
            account,
            phone_push: PhonePushSettingsView {
                enabled: config.phone_push,
                devices: phone.push_devices,
            },
        }
    }

    /// Applies one settings action through the same holder methods the desktop's
    /// config intents and phone push intents call (pwa-parity S11, T13a).
    fn settings_action(&self, action: Action) -> Result<Outcome, Complaint> {
        match action {
            Action::ImportSettings { file } => {
                self.update_config(|config| crate::settings_commands::apply_import(config, &file));
            }
            Action::SetTheme { theme } => {
                self.set_theme(theme);
            }
            Action::SetFont { font, font_size } => {
                self.set_font(font, font_size);
            }
            Action::SetLanguage { language } => match language {
                Some(language) => {
                    self.set_language(language);
                }
                None => {
                    self.update_config(|config| config.language.take().is_some());
                }
            },
            Action::SetNotifications { mode } => {
                self.set_notifications(mode);
            }
            Action::SetTerminalPrefs { prefs } => {
                self.set_terminal_prefs(prefs);
            }
            Action::ResetTerminalPrefs => {
                self.reset_terminal_prefs();
            }
            Action::SetEditorPrefs { prefs } => {
                self.set_editor_prefs(prefs);
            }
            Action::ResetEditorPrefs => {
                self.reset_editor_prefs();
            }
            Action::SetPush { enabled } => {
                self.set_phone_push(enabled);
            }
            Action::RemovePushDevice { id } => {
                let Some((label, created_at)) = crate::phone::parse_push_device_id(&id) else {
                    return Err(Complaint::NoPushDevice);
                };
                let exists = self.phone_view().push_devices.iter().any(|device| {
                    device.label == label && device.created_at as u64 == created_at as u64
                });
                if !exists {
                    return Err(Complaint::NoPushDevice);
                }
                self.remove_phone_push_device(&label, created_at);
            }
            Action::TestPush => {
                self.test_phone_push();
            }
            _ => return Err(Complaint::NotReady),
        }
        self.push_phone();
        Ok(Outcome::Synced)
    }

    /// One action of the phone, folded through the app's own rules (phone-access
    /// S6 P2, T4).
    ///
    /// Each of them names ONE intent, the very ones the desktop produces:
    /// the composer's prompt (with the `S7` queue), the Stop button's abort (and the
    /// queued prompt a stop cancels), and the answer to a question. What the phone
    /// adds is the chat, named in the request and never taken from the foreground:
    /// the desktop does not switch chats because the phone acted (T4).
    ///
    /// The checks are the app's own, read from the state and answered as status
    /// codes, and each one is made BEFORE anything is folded: an action that cannot
    /// happen changes nothing at all - no user message, no queue entry, no dialog
    /// dropped. Once it can happen, the slice the fold produced is pushed (so the
    /// window shows the phone's prompt as it shows its own) and the fold's per-chat
    /// commands go to the armed runner, which starts a worker per command: this
    /// thread never waits on a child's pipe.
    pub fn phone_action(&self, action: Action) -> Result<Outcome, Complaint> {
        if is_settings_action(&action) {
            return self.settings_action(action);
        }
        let (chat, intent, fallback) = match self.plan_action(action)? {
            Plan::Done(outcome) => return Ok(outcome),
            Plan::SendWhenReady {
                chat,
                text,
                restart,
            } => {
                // Hold the prompt before the restart fold: the fresh child starts
                // Opening and the new-chat queue delivers the message once it is
                // up, with the chat's pending attachments taken at that send.
                self.queue_new_chat_prompt(&chat, text);
                if restart {
                    let (_slice, commands) =
                        self.apply(gentle_app::Input::Intent(Intent::RestartChat(chat)));
                    self.push_phone();
                    self.deliver_chat_commands(commands);
                }
                return Ok(Outcome::Queued);
            }
            Plan::New {
                path,
                text,
                attachments,
                model,
                effort,
            } => return self.open_new_chat(&path, &text, attachments, model, effort),
            Plan::ForceClose { chat } => return self.force_close_chat(&chat),
            Plan::Rename { chat, name } => return self.rename_chat(&chat, &name),
            Plan::Delete { chat } => return self.delete_chat(&chat),
            Plan::ReviewMode {
                chat,
                enabled,
                scope,
            } => {
                super::send_review_change_to(
                    self,
                    &chat,
                    gentle_core::rpc::panel::ReviewChangeRequest {
                        enabled,
                        scope,
                        token: None,
                    },
                );
                return Ok(Outcome::Synced);
            }
            Plan::ReviewConfirm { chat } => {
                super::send_review_confirmation_to(self, &chat);
                return Ok(Outcome::Synced);
            }
            // The phone's profile routes (pwa-parity S11, T13c): the same
            // per-chat commands the desktop Profile tab asks for, through the
            // same one-in-flight cap (`deliver_chat_commands` applies
            // `begin_chat_command`), and never moving the foreground.
            Plan::ProfileRefresh { chat } => {
                self.deliver_chat_commands(vec![gentle_app::ChatCommand::ReadChatProfile { chat }]);
                return Ok(Outcome::Synced);
            }
            Plan::ProfileApply {
                chat,
                profile,
                mode,
            } => {
                self.deliver_chat_commands(vec![gentle_app::ChatCommand::ApplyChatProfile {
                    chat,
                    profile,
                    mode: crate::intent::apply_mode_of(mode),
                    confirmation: None,
                }]);
                self.phone().live_hub().signal();
                return Ok(Outcome::Synced);
            }
            Plan::ProfileConfirm { chat } => {
                let Some(confirmation) = self.pending_chat_apply_confirmation(&chat) else {
                    return Ok(Outcome::Synced);
                };
                self.deliver_chat_commands(vec![gentle_app::ChatCommand::ApplyChatProfile {
                    chat,
                    profile: confirmation.profile,
                    mode: crate::intent::apply_mode_of(confirmation.mode),
                    confirmation: crate::intent::token_of(Some(&confirmation.token)),
                }]);
                self.phone().live_hub().signal();
                return Ok(Outcome::Synced);
            }
            Plan::QueueTake { chat, id, drop } => return self.take_queued(&chat, id, drop),
            Plan::WorkspaceCreate { parent, name } => {
                return self.create_workspace(parent.as_deref(), &name);
            }
            Plan::WorkspaceAdopt { workspace, path } => {
                return self.adopt_workspace(workspace.as_deref(), path.as_deref());
            }
            Plan::Upload {
                chat,
                name,
                mime,
                bytes,
            } => {
                let id = self
                    .images
                    .attach_bytes_named(self.language(), chat.as_str(), &name, mime, bytes)
                    .map_err(|error| match error {
                        AttachError::Count => Complaint::AttachmentCap,
                        AttachError::Weight => Complaint::AttachmentTooLarge,
                    })?;
                self.push_phone();
                return Ok(Outcome::Uploaded {
                    id,
                    kind: UploadKind::Image,
                });
            }
            Plan::UploadDocument {
                chat,
                name,
                document,
                bytes,
            } => {
                let size = bytes.len() as u64;
                // Check the message's own cap before touching the disk, so a
                // refused ninth attachment writes nothing and prunes nothing.
                self.images
                    .check_room(chat.as_str(), size)
                    .map_err(attach_complaint)?;
                let store = self
                    .phone()
                    .attachments()
                    .ok_or(Complaint::StorageUnavailable)?;
                let StoreOutcome { result, pruned } = store.store(document, &bytes);
                // Retention deleted these old files: drop every pending reference
                // to them (in any chat) before attaching the new document, even
                // when the new upload itself is refused.
                self.images.drop_missing(&pruned);
                let path = match result {
                    Ok(path) => path,
                    Err(error) => {
                        if !pruned.is_empty() {
                            self.push_phone();
                        }
                        return Err(store_complaint(error));
                    }
                };
                match self.images.attach_document(
                    self.language(),
                    chat.as_str(),
                    &name,
                    document,
                    path.clone(),
                    size,
                ) {
                    Ok(id) => {
                        self.push_phone();
                        return Ok(Outcome::Uploaded {
                            id,
                            kind: UploadKind::Document,
                        });
                    }
                    Err(error) => {
                        // A concurrent send/remove filled the last slot between
                        // the check and the attach: remove the file we just wrote.
                        let _ = store.remove(&path);
                        if !pruned.is_empty() {
                            self.push_phone();
                        }
                        return Err(attach_complaint(error));
                    }
                }
            }
            Plan::RemoveImage { chat, id } => {
                let Some(removed) = self.images.remove_from(chat.as_str(), &id) else {
                    return Err(Complaint::NoAttachment);
                };
                if matches!(removed.mime, AttachmentKind::Document(_)) {
                    if let (Some(path), Some(store)) =
                        (removed.path.as_deref(), self.phone().attachments())
                    {
                        let _ = store.remove(path);
                    }
                }
                self.push_phone();
                return Ok(Outcome::Removed);
            }
            Plan::Act {
                chat,
                intent,
                fallback,
            } => (chat, intent, fallback),
        };
        // The slice this fold answers is not what the phone receives (its answer is
        // one small object saying what happened); what the WINDOW draws is the push
        // below, the same one a phone read pushes with.
        let (_slice, commands) = self.apply(gentle_app::Input::Intent(intent));
        // Show first, then run: the order the window's own intent path keeps.
        self.push_phone();
        let outcome = self.outcome_of(&chat, &commands, fallback)?;
        self.deliver_chat_commands(commands);
        Ok(outcome)
    }

    /// What one action is about to do, or why it cannot: the chat's own id, the
    /// reducer intent it maps to, and what to answer if the fold answers no
    /// command of its own.
    fn plan_action(&self, action: Action) -> Result<Plan, Complaint> {
        match action {
            Action::Send { chat, text } => {
                let chat = self.phone_chat(&chat)?;
                // The composer's own rule, read before the fold so a refused prompt
                // leaves the state exactly as it was, with the phone's honest
                // exceptions (phone-resume-dead S1, S2; T1; send-while-busy S3):
                // - an ENDED chat's child is gone: restart it exactly as the
                //   desktop's RestartChat does, after the same spawn and live-cap
                //   checks every open takes, and queue the prompt until the fresh
                //   child is up;
                // - an OPENING chat is already coming up: queue the prompt like a
                //   new chat's first message instead of refusing the resume send;
                // - a WORKING chat runs one turn: the prompt is QUEUED for that
                //   chat and dispatched when the turn ends, exactly as the desktop
                //   composer does (S3);
                // - a chat that already holds two queued prompts refuses a third
                //   with the working answer (composer-queued-redesign S2).
                let (ended, opening, full, room) = {
                    let app = lock(&self.app);
                    (
                        app.chats.is_ended(&chat),
                        app.chats.is_opening(&chat),
                        app.chats.is_queue_full(&chat),
                        !self.live_cap_refuses(&app),
                    )
                };
                if ended || opening {
                    if ended {
                        if self.cannot_spawn() {
                            return Err(Complaint::OpenFailed);
                        }
                        if !room {
                            return Err(Complaint::ChatCap);
                        }
                    }
                    // An opening chat already holds the new-chat queue's one slot
                    // for its first message: a second prompt is refused rather
                    // than overwriting it. An ended chat may replace a prompt
                    // whose child never came up.
                    if !ended && lock(&self.phone_new_prompts).contains_key(&chat) {
                        return Err(Complaint::Busy);
                    }
                    return Ok(Plan::SendWhenReady {
                        chat,
                        text,
                        restart: ended,
                    });
                }
                if full {
                    return Err(Complaint::Working);
                }
                Ok(Plan::Act {
                    chat: chat.clone(),
                    intent: Intent::SendPromptTo { chat, text },
                    fallback: Fallback::Queued,
                })
            }
            Action::Stop { chat } => {
                let chat = self.phone_chat(&chat)?;
                // A chat that only waits for a slot is stopped by cancelling its
                // queued prompt, which answers no command (the composer's own Stop
                // on a Queued chat, S7), so the answer is decided here.
                let stopping = {
                    let app = lock(&self.app);
                    if app.chats.is_queued(&chat) || app.chats.is_working(&chat) {
                        Fallback::Stopped
                    } else {
                        Fallback::Idle
                    }
                };
                Ok(Plan::Act {
                    chat: chat.clone(),
                    intent: Intent::AbortChat(chat),
                    fallback: stopping,
                })
            }
            // The phone's stop of one agent (pwa-parity S1): the desktop helper
            // thread bar's stop square, for the chat the phone names. The chat
            // travels in the intent, so the window never moves to it, and the
            // reducer's own rule decides the answer: a running helper of THAT
            // chat is one `StopHelper` command, anything else changes nothing.
            Action::AgentStop { chat, agent } => {
                let chat = self.phone_chat(&chat)?;
                Ok(Plan::Act {
                    chat: chat.clone(),
                    intent: Intent::StopHelperOf {
                        chat,
                        helper_id: agent,
                    },
                    fallback: Fallback::HelperStopped,
                })
            }
            // The phone's rename and delete (pwa-parity S2): the desktop
            // sidebar's own commands, for the open chat the phone names. The
            // rules (a session file that exists, a chat that is not working, a
            // name that is not blank) are theirs, not a second copy here.
            Action::ChatRename { chat, name } => {
                let chat = self.phone_chat(&chat)?;
                Ok(Plan::Rename { chat, name })
            }
            Action::ChatDelete { chat } => {
                let chat = self.phone_chat(&chat)?;
                Ok(Plan::Delete { chat })
            }
            // The phone's workspace creation (pwa-parity S5): the parent is a
            // known workspace's opaque id, or absent for the home folder. A
            // workspace this app does not know is the same bare 404 an unknown
            // route is.
            // The phone's composer controls (pwa-parity S6): the desktop's own
            // SelectModel / SelectThinkingLevel / chip asks, for the chat the
            // phone names, so the window never moves to it.
            Action::ChatComposer { chat } => {
                let chat = self.phone_chat(&chat)?;
                Ok(Plan::Act {
                    chat: chat.clone(),
                    intent: Intent::RequestComposerOf { chat },
                    fallback: Fallback::Accepted,
                })
            }
            Action::ChatModel {
                chat,
                provider,
                model_id,
            } => {
                let chat = self.phone_chat(&chat)?;
                Ok(Plan::Act {
                    chat: chat.clone(),
                    intent: Intent::SelectModelOf {
                        chat,
                        provider,
                        model_id,
                    },
                    fallback: Fallback::Accepted,
                })
            }
            Action::ChatEffort { chat, level } => {
                let chat = self.phone_chat(&chat)?;
                Ok(Plan::Act {
                    chat: chat.clone(),
                    intent: Intent::SelectThinkingLevelOf { chat, level },
                    fallback: Fallback::Accepted,
                })
            }
            // The phone's review-mode switch and confirmation (pwa-parity S9):
            // the desktop Revisión tab's own requests, for the open chat the
            // phone names, so the window never moves to it.
            Action::ReviewMode {
                chat,
                enabled,
                scope,
            } => {
                let chat = self.phone_chat(&chat)?;
                Ok(Plan::ReviewMode {
                    chat,
                    enabled,
                    scope,
                })
            }
            Action::ReviewConfirm { chat } => {
                let chat = self.phone_chat(&chat)?;
                Ok(Plan::ReviewConfirm { chat })
            }
            // The phone's profile routes (pwa-parity S11, T13c): open chats only
            // (an unknown or unopened chat is the bare 404), whichever chat the
            // window is on.
            Action::ProfileRefresh { chat } => Ok(Plan::ProfileRefresh {
                chat: self.phone_chat(&chat)?,
            }),
            Action::ProfileApply {
                chat,
                profile,
                mode,
            } => Ok(Plan::ProfileApply {
                chat: self.phone_chat(&chat)?,
                profile,
                mode,
            }),
            Action::ProfileConfirm { chat } => Ok(Plan::ProfileConfirm {
                chat: self.phone_chat(&chat)?,
            }),
            // The phone's queued prompt edit and drop (pwa-parity S7): only an id
            // that is in that chat's queue right now is taken; anything else is
            // the bare 404 an unknown route is.
            Action::QueueTake { chat, id } => self.plan_queue_take(&chat, id, false),
            Action::QueueDrop { chat, id } => self.plan_queue_take(&chat, id, true),
            Action::WorkspaceCreate { workspace, name } => {
                let parent = match workspace {
                    Some(id) => Some(
                        self.phone_workspace_path(&id)
                            .ok_or(Complaint::NoWorkspace)?,
                    ),
                    None => None,
                };
                Ok(Plan::WorkspaceCreate { parent, name })
            }
            // Adopting an existing folder (pwa-parity S10, T10): every refusal
            // is decided before anything touches the config, exactly like
            // create; the resolution itself runs in `adopt_workspace`.
            Action::WorkspaceAdopt { workspace, path } => {
                Ok(Plan::WorkspaceAdopt { workspace, path })
            }
            Action::Answer {
                chat,
                dialog,
                answer,
            } => {
                let chat = self.phone_chat(&chat)?;
                // The question must be the FIRST one that chat waits on, and the
                // answer's shape must be the one its kind takes: a stale id, another
                // chat's id, or a Yes/No asked of a select are refused before
                // anything is folded (T4).
                let asked = {
                    let app = lock(&self.app);
                    app.chats.dialogs(&chat).first().cloned()
                };
                let Some(asked) = asked else {
                    return Err(Complaint::StaleDialog);
                };
                if dialog_id(&asked) != dialog {
                    return Err(Complaint::StaleDialog);
                }
                if !takes(&asked, &answer) {
                    return Err(Complaint::WrongAnswer);
                }
                Ok(Plan::Act {
                    chat: chat.clone(),
                    intent: Intent::AnswerDialogOf {
                        chat,
                        id: dialog,
                        answer,
                    },
                    fallback: Fallback::Stale,
                })
            }
            // A stored session opened as a chat on the computer, in the background
            // (phone-sessions S4, L3). Every refusal it can answer is decided HERE,
            // before anything is folded, so a refused continue changes nothing at
            // all.
            Action::Continue { session } => self.plan_continue(&session),
            // A NEW chat in a workspace the app already knows (phone-new-chat S2,
            // T2): the opaque id is resolved through the same known-workspace
            // source the read lists, and every refusal is decided before anything
            // is folded.
            Action::New {
                workspace,
                text,
                attachments,
                model,
                effort,
            } => self.plan_new(&workspace, text, attachments, model, effort),
            // Closing one open chat (phone-new-chat S5, T2b): a busy chat refuses
            // unless the PWA's confirm sheet sent `force`.
            Action::Close { chat, force } => self.plan_close(&chat, force),
            // One validated image attached to the chat's pending images, and one
            // pending image taken back off it (phone-attachments T2): both
            // resolve the chat exactly like `send` (alias-aware), and neither
            // reduces the chat state or writes a file.
            Action::UploadImage {
                chat,
                name,
                mime,
                bytes,
            } => Ok(Plan::Upload {
                chat: self.phone_chat(&chat)?,
                name,
                mime,
                bytes,
            }),
            Action::UploadDocument {
                chat,
                name,
                document,
                bytes,
            } => Ok(Plan::UploadDocument {
                chat: self.phone_chat(&chat)?,
                name,
                document,
                bytes,
            }),
            Action::RemoveImage { chat, id } => Ok(Plan::RemoveImage {
                chat: self.phone_chat(&chat)?,
                id,
            }),
            // Settings actions are applied by `settings_action` before the chat
            // plan is reached; this arm keeps the match exhaustive.
            Action::ImportSettings { .. }
            | Action::SetTheme { .. }
            | Action::SetFont { .. }
            | Action::SetLanguage { .. }
            | Action::SetNotifications { .. }
            | Action::SetTerminalPrefs { .. }
            | Action::ResetTerminalPrefs
            | Action::SetEditorPrefs { .. }
            | Action::ResetEditorPrefs
            | Action::SetPush { .. }
            | Action::RemovePushDevice { .. }
            | Action::TestPush
            | Action::Diagram { .. } => Err(Complaint::NotReady),
        }
    }

    /// `continue`: which chat one opaque id names, and whether there is room for
    /// it (phone-sessions S4, S5).
    ///
    /// The id is resolved through the app's OWN index, exactly as the saved list
    /// and the transcript resolve theirs: the opaque name this run issued, then the
    /// session the app's session list holds, and anything else is the bare 404 an
    /// unknown route is - nothing of the filesystem is touched to answer it
    /// (S3). The chat is `ChatId::of_session` of that path, which is why the same
    /// id is the same chat and why two taps can only ever start one child.
    ///
    /// Then the states the answer is made of, in the order that makes them true:
    ///
    /// 1. a chat the app already holds with a live child is `already_open`, and it
    ///    needs no room: the cap is never consulted for it;
    /// 2. a run that cannot start a child at all (no launcher, or a run whose
    ///    commands nothing runs) is a failed spawn - 502 - because the session is
    ///    there and the computer is the problem;
    /// 3. the HOST's live cap (S5): `policy::admit` over the chats this app holds
    ///    with a child behind them, so 409 is the host's own answer and not a
    ///    second rule invented here.
    fn plan_continue(&self, session: &str) -> Result<Plan, Complaint> {
        let path = self
            .phone()
            .saved()
            .session_of(session)
            .map_err(|_refusal| Complaint::NoSession)?;
        let chat = ChatId::of_session(&path);
        let app = lock(&self.app);
        // The session must still be the list's: an id whose session was deleted on
        // the computer names nothing, exactly as it does for the transcript's read.
        if !app.sessions.iter().any(|listed| listed.path == path) {
            return Err(Complaint::NoSession);
        }
        let already = app.chats.state(&chat).is_some() && !app.chats.is_ended(&chat);
        let room = !self.live_cap_refuses(&app);
        drop(app);
        if already {
            return Ok(Plan::Done(Outcome::Continued {
                chat: chat.as_str().to_owned(),
                open: Open::AlreadyOpen,
            }));
        }
        if self.cannot_spawn() {
            return Err(Complaint::OpenFailed);
        }
        if !room {
            return Err(Complaint::ChatCap);
        }
        Ok(Plan::Act {
            chat: chat.clone(),
            intent: Intent::OpenChatInBackground(chat),
            fallback: Fallback::Continue,
        })
    }

    /// The app's known workspaces, read through the runtime's own sidebar
    /// grouping (phone-new-chat S2, T2): config entries plus session-derived
    /// ones. The PATH is kept here for resolution and never serialized; the phone
    /// receives only the opaque id and label through [`crate::phone::Workspaces`].
    pub(super) fn phone_workspaces(&self) -> Vec<KnownWorkspace> {
        let config = self.config_snapshot().config.clone();
        let app = lock(&self.app);
        let list = workspaces::build(&config, &app.sessions);
        list.workspaces
            .into_iter()
            .filter_map(|space| {
                let id = workspace::id_of(&space.key)?;
                Some(KnownWorkspace {
                    id,
                    label: workspace::label(&space.label),
                    path: space.path,
                })
            })
            .collect()
    }

    /// The app's composer catalog as it is right now (pwa-parity S6): the
    /// foreground chip's current model and thinking level with the lists they
    /// come from, for the phone's new-chat sheet. Read live on each request.
    pub(super) fn phone_composer_defaults(&self) -> PhoneComposerView {
        let app = lock(&self.app);
        PhoneComposerView {
            model: app.model.as_ref().map(model_view),
            thinking_level: app.thinking_level.clone(),
            thinking_levels: app.thinking_levels.clone(),
            models: app.models.iter().map(model_view).collect(),
            context: None,
        }
    }

    /// The folder path behind one opaque workspace id, or `None` when the id
    /// names no workspace the app knows. Searches the full known source, never
    /// the bounded read list, and rejects any id not shaped like one this app
    /// issues before looking.
    fn phone_workspace_path(&self, id: &str) -> Option<String> {
        if !workspace::id_shaped(id) {
            return None;
        }
        self.phone_workspaces()
            .into_iter()
            .find(|workspace| workspace.id == id)
            .map(|workspace| workspace.path)
    }

    /// `new`: resolve the opaque workspace id, check spawnability and the live
    /// cap before touching state, then replay the desktop new-chat flow with the
    /// folder hint for the allocated chat and the background start command.
    fn plan_new(
        &self,
        workspace: &str,
        text: String,
        attachments: Vec<NewAttachment>,
        model: Option<NewModel>,
        effort: Option<String>,
    ) -> Result<Plan, Complaint> {
        let path = self
            .phone_workspace_path(workspace)
            .ok_or(Complaint::NoWorkspace)?;
        if self.cannot_spawn() {
            return Err(Complaint::OpenFailed);
        }
        // The message's own caps are checked before anything is created or
        // written: a new chat starts empty, so these two bounds are the whole of
        // what its attachments must fit, and the attach step after allocation can
        // then never refuse (phone-polish S7).
        if attachments.len() > MAX_IMAGES {
            return Err(Complaint::AttachmentCap);
        }
        let total: u64 = attachments
            .iter()
            .map(|attachment| match attachment {
                NewAttachment::Image { bytes, .. } | NewAttachment::Document { bytes, .. } => {
                    bytes.len() as u64
                }
            })
            .sum();
        if total > MAX_TOTAL {
            return Err(Complaint::AttachmentTooLarge);
        }
        let room = {
            let app = lock(&self.app);
            !self.live_cap_refuses(&app)
        };
        if !room {
            return Err(Complaint::ChatCap);
        }
        Ok(Plan::New {
            path,
            text,
            attachments,
            model,
            effort,
        })
    }

    /// `close`: resolve the chat like `send`, refuse a working chat or one with
    /// a pending dialog unless `force`, then close through the desktop intent.
    fn plan_close(&self, id: &str, force: bool) -> Result<Plan, Complaint> {
        let chat = self.phone_chat(id)?;
        let busy = {
            let app = lock(&self.app);
            app.chats.is_working(&chat) || !app.chats.dialogs(&chat).is_empty()
        };
        if busy && !force {
            return Err(Complaint::Busy);
        }
        // Closing cancels any first message still waiting for this new chat.
        self.drop_new_chat_prompt(&chat);
        if busy {
            return Ok(Plan::ForceClose { chat });
        }
        Ok(Plan::Act {
            chat: chat.clone(),
            intent: Intent::CloseChat(chat),
            fallback: Fallback::Closed,
        })
    }

    /// Allocates a new chat and starts it in the background in `path`, queueing
    /// `text` as its first message (phone-new-chat S2, T2).
    ///
    /// `Intent::OpenNewChat` allocates the `new-N` chat and marks it Opening; the
    /// folder hint is the workspace's path so its chip names the workspace before
    /// its session row exists; the pending-folder table the executor consumes gets
    /// the same path; and `Intent::EnsureStarted` records the start and answers
    /// the `OpenProcess` command, rewritten to `OpenProcessBackground` so the
    /// host's foreground mark stays where the desktop had it (the same command
    /// `continue` emits). The first message is queued before the start is asked
    /// for, so the very first completion cannot race it. Both folds answer
    /// per-chat commands (an `OpenNewChat` fold can flush another chat's queued
    /// first message), and every one of them is delivered, like every other
    /// entry point.
    fn open_new_chat(
        &self,
        path: &str,
        text: &str,
        attachments: Vec<NewAttachment>,
        model: Option<NewModel>,
        effort: Option<String>,
    ) -> Result<Outcome, Complaint> {
        // Documents are written to the app-owned folder BEFORE any chat exists,
        // so a full or unavailable folder refuses without creating a chat and
        // whatever this request already wrote is removed again (phone-polish S7).
        let needs_store = attachments
            .iter()
            .any(|attachment| matches!(attachment, NewAttachment::Document { .. }));
        let store = if needs_store {
            Some(
                self.phone()
                    .attachments()
                    .ok_or(Complaint::StorageUnavailable)?,
            )
        } else {
            None
        };
        let mut stored: Vec<Option<PathBuf>> = Vec::with_capacity(attachments.len());
        let mut pruned: Vec<PathBuf> = Vec::new();
        let mut store_failure: Option<Complaint> = None;
        for attachment in &attachments {
            match attachment {
                NewAttachment::Image { .. } => stored.push(None),
                NewAttachment::Document {
                    document, bytes, ..
                } => {
                    let StoreOutcome {
                        result,
                        pruned: old,
                    } = store
                        .as_ref()
                        .expect("the store was resolved for every document")
                        .store(*document, bytes);
                    pruned.extend(old);
                    match result {
                        Ok(path) => stored.push(Some(path)),
                        Err(error) => {
                            store_failure = Some(store_complaint(error));
                            break;
                        }
                    }
                }
            }
        }
        if !pruned.is_empty() {
            self.images.drop_missing(&pruned);
        }
        let remove_stored = |stored: &[Option<PathBuf>]| {
            if let Some(store) = store.as_ref() {
                for path in stored.iter().flatten() {
                    let _ = store.remove(path);
                }
            }
        };
        if let Some(complaint) = store_failure {
            remove_stored(&stored);
            if !pruned.is_empty() {
                self.push_phone();
            }
            return Err(complaint);
        }

        let (view, folded_commands) = self.apply(gentle_app::Input::Intent(Intent::OpenNewChat));
        let Some(chat) = view.foreground_chat.as_deref().and_then(ChatId::of_text) else {
            remove_stored(&stored);
            self.deliver_chat_commands(folded_commands);
            return Err(Complaint::NotReady);
        };
        // The action's parse and `plan_new` already proved count and weight, and
        // the newly allocated chat holds nothing yet: attaching cannot refuse.
        // Keep the defensive cleanup for the impossible refusal anyway.
        let language = self.language();
        let mut attached_ids: Vec<String> = Vec::new();
        let mut attach_failure: Option<Complaint> = None;
        for (attachment, stored_path) in attachments.iter().zip(stored.iter()) {
            let placed = match attachment {
                NewAttachment::Image { name, mime, bytes } => self.images.attach_bytes_named(
                    language,
                    chat.as_str(),
                    name,
                    *mime,
                    bytes.clone(),
                ),
                NewAttachment::Document {
                    name,
                    document,
                    bytes,
                } => self.images.attach_document(
                    language,
                    chat.as_str(),
                    name,
                    *document,
                    stored_path.clone().expect("a stored document path"),
                    bytes.len() as u64,
                ),
            };
            match placed {
                Ok(id) => attached_ids.push(id),
                Err(error) => {
                    attach_failure = Some(attach_complaint(error));
                    break;
                }
            }
        }
        if let Some(complaint) = attach_failure {
            for id in &attached_ids {
                let _ = self.images.remove_from(chat.as_str(), id);
            }
            remove_stored(&stored);
            // No child was started and no prompt was queued: closing the freshly
            // allocated chat leaves no trace, and its command is not delivered.
            let _ = self.apply(gentle_app::Input::Intent(Intent::CloseChat(chat)));
            self.deliver_chat_commands(folded_commands);
            return Err(complaint);
        }
        self.queue_new_chat_prompt(&chat, text.to_owned());
        self.queue_new_options(&chat, model, effort);
        self.note_folder_hint(path, Some(chat.as_str()));
        lock(&self.folders).clone().set(chat.as_str(), path);
        let (_, start_commands) = self.apply(gentle_app::Input::Intent(Intent::EnsureStarted(
            chat.clone(),
        )));
        let mut commands = folded_commands;
        commands.extend(start_commands.into_iter().map(|command| match command {
            gentle_app::ChatCommand::OpenProcess { chat: named } if named == chat => {
                gentle_app::ChatCommand::OpenProcessBackground { chat: named }
            }
            other => other,
        }));
        self.push_phone();
        self.deliver_chat_commands(commands);
        Ok(Outcome::NewChat {
            chat: chat.as_str().to_owned(),
        })
    }

    /// The phone's queued prompt take or drop (pwa-parity S7): the chat must be
    /// open and the id must be one of its queued prompts right now.
    fn plan_queue_take(&self, id: &str, prompt: u32, drop: bool) -> Result<Plan, Complaint> {
        let chat = self.phone_chat(id)?;
        let queued = {
            let app = lock(&self.app);
            app.chats
                .queued_prompts(&chat)
                .into_iter()
                .any(|(queued, _)| queued == prompt)
        };
        if !queued {
            return Err(Complaint::NoQueuedPrompt);
        }
        Ok(Plan::QueueTake {
            chat,
            id: prompt,
            drop,
        })
    }

    /// Takes one queued prompt out of `chat`'s queue through the app's own
    /// `TakeQueuedPrompt` (pwa-parity S7): its text is answered, or discarded
    /// by a drop, and nothing is sent to the child.
    fn take_queued(&self, chat: &ChatId, id: u32, drop: bool) -> Result<Outcome, Complaint> {
        let text = {
            let app = lock(&self.app);
            app.chats
                .queued_prompts(chat)
                .into_iter()
                .find(|(queued, _)| *queued == id)
                .map(|(_, text)| text)
        };
        let Some(text) = text else {
            return Err(Complaint::NoQueuedPrompt);
        };
        let (_, commands) = self.apply(gentle_app::Input::Intent(Intent::TakeQueuedPrompt {
            chat: chat.clone(),
            id,
        }));
        self.push_phone();
        self.deliver_chat_commands(commands);
        if drop {
            return Ok(Outcome::Synced);
        }
        Ok(Outcome::QueuedTaken { text })
    }

    /// Renames `chat` through the desktop's own rule (pwa-parity S2).
    ///
    /// The chat id the phone holds resolves to its session file the same way
    /// the desktop's `rename_session` resolves it; a fresh chat whose file does
    /// not exist yet has nothing to rename and answers [`Complaint::NoSessionFile`].
    /// A working chat is refused BEFORE the desktop rule runs (the same
    /// [`Complaint::Working`] a stop answers with), so the phone gets a typed
    /// code. The desktop rule then does the write itself and, on a file it heals,
    /// closes the chat through [`PhoneClose`].
    fn rename_chat(&self, chat: &ChatId, name: &str) -> Result<Outcome, Complaint> {
        let session = ChatId::session_path_of(chat.as_str()).ok_or(Complaint::NoSessionFile)?;
        if crate::chat_rename::WorkingChats::is_working(self, session) {
            return Err(Complaint::Working);
        }
        let renamed = crate::chat_rename::rename(
            self,
            &gentle_backend::session_rename::DiskFiles,
            self,
            &PhoneClose(self),
            chat.as_str(),
            name,
        );
        if !renamed.written {
            // The rule refused after its own recheck: a chat that started a turn
            // in that gap is the honest 423, anything else is the disk's refusal.
            if crate::chat_rename::WorkingChats::is_working(self, session) {
                return Err(Complaint::Working);
            }
            return Err(Complaint::WriteFailed);
        }
        // The title follows the session list: ask for the pass that reads the
        // name back, exactly as the desktop command does.
        let _ = self.apply(gentle_app::Input::Intent(Intent::RefreshSessions));
        self.push_phone();
        Ok(Outcome::Renamed)
    }

    /// Creates a workspace folder from the phone (pwa-parity S5).
    ///
    /// The desktop's own "Create a new folder" rule does the work: the name is
    /// checked with `folder_name::check` and `new_folder::create_under` makes
    /// `<parent>/<name>` (never overwriting: an empty folder of that name is
    /// taken, a non-empty one or a file is refused), with the parent either the
    /// known workspace the phone named by its opaque id or the user's home
    /// folder when it named none. The folder is then added to the app's workspaces
    /// (`remember_workspace`), and the answer carries the new workspace's opaque
    /// id and the label the sidebar draws - never its path. No chat is allocated
    /// on the computer: the phone starts its own new chat through `POST api/new`
    /// with that id.
    fn create_workspace(&self, parent: Option<&str>, name: &str) -> Result<Outcome, Complaint> {
        let language = self.language();
        let name =
            crate::folder_name::check(language, name).map_err(|_| Complaint::WorkspaceName)?;
        let parent = match parent {
            Some(path) => std::path::PathBuf::from(path),
            None => gentle_backend::home::HomeEnv::from_process()
                .user_home
                .ok_or(Complaint::WorkspaceFailed)?,
        };
        let target = match crate::new_folder::create_under(language, &parent, &name) {
            Ok(target) => target,
            Err(_) => {
                // create_under refused: an existing non-empty folder or a file of
                // that name is the conflict; anything else is the disk's failure.
                let exists = parent.join(&name).exists();
                return Err(if exists {
                    Complaint::WorkspaceExists
                } else {
                    Complaint::WorkspaceFailed
                });
            }
        };
        let canonical = crate::workspace::remember_workspace(self, &target.to_string_lossy());
        let key = gentle_runtime::app_config::folder_key(&canonical);
        let id = workspace::id_of(&key).ok_or(Complaint::WorkspaceFailed)?;
        let label = self
            .phone_workspaces()
            .into_iter()
            .find(|space| space.id == id)
            .map(|space| space.label)
            .unwrap_or_else(|| workspace::label(&name));
        self.push_phone();
        Ok(Outcome::Workspace { id, label })
    }

    /// Adopts an EXISTING folder as a workspace from the phone (pwa-parity S10,
    /// T10).
    ///
    /// The base is the known workspace the opaque id names, or the user's home
    /// folder when none is named; the target is the canonical base plus the
    /// validated relative subpath, and must stay under that base, exist and be a
    /// directory. The folder is added to the app's workspaces with the desktop's
    /// own `remember_workspace` (idempotent for a folder already there) and the
    /// answer carries only its opaque id and the sidebar's label - never a path.
    /// Unlike the desktop `workspace::adopt`, NO chat is opened or allocated and
    /// the desktop's foreground chat is not moved.
    fn adopt_workspace(
        &self,
        workspace: Option<&str>,
        relative: Option<&str>,
    ) -> Result<Outcome, Complaint> {
        let language = self.language();
        let base = match workspace {
            Some(id) => self
                .phone_workspace_path(id)
                .ok_or(Complaint::NoWorkspace)?,
            None => gentle_backend::home::HomeEnv::from_process()
                .user_home
                .ok_or(Complaint::NoWorkspace)?
                .to_string_lossy()
                .into_owned(),
        };
        let resolved =
            crate::phone::resolve_in(std::path::Path::new(&base), relative.unwrap_or_default())
                .ok_or(Complaint::NoWorkspace)?;
        // `resolve_in` already proved the target is an existing directory under
        // the canonical base; this is the desktop's own folder-status guard (for
        // a folder that vanished or stopped being a folder in the meantime). Its
        // reason is the sidebar's "not found" wording, so reuse the existing
        // bare 404 refusal rather than invent a second message for it.
        if gentle_runtime::app_config::workspace_status(&resolved.target, language)
            .reason()
            .is_some()
        {
            return Err(Complaint::NoWorkspace);
        }
        let canonical =
            crate::workspace::remember_workspace(self, &resolved.target.to_string_lossy());
        let key = gentle_runtime::app_config::folder_key(&canonical);
        let id = workspace::id_of(&key).ok_or(Complaint::WorkspaceFailed)?;
        let label = self
            .phone_workspaces()
            .into_iter()
            .find(|space| space.id == id)
            .map(|space| space.label)
            .unwrap_or_else(|| {
                let name = std::path::Path::new(&canonical)
                    .file_name()
                    .and_then(|segment| segment.to_str())
                    .unwrap_or_default();
                workspace::label(name)
            });
        self.push_phone();
        Ok(Outcome::Workspace { id, label })
    }

    /// Deletes `chat` through the desktop's own rule (pwa-parity S2).
    ///
    /// The file is the one the chat id resolves to; a fresh chat has none to
    /// delete and answers [`Complaint::NoSessionFile`], and a working chat is
    /// refused before anything is touched. Once the file is gone the chat is
    /// closed through the desktop's own Close chat, so the app (and the phone's
    /// inbox) keeps no chat open for a session that no longer exists, and the
    /// session list is refreshed like the desktop command does.
    fn delete_chat(&self, chat: &ChatId) -> Result<Outcome, Complaint> {
        let session = ChatId::session_path_of(chat.as_str()).ok_or(Complaint::NoSessionFile)?;
        if crate::chat_rename::WorkingChats::is_working(self, session) {
            return Err(Complaint::Working);
        }
        let deleted = crate::chat_delete::delete(
            self,
            &gentle_backend::session_delete::DiskRemovals,
            self,
            session,
            true,
        );
        if !deleted.removed {
            // Same rule as the rename: a chat that began working in the gap is
            // the honest 423, anything else is the disk's refusal.
            if crate::chat_rename::WorkingChats::is_working(self, session) {
                return Err(Complaint::Working);
            }
            return Err(Complaint::WriteFailed);
        }
        let (_view, commands) =
            self.apply(gentle_app::Input::Intent(Intent::CloseChat(chat.clone())));
        self.deliver_chat_commands(commands);
        let _ = self.apply(gentle_app::Input::Intent(Intent::RefreshSessions));
        self.push_phone();
        Ok(Outcome::Deleted)
    }

    /// A forced close of a busy chat (phone-new-chat S5, T2b): release the
    /// working mark through the app's expected-close fold so the desktop close
    /// intent's own guard admits the close, then replay that close and deliver
    /// its `CloseProcess` (and any queue release the freed slot earned).
    fn force_close_chat(&self, chat: &ChatId) -> Result<Outcome, Complaint> {
        let (_, released) = self.apply(gentle_app::Input::ChatClosed {
            chat: chat.clone(),
            expected: true,
        });
        let (_, closed) = self.apply(gentle_app::Input::Intent(Intent::CloseChat(chat.clone())));
        let did_close = closed.iter().any(|command| {
            matches!(
                command,
                gentle_app::ChatCommand::CloseProcess { chat: named } if named == chat
            )
        });
        if !did_close {
            return Err(Complaint::NoChat);
        }
        let mut commands = released;
        commands.extend(closed);
        self.push_phone();
        self.deliver_chat_commands(commands);
        Ok(Outcome::Closed {
            chat: chat.as_str().to_owned(),
        })
    }

    /// Queues a chat's first message (a new chat's, or the phone's send while
    /// the chat is restarted/opening) until it leaves Opening.
    pub(super) fn queue_new_chat_prompt(&self, chat: &ChatId, text: String) {
        lock(&self.phone_new_prompts).insert(chat.clone(), text);
    }

    /// Drops a queued first message, when its chat is closed.
    fn drop_new_chat_prompt(&self, chat: &ChatId) {
        lock(&self.phone_new_prompts).remove(chat);
        lock(&self.phone_new_options).remove(chat);
    }

    /// Queues the model and thinking level a new chat's first message named
    /// (pwa-parity S6), applied once its child is up and before the prompt.
    fn queue_new_options(&self, chat: &ChatId, model: Option<NewModel>, effort: Option<String>) {
        if model.is_none() && effort.is_none() {
            return;
        }
        lock(&self.phone_new_options).insert(chat.clone(), NewChatOptions { model, effort });
    }

    /// Takes what a new chat waited to apply; `None` when it named nothing.
    fn take_new_options(&self, chat: &ChatId) -> Option<NewChatOptions> {
        lock(&self.phone_new_options).remove(chat)
    }

    /// Delivers every queued first message whose chat has left Opening through
    /// the app's own `SendPromptTo` path, exactly once (removed under the same
    /// app-state lock that serialises folds). A message whose chat is still
    /// Opening stays; one whose chat closed is dropped; one that dies stays for
    /// a restart; one the reducer could not take right now (the chat is working
    /// or waiting) is put back for the next fold.
    pub(super) fn flush_new_chat_prompts(
        &self,
        state: &mut AppState,
        rekey: Option<(ChatId, ChatId)>,
    ) -> Vec<gentle_app::ChatCommand> {
        if let Some((from, to)) = rekey {
            let moved = state.chats.state(&to).is_some() && state.chats.state(&from).is_none();
            if moved {
                let mut options = lock(&self.phone_new_options);
                if let Some(pending) = options.remove(&from) {
                    options.entry(to.clone()).or_insert(pending);
                }
                let mut prompts = lock(&self.phone_new_prompts);
                if let Some(text) = prompts.remove(&from) {
                    prompts.entry(to).or_insert(text);
                }
            }
        }
        let ready: Vec<(ChatId, String)> = {
            let mut prompts = lock(&self.phone_new_prompts);
            let mut options = lock(&self.phone_new_options);
            let chats: Vec<ChatId> = prompts.keys().cloned().collect();
            let mut ready = Vec::new();
            for chat in chats {
                if state.chats.state(&chat).is_none() {
                    prompts.remove(&chat);
                    options.remove(&chat);
                    continue;
                }
                if state.chats.is_opening(&chat) || state.chats.is_ended(&chat) {
                    continue;
                }
                if let Some(text) = prompts.remove(&chat) {
                    ready.push((chat, text));
                }
            }
            ready
        };
        let mut commands = Vec::new();
        for (chat, text) in ready {
            // The model and thinking level the first message named go first
            // (pwa-parity S6): the child is up now, and the prompt below follows
            // in the same batch, after them.
            if let Some(options) = self.take_new_options(&chat) {
                if let Some(model) = options.model {
                    let (next, effects) = gentle_app::update_chats(
                        std::mem::take(state),
                        gentle_app::Input::Intent(gentle_app::Intent::SelectModelOf {
                            chat: chat.clone(),
                            provider: model.provider,
                            model_id: model.model_id,
                        }),
                    );
                    *state = next;
                    commands.extend(effects.chat_commands);
                }
                if let Some(effort) = options.effort {
                    let (next, effects) = gentle_app::update_chats(
                        std::mem::take(state),
                        gentle_app::Input::Intent(gentle_app::Intent::SelectThinkingLevelOf {
                            chat: chat.clone(),
                            level: effort,
                        }),
                    );
                    *state = next;
                    commands.extend(effects.chat_commands);
                }
            }
            let (next, effects) = gentle_app::update_chats(
                std::mem::take(state),
                gentle_app::Input::Intent(gentle_app::Intent::SendPromptTo {
                    chat: chat.clone(),
                    text: text.clone(),
                }),
            );
            *state = next;
            let sent = effects.chat_commands.iter().any(|command| {
                matches!(
                    command,
                    gentle_app::ChatCommand::Send { chat: named, rpc }
                        if named == &chat && rpc.prompt_text().is_some()
                )
            });
            let queued = state.chats.is_queued(&chat);
            if sent || queued {
                commands.extend(effects.chat_commands);
            } else if state.chats.state(&chat).is_some() && !state.chats.is_ended(&chat) {
                // The reducer refused it for now (working/queued): keep it for
                // the fold that frees the chat, never lose it and never duplicate.
                lock(&self.phone_new_prompts).insert(chat, text);
            }
        }
        commands
    }

    /// Whether this run could not start a child even if it asked: the launcher is
    /// not on this machine (the run's one fatal), or nothing would run the command
    /// the fold answers (a run whose setup step never armed the runner).
    ///
    /// Both are a FAILED SPAWN and not a cap: the computer has room and the session
    /// is there, and the phone is told the one thing that is true - the chat could
    /// not be started (phone-sessions S5).
    fn cannot_spawn(&self) -> bool {
        self.launcher_missing
            .load(std::sync::atomic::Ordering::SeqCst)
            || self.fatal().is_some()
            || lock(&self.chat_commands).is_none()
    }

    /// Whether the live cap would refuse one more child right now (phone-sessions
    /// S5), asked of the HOST's own rule rather than of a copy of it.
    ///
    /// `policy::admit` refuses only when the live count is at the cap AND every
    /// live child is protected - the foreground one, one running a turn, one still
    /// starting - so a refusal is exactly the state the S5 sentence describes from
    /// the phone's side: every chat busy. A chat that may be reaped is no refusal,
    /// because the host makes room for the continue the way it does for the
    /// desktop's own open.
    ///
    /// The WORKING cap (3) is not asked here, and that is a finding of T2, not an
    /// omission: `policy::admit` gates OPENING on the live cap alone, and
    /// `working_full` only gates STARTING A MODEL CALL - a decision the app's own
    /// reducer makes by QUEUEING the prompt (chat-concurrency-limits S4), never by
    /// refusing anything. So no open can be refused by the working cap, only the
    /// live cap has a complaint on this route, and the artboard's working-cap
    /// refusal frame is retired with it (phone-sessions S5, T2).
    ///
    /// The views are the app's replica of the host's slots: a chat this app holds,
    /// whose child was asked for (`is_started`) and is not gone (`is_ended`). It is
    /// a replica and not the host's map - a child the host reaped behind an
    /// expected close is still counted here - which can only make this check
    /// STRICTER, never laxer: a reaped child is idle, so it is unprotected, so the
    /// cap admits. What it can never do is answer 200 for an open the host then
    /// refuses, because every protected chat of this replica is one whose child is
    /// live in the host too.
    fn live_cap_refuses(&self, app: &AppState) -> bool {
        let now = Instant::now();
        let views: Vec<ChatView> = app
            .chats
            .ids()
            .into_iter()
            .filter(|chat| app.chats.is_started(chat) && !app.chats.is_ended(chat))
            .map(|chat| ChatView {
                key: key_of(chat),
                working: app.chats.is_working(chat),
                foreground: app.chats.foreground() == Some(chat),
                pending: app.chats.is_opening(chat),
                last_active: now,
            })
            .collect();
        policy::admit(&HostLimits::default(), &views).is_err()
    }

    /// The chat one id TEXT names, if the app has it OPEN: the same round trip the
    /// phone's snapshots use, so a chat the phone could read is a chat it can act
    /// on, and one it could not is the bare 404 everything unknown is.
    fn phone_chat(&self, id: &str) -> Result<ChatId, Complaint> {
        let app = lock(&self.app);
        let id = lock(&self.chat_aliases).resolve(id);
        let chat = ChatId::of_text(&id).ok_or(Complaint::NoChat)?;
        app.chats.state(&chat).ok_or(Complaint::NoChat)?;
        Ok(chat)
    }

    /// What the fold really did, read from the ONE chat's commands and from the
    /// state it produced - never from what was asked for.
    ///
    /// The plan read the app BEFORE the fold, and the fold is its own critical
    /// section (`AppStateHolder::apply`), so the two can disagree: a chat that
    /// closed in between answers no command at all, and its absence is invisible in
    /// the commands themselves. The state the fold produced is what settles it, and
    /// a chat that is gone there is the bare 404 an unknown chat is - for every
    /// action, never a `stopped:true` that stopped nothing and never a 409 about a
    /// chat that no longer exists (L13's verifier).
    fn outcome_of(
        &self,
        chat: &ChatId,
        commands: &[gentle_app::ChatCommand],
        fallback: Fallback,
    ) -> Result<Outcome, Complaint> {
        if fallback == Fallback::Closed {
            let closed = commands.iter().any(|command| {
                matches!(
                    command,
                    gentle_app::ChatCommand::CloseProcess { chat: named } if named == chat
                )
            });
            if closed {
                return Ok(Outcome::Closed {
                    chat: chat.as_str().to_owned(),
                });
            }
        }
        for command in commands {
            match command {
                gentle_app::ChatCommand::Send { chat: named, rpc }
                    if named == chat && rpc.prompt_text().is_some() =>
                {
                    return Ok(Outcome::Sent);
                }
                gentle_app::ChatCommand::Send {
                    chat: named,
                    rpc: gentle_core::rpc::RpcCommand::UiResponse { .. },
                } if named == chat => return Ok(Outcome::Answered),
                _ => {}
            }
        }
        // One lock, and the state the fold left: whether the chat is still there is
        // read here and nowhere earlier, which is the whole point of the re-check.
        let app = lock(&self.app);
        if app.chats.state(chat).is_none() {
            return Err(Complaint::NoChat);
        }
        match fallback {
            // A prompt no command carries is a prompt the queue took, and the chat
            // says so; anything else means the reducer refused a prompt these
            // checks said it could take.
            Fallback::Queued => {
                if app.chats.is_queued(chat) {
                    Ok(Outcome::Queued)
                } else {
                    Err(Complaint::Busy)
                }
            }
            Fallback::Stopped => Ok(Outcome::Stopped),
            Fallback::Accepted => Ok(Outcome::Synced),
            // The agent stop answers `Stopped` only when the fold really asked
            // that chat's child to cancel one helper (pwa-parity S1): the rule
            // is the reducer's, read off its own command.
            Fallback::HelperStopped => {
                let stopped = commands.iter().any(|command| {
                    matches!(
                        command,
                        gentle_app::ChatCommand::StopHelper { chat: named, .. } if named == chat
                    )
                });
                if stopped {
                    Ok(Outcome::Stopped)
                } else {
                    Ok(Outcome::Idle)
                }
            }
            Fallback::Idle => Ok(Outcome::Idle),
            Fallback::Stale => Err(Complaint::StaleDialog),
            // A continue IS its open command (phone-sessions S4): the fold answers
            // `OpenProcessBackground` when the chat had to be started, and nothing
            // at all when the app already held it with a live child. That absence
            // is the answer, never a failure - it is the idempotence the phone's
            // two taps rest on. The BACKGROUND variant is the one this route
            // emits, and it is the only one that answers here: a foreground open
            // is the desktop's click, never this action's.
            Fallback::Continue => {
                let started = commands.iter().any(|command| {
                    matches!(
                        command,
                        gentle_app::ChatCommand::OpenProcessBackground { chat: named }
                            if named == chat
                    )
                });
                Ok(Outcome::Continued {
                    chat: chat.as_str().to_owned(),
                    open: if started {
                        Open::Opened
                    } else {
                        Open::AlreadyOpen
                    },
                })
            }
            Fallback::Closed => {
                if app.chats.is_working(chat) {
                    Err(Complaint::Busy)
                } else {
                    Err(Complaint::NoChat)
                }
            }
        }
    }

    /// Pushes the slice after one of the phone's actions, exactly as the phone's
    /// own reads push theirs (`PhonePush`). Nothing is pushed before it is armed,
    /// which is a run with no window.
    fn push_phone(&self) {
        let push = lock(&self.phone_push).clone();
        if let Some(push) = push {
            push();
        }
    }

    /// The snapshot one phone topic carries right now (phone-access S4, T2).
    ///
    /// Built from the app's FULL state - every chat it has open, not the one the
    /// window shows - under the state's own lock, on whatever thread asked (the
    /// phone's publisher, or the thread of a stream that just opened). `None` for
    /// a topic the app does not hold: an unknown chat id, an agent that is not in
    /// that chat's list.
    pub fn phone_snapshot(&self, topic: &Topic) -> Option<String> {
        let topic = match topic {
            Topic::Inbox => Topic::Inbox,
            Topic::Chat(id) => Topic::Chat(lock(&self.chat_aliases).resolve(id)),
            Topic::Agent { chat, agent } => Topic::Agent {
                chat: lock(&self.chat_aliases).resolve(chat),
                agent: agent.clone(),
            },
        };
        // The profile view is the shell's, keyed by the chat's final id; it is
        // read before the app-state lock, like every other shell read, and only
        // the chat topic carries one (pwa-parity S11, T13c).
        let profile = match &topic {
            Topic::Chat(id) => self.phone_chat_profile_for(id),
            _ => None,
        };
        let app = lock(&self.app);
        crate::phone::snapshot(&app, &self.images, profile.as_ref(), &topic)
    }

    /// The stored sessions the phone may list (phone-sessions S1, S8): the app's
    /// own session index without the chats it holds OPEN, each placed in the
    /// workspace the sidebar's own grouping puts it in, and the language this run
    /// words the phone's chrome in.
    ///
    /// A chat is open when the app has a `ChatState` for it, which is the same
    /// round trip the sidebar's rows and the phone's inbox make
    /// ([`ChatId::of_session`]): a session listed in the inbox keeps its card
    /// there and is never listed a second time here.
    ///
    /// The grouping, the workspace key and the workspace label are the runtime's
    /// ([`gentle_runtime::workspaces::build`]), the same rule the sidebar draws
    /// its headers with, so two folders that share a name are two workspaces here
    /// exactly when they are two there. The title is cut by the SIDEBAR's own rule
    /// ([`crate::sessions::view::row_title`]): no path of any kind leaves this
    /// function, and a workspace travels as its key and its label.
    fn phone_saved_index(&self) -> SavedIndexView {
        // The config is read before the app's own lock is taken, as the sidebar's
        // tree builds it.
        let config = self.config_snapshot().config.clone();
        let app = lock(&self.app);
        let list = workspaces::build(&config, &app.sessions);
        // Where each session sits, by its index in the app's list: the same order
        // the workspace list points into.
        let mut places: Vec<Option<(String, String)>> = vec![None; app.sessions.len()];
        for space in &list.workspaces {
            let label = workspace::label(&space.label);
            for index in &space.sessions {
                if let Some(slot) = places.get_mut(*index) {
                    *slot = Some((space.key.clone(), label.clone()));
                }
            }
        }
        let sessions: Vec<SavedSession> = app
            .sessions
            .iter()
            .enumerate()
            .filter(|(_index, session)| {
                app.chats
                    .state(&ChatId::of_session(&session.path))
                    .is_none()
            })
            .map(|(index, session)| SavedSession {
                path: session.path.clone(),
                title: crate::sessions::view::row_title(session),
                workspace: places[index].as_ref().map(|(_key, label)| label.clone()),
                workspace_key: places[index].as_ref().map(|(key, _label)| key.clone()),
                modified_ms: session.modified_ms,
                message_count: session.message_count,
            })
            .collect();
        SavedIndexView {
            sessions,
            language: app.language(),
        }
    }

    /// The session-file seam of this run, as the phone's reader takes it (S2): the
    /// store the Profile tab's binding half confines against, and the opener the
    /// phone's reader measures and reads ONE handle with.
    ///
    /// The opener is this module's own `File::open` and not the text reader the
    /// Profile tab arms: a stored session is opened ONCE, its cap measured on that
    /// handle and its transcript read from that same handle, so the bytes the phone
    /// draws are the bytes of the file that was confined and measured (T1 hardening
    /// A1). The STORE stays the one both readers must stay inside.
    fn phone_saved_files(&self) -> Option<Files> {
        let armed = lock(&self.session_files).clone()?;
        Some(Files {
            open: Arc::new(|path: &std::path::Path| {
                std::fs::File::open(path)
                    .map(Some)
                    .map_err(|error| error.to_string())
            }),
            store: armed.store,
        })
    }

    /// Installs what pushes the slice once a phone read answers. Armed with the
    /// window's emit step; before it exists the read still lands in the service's
    /// cache and the next push carries it.
    pub fn arm_phone_push(&self, push: super::PhonePush) {
        *lock(&self.phone_push) = Some(push);
    }

    /// The phone service of this run, cloned out so no lock is held while the
    /// server starts, stops or is read.
    pub fn phone(&self) -> Arc<crate::phone::Service> {
        Arc::clone(&lock(&self.phone))
    }

    /// The service a test drives, instead of the one this run built from the
    /// environment: nothing of a test starts a real CLI or opens a real port.
    /// Its phone folder becomes the hub/agent settings folder as well.
    pub fn set_phone_service(&self, service: Arc<crate::phone::Service>) {
        *lock(&self.hub_dir) = service.dir().map(Path::to_path_buf);
        *lock(&self.phone) = service;
    }

    /// The transport the hub AddMachine probe uses (phone-hub T5b), replacing
    /// the production reqwest forwarder; tests name a stub so no test reaches
    /// the network.
    pub fn set_hub_forwarder(&self, forwarder: Arc<dyn HubForwarder>) {
        *lock(&self.hub_forwarder) = Some(forwarder);
    }

    /// Turn the phone's access on or off (S2): the config edit first, then the
    /// server's own start or stop. Answers the re-emitted slice, which already
    /// says whether the port is open.
    pub fn set_phone_access(&self, on: bool) -> ViewState {
        self.update_config(|config| config.set_phone_access(on));
        // Starting twice is a no-op, so this runs whether or not the config
        // moved: a switch that is already on must still recover from a start
        // that failed the last time.
        self.apply_phone_switch();
        self.push_view()
    }

    /// Turn the phone's Web Push routes and subscription store on or off
    /// (web-push S3, T3). The config setter exists here with no UI (that is
    /// T5); the running service's shared flag moves in the same answer, so the
    /// push routes stop (or start) accepting without a restart.
    pub fn set_phone_push(&self, on: bool) -> ViewState {
        self.update_config(|config| config.set_phone_push(on));
        let enabled = self.config_snapshot().config.phone_push;
        self.phone().set_push(enabled);
        self.push_view()
    }

    /// Remove one stored push subscription from the Settings devices list
    /// (web-push T5): the store removes it directly, so no HTTP route is needed.
    /// The device is matched by its stable key, the fixed-vocabulary `label` and
    /// `created_at` that [`PhoneView::push_devices`] exposes - never by position,
    /// which a re-subscribe at the cap can shift between render and click. A key
    /// that matches no entry removes nothing and is not an error.
    pub fn remove_phone_push_device(&self, label: &str, created_at: f64) -> ViewState {
        if let Ok(store) = self.phone().push_store() {
            if let Ok(subscriptions) = store.subscriptions() {
                if let Some(entry) = subscriptions
                    .iter()
                    .find(|entry| entry.label == label && entry.created_at as f64 == created_at)
                {
                    let _ = store.unsubscribe(&entry.endpoint);
                }
            }
        }
        self.push_view()
    }

    /// Send one test notification through the push sender (web-push T5): kind
    /// `done` and the chat title `gentle-desk`, on a thread of its own so the
    /// window never waits on the network.
    pub fn test_phone_push(&self) -> ViewState {
        if self.config_snapshot().config.phone_push {
            self.phone().send_test_push();
        }
        self.push_view()
    }

    /// Read the machine again, now (T1b): the facts and the serve status, on a
    /// thread of their own. The slice this answers is the one the state already
    /// holds; what the read finds arrives as the push that carries it.
    pub fn recheck_phone_access(&self) -> ViewState {
        // A server that failed to start gets its second chance here too: the
        // user may have closed whatever held the port.
        self.apply_phone_switch();
        self.push_view()
    }

    /// Give the phone a new secret (S3, L7). Nothing is read: the serve entries
    /// the last read holds are still there, and the new prefix is what makes the
    /// published one stop matching - the steps come back in this same answer.
    pub fn rotate_phone_prefix(&self) -> ViewState {
        // The failure is the service's own: a secret that cannot be written
        // leaves the old one working and the section says nothing new.
        let _ = self.phone().rotate();
        self.push_view()
    }

    /// The first thing a run does with the switch (S2): when the config says on,
    /// the server opens at launch, exactly as the switch does - and a read of
    /// the machine starts beside it, so the section is worded by facts and not
    /// by a guess.
    pub fn start_phone_at_launch(&self) {
        self.apply_phone_switch();
    }

    /// Generate this machine's hub agent pairing token (phone-hub T5b): the T5a
    /// CSPRNG lifecycle, saved owner-only beside the prefix, then the slice is
    /// re-emitted with the token visible.
    pub fn generate_hub_agent_token(&self) -> ViewState {
        let language = self.language();
        let Some(dir) = self.hub_dir() else {
            return self.note_hub_error(hub_no_folder(language));
        };
        let token = match generate_agent_token() {
            Ok(token) => token,
            Err(_) => return self.note_hub_error(hub_token_generate_failed(language)),
        };
        match save_agent_token(&dir, &token) {
            Ok(()) => {
                // Keep a configured hub connection carrying the same token value
                // (phone-hub T4): the token is the one from hub-agent-token.
                if let Some(existing) = read_hub_client(&dir) {
                    let _ = save_hub_client_store(&dir, &existing.events_url, &token);
                }
                self.push_view()
            }
            Err(_) => self.note_hub_error(hub_token_save_failed(language)),
        }
    }

    /// Clear this machine's hub agent pairing token (phone-hub T5b): the agent
    /// entry point stops admitting the old token and the slice says `None`.
    /// A configured hub connection depends on that token, so it is cleared too.
    pub fn clear_hub_agent_token(&self) -> ViewState {
        let language = self.language();
        let Some(dir) = self.hub_dir() else {
            return self.note_hub_error(hub_no_folder(language));
        };
        match clear_agent_token(&dir) {
            Ok(()) => {
                let _ = clear_hub_client_store(&dir);
                self.push_view()
            }
            Err(_) => self.note_hub_error(hub_token_clear_failed(language)),
        }
    }

    /// Pair one hub machine (phone-hub T5b): validate synchronously, then probe
    /// `/hub/v1/api/ping` through the forwarder seam on a worker thread with the
    /// bounded timeout, and only on a confirmed `200` save it through the T5a
    /// directory store. Any refusal pushes a typed notice in the app's language
    /// and changes nothing on disk.
    pub fn add_hub_machine(&self, name: &str, base_url: &str, token: &str) -> ViewState {
        let language = self.language();
        let Some(dir) = self.hub_dir() else {
            return self.note_hub_error(hub_no_folder(language));
        };
        if let Err(error) = validate_machine_input(name, base_url, token) {
            return self.note_hub_error(hub_machine_error(language, error));
        }
        let forwarder = self
            .hub_forwarder()
            .unwrap_or_else(|| Arc::new(ReqwestForwarder::new()));
        let notices = Arc::clone(&self.hub_notices);
        let push = lock(&self.phone_push).clone();
        let name = name.to_owned();
        let base_url = base_url.to_owned();
        let token = token.to_owned();
        let spawned = std::thread::Builder::new()
            .name("hub-add-machine".to_owned())
            .spawn(move || {
                let probe =
                    |url: &str, secret: &str| probe_machine(forwarder.as_ref(), url, secret);
                let outcome = verify_machine(&base_url, &token, probe).and_then(|()| {
                    FileHubDirectory::new(dir.join(HUB_MACHINES_FILE))
                        .add_machine(&name, &base_url, &token)
                        .map(|_| ())
                });
                if let Err(error) = outcome {
                    lock(&notices).push(HubNotice {
                        level: gentle_app::NoticeLevel::Error,
                        text: hub_machine_error(language, error),
                    });
                }
                if let Some(push) = push {
                    push();
                }
            });
        if spawned.is_err() {
            return self.note_hub_error(hub_token_generate_failed(language));
        }
        self.push_view()
    }

    /// Unpair one hub machine by its opaque id (phone-hub T5b): remove its row
    /// through the T5a store and re-emit the slice. An invalid or unknown id
    /// pushes a typed notice and leaves the file untouched.
    pub fn remove_hub_machine(&self, id: &str) -> ViewState {
        let language = self.language();
        let Some(dir) = self.hub_dir() else {
            return self.note_hub_error(hub_no_folder(language));
        };
        let Ok(machine_id) = MachineId::parse(id) else {
            return self.note_hub_error(hub_machine_error(
                language,
                HubMachinesError::UnknownMachine,
            ));
        };
        match FileHubDirectory::new(dir.join(HUB_MACHINES_FILE)).remove_machine(&machine_id) {
            Ok(()) => self.push_view(),
            Err(error) => self.note_hub_error(hub_machine_error(language, error)),
        }
    }

    /// Connect this machine to a hub as an agent (phone-hub T4): validate the
    /// events URL and copy this machine's own pairing token into the owner-only
    /// `hub-client.json`, then re-emit the slice. Any refusal pushes a localized
    /// typed notice and leaves storage untouched.
    pub fn save_hub_client(&self, events_url: &str) -> ViewState {
        let language = self.language();
        let Some(dir) = self.hub_dir() else {
            return self.note_hub_error(hub_no_folder(language));
        };
        match connect_hub_client(&dir, events_url.trim()) {
            Ok(()) => self.push_view(),
            Err(error) => self.note_hub_error(hub_client_error(language, error)),
        }
    }

    /// Disconnect this machine from its hub (phone-hub T4): remove the
    /// owner-only `hub-client.json` and re-emit the slice. Clearing an absent
    /// connection is a successful no-op.
    pub fn clear_hub_client(&self) -> ViewState {
        let language = self.language();
        let Some(dir) = self.hub_dir() else {
            return self.note_hub_error(hub_no_folder(language));
        };
        match clear_hub_client_store(&dir) {
            Ok(()) => self.push_view(),
            Err(error) => self.note_hub_error(hub_client_error(language, error)),
        }
    }

    /// The slice's phone part, from the switch the config holds and what the
    /// service is doing.
    pub fn phone_view(&self) -> PhoneView {
        let on = self.config_snapshot().config.phone_access;
        let push = self.config_snapshot().config.phone_push;
        let mut view = self.phone().view(on);
        view.push = push;
        if let Some(dir) = self.hub_dir() {
            view.hub_agent_token = read_agent_token(&dir).map(|token| token.expose().to_owned());
            view.hub_machines = hub_machine_views(&dir);
            let hub_client = read_hub_client(&dir);
            view.hub_client_connected = hub_client.is_some();
            view.hub_client_url = hub_client.map(|client| client.events_url);
        } else {
            view.hub_agent_token = None;
            view.hub_machines = Vec::new();
            view.hub_client_connected = false;
            view.hub_client_url = None;
        }
        view
    }

    /// The phone folder the hub settings live in, `None` until a phone service
    /// is armed (production arms it at startup; tests through `set_phone_service`).
    fn hub_dir(&self) -> Option<std::path::PathBuf> {
        lock(&self.hub_dir).clone()
    }

    /// The hub probe transport: the test stub when one was installed, else the
    /// app's blocking reqwest forwarder.
    fn hub_forwarder(&self) -> Option<Arc<dyn HubForwarder>> {
        lock(&self.hub_forwarder).clone()
    }

    /// Push one typed notice in the app's language and answer the slice with it.
    fn note_hub_error(&self, text: String) -> ViewState {
        {
            let mut app = lock(&self.app);
            app.push_shell_notice(gentle_app::NoticeLevel::Error, text);
        }
        self.push_view()
    }

    /// Start or stop the server to match the saved switch, and start the read
    /// that words the section when it is on. Also carries the saved Web Push
    /// flag to the service so the push routes answer the config the user has
    /// (web-push S3, T3).
    fn apply_phone_switch(&self) {
        let config = self.config_snapshot().config.clone();
        let on = config.phone_access;
        let phone = self.phone();
        phone.set_push(config.phone_push);
        if on {
            // The reason a start failed is inside the service, and the next view
            // carries it.
            let _ = phone.start();
            self.start_phone_read();
        } else {
            phone.stop();
        }
    }

    /// One read of the machine, off this thread and with no lock held.
    fn start_phone_read(&self) {
        let phone = self.phone();
        let push = lock(&self.phone_push).clone();
        std::thread::spawn(move || {
            phone.refresh();
            if let Some(push) = push {
                push();
            }
        });
    }
}

/// One machine summary read from the hub directory for the desktop Settings
/// view: no token ever enters it, and an unreadable file reads as an empty list.
fn hub_machine_views(dir: &Path) -> Vec<PhoneHubMachineView> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    FileHubDirectory::new(dir.join(HUB_MACHINES_FILE))
        .desktop_rows(now)
        .unwrap_or_default()
        .into_iter()
        .map(|machine| PhoneHubMachineView {
            id: machine.id.as_str().to_owned(),
            name: machine.name,
            base_url: machine.base_url,
            online: machine.online,
            last_seen: machine.last_seen.map(|seen| seen as f64),
        })
        .collect()
}

fn hub_no_folder(language: Language) -> String {
    match language {
        Language::En => "No phone folder is configured for the hub settings.".to_owned(),
        Language::Es => "No hay una carpeta del teléfono para los ajustes del hub.".to_owned(),
    }
}

fn hub_token_generate_failed(language: Language) -> String {
    match language {
        Language::En => "The agent token could not be generated.".to_owned(),
        Language::Es => "No se pudo generar el token del agente.".to_owned(),
    }
}

fn hub_token_save_failed(language: Language) -> String {
    match language {
        Language::En => "The agent token could not be saved.".to_owned(),
        Language::Es => "No se pudo guardar el token del agente.".to_owned(),
    }
}

fn hub_token_clear_failed(language: Language) -> String {
    match language {
        Language::En => "The agent token could not be cleared.".to_owned(),
        Language::Es => "No se pudo borrar el token del agente.".to_owned(),
    }
}

fn hub_client_error(language: Language, error: HubClientError) -> String {
    match language {
        Language::En => match error {
            HubClientError::InvalidUrl => {
                "The hub events URL must be an https address ending in /hub-events/v1/moment."
                    .to_owned()
            }
            HubClientError::InvalidToken => "The pairing token is invalid.".to_owned(),
            HubClientError::MissingToken => {
                "Generate this computer's pairing token first.".to_owned()
            }
            HubClientError::FileInvalid => {
                "The saved hub connection is invalid; clear it and save again.".to_owned()
            }
            HubClientError::FileUnreadable => {
                "The saved hub connection could not be read.".to_owned()
            }
            HubClientError::WriteFailed => "The hub connection could not be saved.".to_owned(),
        },
        Language::Es => match error {
            HubClientError::InvalidUrl => {
                "La URL de eventos del hub debe ser una dirección https terminada en /hub-events/v1/moment."
                    .to_owned()
            }
            HubClientError::InvalidToken => "El token de emparejamiento no es válido.".to_owned(),
            HubClientError::MissingToken => {
                "Primero genera el token de emparejamiento de esta computadora.".to_owned()
            }
            HubClientError::FileInvalid => {
                "La conexión guardada con el hub no es válida; bórrala y vuelve a guardarla."
                    .to_owned()
            }
            HubClientError::FileUnreadable => {
                "No se pudo leer la conexión guardada con el hub.".to_owned()
            }
            HubClientError::WriteFailed => {
                "No se pudo guardar la conexión con el hub.".to_owned()
            }
        },
    }
}

fn hub_machine_error(language: Language, error: HubMachinesError) -> String {
    match language {
        Language::En => match error {
            HubMachinesError::InvalidName => "The machine name is empty or invalid.",
            HubMachinesError::InvalidBaseUrl => "The machine address must be an https origin.",
            HubMachinesError::InvalidToken => "The pairing token is not valid.",
            HubMachinesError::DuplicateHost => "A machine with this address is already paired.",
            HubMachinesError::UnknownMachine => "That machine is not paired.",
            HubMachinesError::TooManyMachines => {
                "The maximum number of paired machines was reached."
            }
            HubMachinesError::ProbeFailed => "The machine did not answer the check.",
            HubMachinesError::FileInvalid => "The hub machines file is not valid.",
            HubMachinesError::FileUnreadable => "The hub machines file could not be read.",
            HubMachinesError::StoreUnavailable => "No phone folder is configured.",
            HubMachinesError::WriteFailed => "The hub machines file could not be written.",
            HubMachinesError::RandomUnavailable => {
                "The operating system random source is unavailable."
            }
        },
        Language::Es => match error {
            HubMachinesError::InvalidName => "El nombre de la máquina está vacío o no es válido.",
            HubMachinesError::InvalidBaseUrl => {
                "La dirección de la máquina debe ser un origen https."
            }
            HubMachinesError::InvalidToken => "El token de emparejamiento no es válido.",
            HubMachinesError::DuplicateHost => "Ya hay una máquina emparejada con esta dirección.",
            HubMachinesError::UnknownMachine => "Esa máquina no está emparejada.",
            HubMachinesError::TooManyMachines => "Se alcanzó el máximo de máquinas emparejadas.",
            HubMachinesError::ProbeFailed => "La máquina no respondió a la comprobación.",
            HubMachinesError::FileInvalid => "El archivo de máquinas del hub no es válido.",
            HubMachinesError::FileUnreadable => "No se pudo leer el archivo de máquinas del hub.",
            HubMachinesError::StoreUnavailable => "No hay una carpeta del teléfono configurada.",
            HubMachinesError::WriteFailed => "No se pudo escribir el archivo de máquinas del hub.",
            HubMachinesError::RandomUnavailable => {
                "La fuente aleatoria del sistema operativo no está disponible."
            }
        },
    }
    .to_owned()
}

/// The host key of one chat, as `gentle_runtime::chat_keys` builds it: a stored
/// chat's key is its session file, which is the only key this side needs (a chat
/// with no session yet answers no session path, and the live cap's decision does
/// not depend on which key a victim has).
/// The complaint one message-attachment cap refusal answers with.
fn attach_complaint(error: AttachError) -> Complaint {
    match error {
        AttachError::Count => Complaint::AttachmentCap,
        AttachError::Weight => Complaint::AttachmentTooLarge,
    }
}

/// The complaint one app-owned attachment folder refusal answers with.
fn store_complaint(error: crate::phone::AttachmentError) -> Complaint {
    match error {
        crate::phone::AttachmentError::Full => Complaint::StorageFull,
        crate::phone::AttachmentError::Unavailable => Complaint::StorageUnavailable,
    }
}

fn key_of(chat: &ChatId) -> ChatKey {
    match chat.session_path() {
        Some(path) => ChatKey::Saved(std::path::PathBuf::from(path)),
        None => ChatKey::new_chat(),
    }
}

/// The id of one pending question, read the way `crates/app` reads it: the four
/// kinds carry the id the child gave them, and `crates/app` keeps that one rule.
fn dialog_id(dialog: &Dialog) -> &str {
    match dialog {
        Dialog::Select { id, .. }
        | Dialog::Confirm { id, .. }
        | Dialog::Input { id, .. }
        | Dialog::Editor { id, .. } => id,
    }
}

/// Whether `answer` is the shape the question `asked` takes (phone-access T4).
///
/// Yes/No is a confirm's answer, and a value is what a select option, a typed line
/// and an edited text answer. `Cancelled` is taken by every kind, because every
/// dialog of the desktop has a way out - Escape, Cancel, the dialog's own close -
/// and the extension decides what that means.
fn takes(asked: &Dialog, answer: &UiAnswer) -> bool {
    matches!(
        (asked, answer),
        (Dialog::Confirm { .. }, UiAnswer::Confirmed(_))
            | (
                Dialog::Select { .. } | Dialog::Input { .. } | Dialog::Editor { .. },
                UiAnswer::Value(_)
            )
            | (_, UiAnswer::Cancelled)
    )
}

fn is_settings_action(action: &Action) -> bool {
    matches!(
        action,
        Action::ImportSettings { .. }
            | Action::SetTheme { .. }
            | Action::SetFont { .. }
            | Action::SetLanguage { .. }
            | Action::SetNotifications { .. }
            | Action::SetTerminalPrefs { .. }
            | Action::ResetTerminalPrefs
            | Action::SetEditorPrefs { .. }
            | Action::ResetEditorPrefs
            | Action::SetPush { .. }
            | Action::RemovePushDevice { .. }
            | Action::TestPush
    )
}

#[cfg(test)]
mod tests {
    //! What one action answers, read from the state the fold produced (phone-access
    //! S6 P2, T4; L13's verifier).
    //!
    //! The plan reads the app before the fold and the fold runs under the app's own
    //! lock, so the two can disagree: a chat that closed in between answers no
    //! command at all, exactly like a chat that had something to cancel. The answer
    //! is therefore read from the fold's OWN state, and a chat that is gone there is
    //! the bare 404 an unknown chat is - for every chat action, never a
    //! `stopped:true` that stopped nothing and never a 409 about a chat that does
    //! not exist.

    use super::*;
    use gentle_app::Input;

    const FIRST: &str = "/sessions/phone-first.jsonl";
    const SECOND: &str = "/sessions/phone-second.jsonl";

    /// A holder with `FIRST` open and confirmed.
    fn opened() -> (AppStateHolder, ChatId) {
        let holder = AppStateHolder::default();
        let chat = ChatId::of_session(FIRST);
        holder.fold_input(Input::Intent(gentle_app::Intent::OpenChat(chat.clone())));
        holder.fold_input(Input::ChatOpened { chat: chat.clone() });
        (holder, chat)
    }

    #[test]
    fn a_chat_gone_when_the_fold_answers_is_the_bare_404_for_all_three() {
        let (holder, chat) = opened();
        // The window closes the chat: the plan of an action that already ran saw it
        // open, and the fold answered nothing.
        holder.fold_input(Input::Intent(gentle_app::Intent::CloseChat(chat.clone())));

        for fallback in [
            Fallback::Queued,
            Fallback::Stopped,
            Fallback::Idle,
            Fallback::Stale,
        ] {
            assert_eq!(
                holder.outcome_of(&chat, &[], fallback),
                Err(Complaint::NoChat),
                "{fallback:?} of a chat that is gone"
            );
        }
        assert_eq!(Complaint::NoChat.refusal().status(), 404);
        assert_eq!(Complaint::NoChat.refusal().reason(), "not found");
    }

    #[test]
    fn a_chat_that_is_still_there_keeps_the_answer_its_fold_deserves() {
        // The rule above must not turn a chat that IS there into a 404: the three
        // answers a fold with no command keeps are the ones the plan already
        // established.
        let holder = AppStateHolder::default();
        let first = ChatId::of_session(FIRST);
        let second = ChatId::of_session(SECOND);
        for chat in [&first, &second] {
            holder.fold_input(Input::Intent(gentle_app::Intent::OpenChat(chat.clone())));
            holder.fold_input(Input::ChatOpened { chat: chat.clone() });
        }
        // One working slot, taken by the first chat: a prompt for the second waits.
        holder.fold_input(gentle_app::Input::SetWorkingCap(1));
        holder.fold_input(gentle_app::Input::ChatEvent {
            chat: first.clone(),
            event: gentle_core::rpc::RpcEvent::AgentStart,
        });
        let (_, commands) = holder.apply(gentle_app::Input::Intent(
            gentle_app::Intent::SendPromptTo {
                chat: second.clone(),
                text: "esperá tu turno".to_owned(),
            },
        ));
        assert!(
            commands.is_empty(),
            "the slot is taken, so nothing goes out"
        );

        assert_eq!(
            holder.outcome_of(&second, &[], Fallback::Queued),
            Ok(Outcome::Queued)
        );
        assert_eq!(
            holder.outcome_of(&second, &[], Fallback::Idle),
            Ok(Outcome::Idle)
        );
        assert_eq!(
            holder.outcome_of(&second, &[], Fallback::Stale),
            Err(Complaint::StaleDialog)
        );
    }
}
