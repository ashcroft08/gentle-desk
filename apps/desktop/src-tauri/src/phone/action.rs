//! The actions of phase 2 (phone-access S6 P2, T4) and of the history
//! (phone-sessions S4): send a prompt, stop a turn, answer a question, and open a
//! STORED session as a chat on the computer - and the closed set is the whole of
//! what the phone may change.
//!
//! An action is not an RPC. Each of the four names ONE reducer intent the desktop
//! already uses, through [`Actor`], and nothing of the child's protocol travels to
//! the phone: there is no route here that says a command name, no field that
//! carries one, and no path that could EDIT a profile (the closed profile actions
//! only read, apply and confirm with a token held Rust-side), a credential, a
//! file, a terminal, the switch or the secret prefix. The safe settings actions (pwa-parity
//! S11, T13a) are the one deliberate config surface: they parse the desktop's own
//! fields strictly and reuse its config/phone rules, and none reaches phone access
//! or prefix rotation. A new action is a new variant
//! of [`Action`] and a new route, never a parameter of an existing one.
//!
//! What each of them MEANS is the app's own answer, never a copy of it: the actor
//! is the bridge (`bridge::phone`), which folds the same intent the composer, the
//! Stop button, the dialog answer and the sidebar's own row produce - the `S7`
//! queue included - and answers what happened from the state it produced. So the
//! phone cannot make a chat do anything the desktop could not, and an action that
//! the app refuses (an unknown chat, a chat mid-turn, a question that is no longer
//! waiting, a session the index does not hold, a cap with no room in it) changes
//! nothing and says why in its own status code.
//!
//! The body is small, strict and UTF-8, and its shape is one of four:
//!
//! - `{"chat":"…","text":"…"}` - at most [`MAX_TEXT_CHARS`] characters, and a text
//!   that is only spaces is refused;
//! - `{"chat":"…"}`;
//! - `{"chat":"…","dialog":"…","answer":{…}}`, where the answer is the desktop's
//!   own [`DialogAnswer`](crate::contract::DialogAnswer) shape and must match the
//!   kind of the question it answers;
//! - `{"id":"…"}` - the OPAQUE id a saved-session row carries (phone-sessions
//!   S1), and nothing else: a path written where an id goes is not refused here but
//!   by the app's own index, as the bare 404 it is for every unknown id.
//!
//! An unknown field, a missing one, a value of the wrong type and a field written
//! TWICE are all refused (400): the parse is `serde`'s with `deny_unknown_fields`,
//! which reads a second occurrence of a key as a field it has already taken - so
//! `{"chat":"a","chat":"b"}` is never one of the two.//!
//! The text is a composer's message, so it carries no control byte: a C0 control
//! other than `\n`, `\r` and `\t`, DEL and the C1 range are refused, because a NUL
//! that reached a chat's thread would be a byte no renderer draws and no reader can
//! delete. The same rule applies to the value an answer hands back.
//!
//! The answer to an action says what happened and nothing else - never the prompt,
//! never a chat's text: `{"ok":true,"queued":false}`, `{"ok":true,"stopped":true}`,
//! `{"ok":true}`, and for `continue` the chat it opened and which of the two it
//! was, `{"chat":"…","state":"opened"}` (phone-sessions S4: the phone needs an id
//! to send to afterwards). A refusal is the same one line of plain text every other
//! refusal of this server is.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::Deserialize;

use gentle_core::rpc::panel::ReviewScope;
use gentle_core::rpc::UiAnswer;

use crate::contract::{
    ApplyModeView, DialogAnswer, EditorPrefsView, FontSizeView, FontView, LanguageView,
    MarkdownModeView, NotificationsMode, TerminalCursorStyleView, TerminalPrefsView,
    TerminalRightClickView, TerminalShellView, ThemeView,
};
use crate::settings_commands::{self, SettingsFile};

use super::diagram::{DiagramTheme, MAX_SOURCE_CHARS};
use super::refusal::Refusal;
use super::settings::Settings;
use super::upload;
use crate::images::{DocumentType, Mime};

/// How many characters a prompt from the phone may carry. It is a composer's
/// message, not a document: the bound is what keeps one action from being a write
/// of any size, and it is counted in characters because that is what the phone
/// counts.
pub const MAX_TEXT_CHARS: usize = 4000;

/// How many actions the server may spend in a burst, before the refill of
/// [`ACTION_REFILL`] catches up. `0` in [`Limits`] means no bound at all; the
/// phone is one client, and a handful at once is a hand on a screen.
///
/// The budget is ONE cell for the whole server, not one per connection or per
/// peer: every connection of the bridge is this phone (`Access::budget`), so a
/// per-identity count would be a number nobody could name and a bound nobody could
/// hold. The phone is the identity.
///
/// [`Limits`]: super::server::Limits
pub const ACTION_BURST: u32 = 8;

/// How long one spent action takes to come back.
pub const ACTION_REFILL: Duration = Duration::from_millis(200);

/// Which of the four actions a route is. The route names it; the body never does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `POST /<prefix>/api/send`.
    Send,
    /// `POST /<prefix>/api/stop`.
    Stop,
    /// `POST /<prefix>/api/answer`.
    Answer,
    /// `POST /<prefix>/api/continue` (phone-sessions S4).
    Continue,
    /// `POST /<prefix>/api/new` (phone-new-chat S2, T2).
    New,
    /// `POST /<prefix>/api/close` (phone-new-chat S5, T2b).
    Close,
    /// `POST /<prefix>/api/agent/stop` (pwa-parity S1): stop the RUNNING agent
    /// (helper) `agent` of the chat `chat` names. One helper of that chat's
    /// child: the chat keeps running and its other agents are untouched.
    AgentStop,
    /// `POST /<prefix>/api/chat/rename` (pwa-parity S2): rename the open chat
    /// `chat` names to `name`, the desktop sidebar's own rename.
    ChatRename,
    /// `POST /<prefix>/api/chat/delete` (pwa-parity S2): delete the open chat
    /// `chat` names, the desktop sidebar's own delete; the chat is then closed.
    ChatDelete,
    /// `POST /<prefix>/api/workspace/create` (pwa-parity S5): make a folder
    /// inside a known workspace (or the home folder) and add it to the app's
    /// workspaces. Answers the new workspace's opaque id and label.
    WorkspaceCreate,
    /// `POST /<prefix>/api/workspace/adopt` (pwa-parity S10, T10): add an
    /// EXISTING folder, named by an opaque workspace id (or the home folder) and
    /// a relative subpath, to the app's workspaces. Answers its opaque id and
    /// label, never a path, and opens no chat.
    WorkspaceAdopt,
    /// `POST /<prefix>/api/chat/composer` (pwa-parity S6): ask one chat's child
    /// for its state, models and thinking levels.
    ChatComposer,
    /// `POST /<prefix>/api/chat/model` (pwa-parity S6): make one model the
    /// chat's model.
    ChatModel,
    /// `POST /<prefix>/api/chat/effort` (pwa-parity S6): set the chat's
    /// thinking level.
    ChatEffort,
    /// `POST /<prefix>/api/review/mode` (pwa-parity S9): ask one chat's child
    /// to change the receipt-driven-development switch, exactly as the
    /// desktop Revisión tab's switch does.
    ReviewMode,
    /// `POST /<prefix>/api/review/confirm` (pwa-parity S9): resend the pending
    /// review-mode change of one chat with its confirmation token.
    ReviewConfirm,
    /// `POST /<prefix>/api/profile/refresh` (pwa-parity S11, T13c): ask one
    /// chat's child for its profile configuration.
    ProfileRefresh,
    /// `POST /<prefix>/api/profile/apply` (pwa-parity S11, T13c): apply one
    /// profile to one chat, with no confirmation token on the first ask.
    ProfileApply,
    /// `POST /<prefix>/api/profile/confirm` (pwa-parity S11, T13c): resend that
    /// chat's pending apply with the token kept Rust-side.
    ProfileConfirm,
    /// `POST /<prefix>/api/queue/take` (pwa-parity S7): take one queued prompt
    /// out and answer its text.
    QueueTake,
    /// `POST /<prefix>/api/queue/drop` (pwa-parity S7): drop one queued prompt.
    QueueDrop,
    /// `POST /<prefix>/api/diagram` (pwa-parity S12, T14): render one D2 diagram
    /// on the computer through the installed D2 CLI, off the connection thread.
    Diagram,
    /// `POST /<prefix>/api/upload` (phone-attachments S3, S4, S5; T2, T3): attach
    /// one validated image or document to a chat's pending attachments.
    Upload,
    /// `POST /<prefix>/api/upload/remove` (phone-attachments S3, S4, S5; T2, T3):
    /// take one pending image or document back off that chat.
    UploadRemove,
    /// The safe settings actions of pwa-parity S11 (T13a): one path per change,
    /// each reusing the desktop's own config/phone rules.
    SettingsImport,
    SettingsTheme,
    SettingsFont,
    SettingsLanguage,
    SettingsNotifications,
    SettingsTerminal,
    SettingsTerminalReset,
    SettingsEditor,
    SettingsEditorReset,
    SettingsPush,
    SettingsPushRemove,
    SettingsPushTest,
}

/// One action the phone asked for, already parsed: the four shapes this module
/// documents and no other.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Send `text` to the chat `chat` names, as its composer would.
    Send { chat: String, text: String },
    /// Stop the turn of the chat `chat` names.
    Stop { chat: String },
    /// Answer the pending question `dialog` of the chat `chat` names, with the
    /// answer shape the child's protocol takes.
    Answer {
        chat: String,
        dialog: String,
        answer: UiAnswer,
    },
    /// Open the stored session the OPAQUE id `session` names as a chat on the
    /// computer, in the BACKGROUND (phone-sessions S4). The id is one a saved row
    /// carried; the session itself is resolved by the app's own index, and an id
    /// it does not hold answers the same bare 404 an unknown route does.
    Continue { session: String },
    /// Start a NEW chat in the known workspace the OPAQUE id `workspace` names,
    /// with its first message `text` (phone-new-chat S2, T2). The workspace is
    /// resolved by the app's own known-workspaces source; an id it does not hold
    /// is the same bare 404 an unknown route is.
    New {
        workspace: String,
        text: String,
        attachments: Vec<NewAttachment>,
        /// The model and thinking level the first message carries (pwa-parity
        /// S6); both applied once the new chat's child is up, before the prompt.
        model: Option<NewModel>,
        effort: Option<String>,
    },
    /// Close the chat `chat` names (phone-new-chat S5, T2b). `force` is the PWA's
    /// confirmation that a working chat (or one with a pending question) may be
    /// stopped and closed.
    Close { chat: String, force: bool },
    /// Stop the RUNNING agent (helper) `agent` of the chat `chat` names
    /// (pwa-parity S1), the desktop helper thread bar's stop square, spoken
    /// about one chat: the same rule the panel's stop follows, with the chat
    /// carried instead of read from the foreground.
    AgentStop { chat: String, agent: String },
    /// Rename the open chat `chat` names to `name` (pwa-parity S2): the desktop
    /// sidebar's rename, for the chat the phone's options sheet names. The name
    /// is trimmed and not blank; the rule that writes it is the desktop's own.
    ChatRename { chat: String, name: String },
    /// Delete the open chat `chat` names (pwa-parity S2): the desktop sidebar's
    /// delete, which removes the chat's session file; the chat is closed after
    /// it (the desktop's own Close chat) so the app keeps no chat open for a
    /// file that is gone.
    ChatDelete { chat: String },
    /// Create a workspace folder `name` inside the known workspace `workspace`
    /// (its opaque id), or inside the user's home folder when `workspace` is
    /// absent (pwa-parity S5). The desktop's "Create a new folder" rule makes the
    /// folder and the new workspace answers its opaque id and label, never a
    /// path.
    WorkspaceCreate {
        workspace: Option<String>,
        name: String,
    },
    /// Adopt an EXISTING folder as a workspace (pwa-parity S10, T10): the base
    /// is the known workspace `workspace` names by opaque id (or the user's home
    /// folder when absent), plus a normalized relative `path` inside it (None for
    /// the base itself). The folder is added to the config without opening a
    /// chat or moving the desktop's foreground; the answer carries only its
    /// opaque id and label.
    WorkspaceAdopt {
        workspace: Option<String>,
        path: Option<String>,
    },
    /// Ask the open chat `chat` names for its composer data (pwa-parity S6):
    /// its state, the models it offers and the thinking levels they support.
    ChatComposer { chat: String },
    /// Make `provider`/`model_id` the open chat's model (pwa-parity S6), the
    /// desktop's `SelectModel` for the chat the phone names.
    ChatModel {
        chat: String,
        provider: String,
        model_id: String,
    },
    /// Set the open chat's thinking level to `level` (pwa-parity S6), the
    /// desktop's `SelectThinkingLevel` for the chat the phone names.
    ChatEffort { chat: String, level: String },
    /// Ask the open chat `chat` names to change the receipt-driven-development
    /// switch (pwa-parity S9), the desktop's own review-mode change for the
    /// chat the phone names.
    ReviewMode {
        chat: String,
        enabled: bool,
        scope: ReviewScope,
    },
    /// Resend the confirmation-guarded review-mode change of the open chat
    /// `chat` names (pwa-parity S9): the token stays in that chat's panel.
    ReviewConfirm { chat: String },
    /// Ask the open chat `chat` names for its profile configuration (pwa-parity
    /// S11, T13c), the desktop Profile tab's own read.
    ProfileRefresh { chat: String },
    /// Apply one profile in one mode to the open chat `chat` names (pwa-parity
    /// S11, T13c), the desktop Profile tab's own apply with no token.
    ProfileApply {
        chat: String,
        profile: String,
        mode: ApplyModeView,
    },
    /// Resend that chat's pending profile apply with the token kept Rust-side
    /// (pwa-parity S11, T13c).
    ProfileConfirm { chat: String },
    /// Take the queued prompt `id` out of the open chat `chat` names and answer
    /// its text (pwa-parity S7): the desktop's own `TakeQueuedPrompt`.
    QueueTake { chat: String, id: u32 },
    /// Drop the queued prompt `id` of the open chat `chat` names (pwa-parity
    /// S7): the same take, its text discarded.
    QueueDrop { chat: String, id: u32 },
    /// Render one D2 diagram from `source` in `theme` (pwa-parity S12): the
    /// source already passed the strict body (not blank, at most
    /// [`MAX_SOURCE_CHARS`], no control byte other than `\n\r\t`). The cell
    /// renders it through the computer's installed D2 CLI and answers the SVG.
    Diagram { source: String, theme: DiagramTheme },
    /// Attach one image the phone uploaded to `chat`'s pending images
    /// (phone-attachments S3, S5; T2). The bytes already passed the strict
    /// base64 and magic-byte checks, and `name` is display text only.
    UploadImage {
        chat: String,
        name: String,
        mime: Mime,
        bytes: Vec<u8>,
    },
    /// Attach one document the phone uploaded to `chat`'s pending attachments
    /// (phone-attachments S4, S5; T3). The bytes passed the type and base64
    /// checks, and `name` is display text only.
    UploadDocument {
        chat: String,
        name: String,
        document: DocumentType,
        bytes: Vec<u8>,
    },
    /// Take one pending attachment `id` off `chat` (phone-attachments S3, S4,
    /// S5; T2, T3).
    RemoveImage { chat: String, id: String },
    /// Import one validated schema-1 safe settings document (pwa-parity S11,
    /// T13a): the desktop's own strict parse/apply rule, never touching
    /// workspaces, phone flags, window state or credentials.
    ImportSettings { file: SettingsFile },
    /// Choose the window's theme (pwa-parity S11, T13a), the desktop's own
    /// `SetTheme` config edit.
    SetTheme { theme: ThemeView },
    /// Choose the family and base text size (pwa-parity S11, T13a).
    SetFont {
        font: FontView,
        font_size: FontSizeView,
    },
    /// Choose the language, or clear the stored preference with `None`.
    SetLanguage { language: Option<LanguageView> },
    /// Choose when the app notifies (pwa-parity S11, T13a).
    SetNotifications { mode: NotificationsMode },
    /// Choose the Terminal preferences (pwa-parity S11, T13a).
    SetTerminalPrefs { prefs: TerminalPrefsView },
    /// Reset the Terminal preferences to their defaults.
    ResetTerminalPrefs,
    /// Choose the Files / Editor preferences (pwa-parity S11, T13a).
    SetEditorPrefs { prefs: EditorPrefsView },
    /// Reset the Files / Editor preferences to their defaults.
    ResetEditorPrefs,
    /// Turn the phone's Web Push flag on or off; never the phone access toggle.
    SetPush { enabled: bool },
    /// Remove one stored push device by its stable phone id.
    RemovePushDevice { id: String },
    /// Send one test push through the existing sender.
    TestPush,
}

/// One model a new chat's first message names (pwa-parity S6): the pair the
/// desktop's own `SelectModel` takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewModel {
    pub provider: String,
    pub model_id: String,
}

/// One attachment a new chat carries on its first request (phone-polish S7):
/// already validated by [`super::upload`] before the action reaches the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewAttachment {
    Image {
        name: String,
        mime: Mime,
        bytes: Vec<u8>,
    },
    Document {
        name: String,
        document: DocumentType,
        bytes: Vec<u8>,
    },
}

/// Which kind of attachment an upload answer names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadKind {
    Image,
    Document,
}

impl UploadKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Document => "document",
        }
    }
}

/// What an action did, as the answer says it. Never a value the phone sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The prompt went to that chat's child.
    Sent,
    /// The prompt waits for a working slot (S7) and goes out when one frees.
    Queued,
    /// The chat's turn was stopped - or its queued prompt was cancelled.
    Stopped,
    /// There was nothing to stop: a no-op, and not an error.
    Idle,
    /// The answer went to the child that asked.
    Answered,
    /// A stored session is a chat on the computer: `chat` is its id, and `open`
    /// says whether this action opened it or found it open already
    /// (phone-sessions S4). The phone needs the id so write-to-resume can send to
    /// it afterwards.
    Continued { chat: String, open: Open },
    /// A new chat was allocated and its child requested: `chat` is its id
    /// (phone-new-chat S2, T2). The first message follows once it leaves
    /// Opening.
    NewChat { chat: String },
    /// The chat was closed: its child stopped and it left the open set
    /// (phone-new-chat S5, T2b). The session file is untouched.
    Closed { chat: String },
    /// An image or document was attached to the chat's pending attachments;
    /// `id` is the id the later remove or send names, and `kind` says which
    /// (phone-attachments T2, T3).
    Uploaded { id: String, kind: UploadKind },
    /// One pending image was taken off the chat (phone-attachments T2).
    Removed,
    /// The chat's name was written to its session file (pwa-parity S2): the
    /// title follows on the next refresh, like the desktop sidebar's rename.
    Renamed,
    /// The chat's session file was removed and the chat left the open set
    /// (pwa-parity S2).
    Deleted,
    /// A workspace folder was created and added to the app's workspaces
    /// (pwa-parity S5): the opaque id the later `new` takes back, and the label
    /// the phone draws.
    Workspace { id: String, label: String },
    /// An action was folded and its child commands are on their way (pwa-parity
    /// S6 and S9: the composer's refresh, model and effort asks, and the
    /// review-mode change and confirmation, whose answers arrive in the chat
    /// snapshot): `{"ok":true}`.
    Synced,
    /// A queued prompt was taken out of the chat's queue (pwa-parity S7): the
    /// answer carries its text verbatim so the phone can put it in the composer.
    QueuedTaken { text: String },
    /// One D2 diagram rendered on the computer (pwa-parity S12): the SVG the
    /// installed CLI printed, bounded by the render cell.
    Diagram { svg: String },
}

/// Whether a `continue` opened the chat or found it open (phone-sessions S4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Open {
    /// The child was asked for now.
    Opened,
    /// The app already held that session as a chat with a live child: no second
    /// child was started, which is what makes two taps one chat.
    AlreadyOpen,
}

impl Open {
    /// The word the answer carries for it: what the PWA draws the screen from.
    pub fn name(self) -> &'static str {
        match self {
            Self::Opened => "opened",
            Self::AlreadyOpen => "already_open",
        }
    }
}

/// Why an action did not happen. Each one is a status code and one line, and none
/// of them changes anything of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Complaint {
    /// The app has no such chat open. Answered as the same bare 404 an unknown
    /// route is.
    NoChat,
    /// The chat cannot take a prompt right now: its prompt already waits for a
    /// slot, its child is coming up with a queued message or it is gone.
    Busy,
    /// The agent is mid-turn (working or waiting for a working slot): the phone
    /// refuses with the honest sentence instead of the generic busy line
    /// (phone-resume-dead S2, T1).
    Working,
    /// The question named is not the one that chat is waiting on: it was answered
    /// already, or it belongs to another chat.
    StaleDialog,
    /// The answer's shape is not the one that question takes.
    WrongAnswer,
    /// The id names no session of this app's own index - it was never issued, or
    /// that session left the index (it was deleted on the computer). Answered as
    /// the same bare 404 an unknown route is, so a scanner learns nothing about
    /// which sessions exist (phone-sessions S3).
    NoSession,
    /// The id names no workspace the app knows (phone-new-chat S2, T2): never a
    /// path, and the same bare 404 an unknown route is.
    NoWorkspace,
    /// The live cap has no room for another chat: every live child is protected
    /// (foreground, running a turn, or still starting), which is the only state in
    /// which `policy::admit` refuses (phone-sessions S5). Answered 409, the code
    /// the PWA draws the cap's one sentence from.
    ChatCap,
    /// The app cannot start a child at all - the launcher is not on this machine -
    /// so the session could not be opened. Answered 502, a failure of its own: it
    /// is neither the cap (the computer has room) nor a missing session.
    OpenFailed,
    /// Nothing is armed to run actions: the app has not finished starting.
    NotReady,
    /// The chat already holds as many pending attachments as one message takes
    /// (phone-attachments T2): answered 409.
    AttachmentCap,
    /// The attachment would take the message's images past their total weight
    /// bound (phone-attachments T2): answered 413.
    AttachmentTooLarge,
    /// The named pending attachment is not in that chat (phone-attachments T2):
    /// answered as the same bare 404 an unknown route is.
    NoAttachment,
    /// The app-owned attachments folder is at its file or byte cap
    /// (phone-attachments S4; T3): answered 507.
    StorageFull,
    /// The app-owned attachments folder could not be written (phone-attachments
    /// S4; T3): answered 503.
    StorageUnavailable,
    /// The chat has no session file yet (pwa-parity S2): a fresh chat's name
    /// first reaches a file when its child stores the session, so there is
    /// nothing to rename or delete. Answered 409, which on the rename and delete
    /// routes is this code and nothing else - the PWA draws its one sentence.
    NoSessionFile,
    /// The chat's session file could not be changed (pwa-parity S2): the disk
    /// refused the write. Answered 500, and no OS text or path reaches the phone.
    WriteFailed,
    /// The folder name is not one this computer takes (pwa-parity S5): the
    /// desktop's own `folder_name::check` refused it (blank, a separator, a name
    /// Windows reserves). Answered 400, and nothing is created.
    WorkspaceName,
    /// A folder of that name already exists there and is not empty - or is a
    /// file (pwa-parity S5): the desktop's `new_folder::create_under` never
    /// overwrites. Answered 409.
    WorkspaceExists,
    /// The folder could not be created (pwa-parity S5): the parent is gone or
    /// the disk refused. Answered 500, and no OS text or path reaches the phone.
    WorkspaceFailed,
    /// The queued prompt id is not in that chat's queue (pwa-parity S7): it
    /// already went out or was taken. Answered as the same bare 404 an unknown
    /// route is.
    NoQueuedPrompt,
    /// The push device id matches no stored subscription (pwa-parity S11,
    /// T13a): answered as the same bare 404 an unknown route is.
    NoPushDevice,
}

/// What runs one action: the bridge, which folds the reducer intent the desktop
/// uses and answers what happened. `Send + Sync` because a connection's thread
/// calls it and the service lives for the whole run.
pub type Actor = Arc<dyn Fn(Action) -> Result<Outcome, Complaint> + Send + Sync>;
/// What the server holds the actor in: one cell per run, armed once at startup and
/// read by every connection's thread.
///
/// The cell is the reason the actor can be installed AFTER the service exists: the
/// phone's service is built with the app's state, and the bridge that can act on it
/// is built after it. Before it is armed every action answers [`Complaint::NotReady`]
/// - a start that is still running is told so, and nothing is half done.
#[derive(Default)]
pub struct Actions {
    actor: Mutex<Option<Actor>>,
    /// The safe settings read/export cell (pwa-parity S11, T13a), armed with
    /// the actor so a running server serves the app's live settings.
    settings: Settings,
}

impl Actions {
    /// A cell with nothing armed yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Install what runs actions. Arming twice replaces the actor, which is what a
    /// test does with its recorder.
    pub fn arm(&self, actor: Actor) {
        *lock(&self.actor) = Some(actor);
    }

    /// Whether anything is armed to run an action.
    pub fn armed(&self) -> bool {
        lock(&self.actor).is_some()
    }

    /// The safe settings cell this run's server reads (pwa-parity S11, T13a).
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Run one action, or say that the app has no one to run it yet.
    ///
    /// The actor is cloned out of the lock and called with none held: it folds the
    /// app's state, and holding this cell while it does would make two actions of
    /// two connections wait on each other's fold for no reason.
    pub fn run(&self, action: Action) -> Result<Outcome, Complaint> {
        let actor = lock(&self.actor).clone();
        match actor {
            Some(actor) => actor(action),
            None => Err(Complaint::NotReady),
        }
    }
}

/// How many actions the running server has left, refilled over time (S3's bounded
/// connections, one layer up: a buggy client must not flood a chat).
///
/// It is ONE budget for the whole server, refilled by the clock and read by every
/// connection's thread: see [`ACTION_BURST`].
///
/// The count is integer and the refill is one budget for the whole spend, so the
/// bound is exact: `burst` actions at once, then one more every `refill`.
#[derive(Debug)]
pub struct Budget {
    left: u32,
    at: Instant,
}

impl Budget {
    /// A full budget of `burst`.
    pub fn new(burst: u32) -> Self {
        Self {
            left: burst,
            at: Instant::now(),
        }
    }

    /// Spend one action, answering whether it was there. `burst` of `0` is no
    /// bound at all, and a `refill` of zero refills only the whole burst at once.
    pub fn take(&mut self, burst: u32, refill: Duration, now: Instant) -> bool {
        if burst == 0 {
            return true;
        }
        self.refill(burst, refill, now);
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        true
    }

    /// Gives back what the elapsed time earned, and consumes the time it spent
    /// earning: a long wait refills the burst and never banks a second one.
    fn refill(&mut self, burst: u32, refill: Duration, now: Instant) {
        let step = refill.as_nanos().max(1);
        let elapsed = now.saturating_duration_since(self.at).as_nanos();
        let steps = elapsed / step;
        if steps == 0 {
            return;
        }
        let earned = u32::try_from(steps)
            .unwrap_or(u32::MAX)
            .min(burst.saturating_sub(self.left));
        self.left += earned;
        // The whole steps are consumed whether or not their tokens fitted under the
        // burst, and only the fraction is kept: that is what makes the bound a
        // bound, not a reservoir.
        let remainder = Duration::from_nanos(u64::try_from(elapsed % step).unwrap_or(0));
        self.at = now.checked_sub(remainder).unwrap_or(now);
    }
}

impl Kind {
    /// The action one body carries, parsed strictly.
    ///
    /// A body that is not JSON, is not an object, carries a field this action does
    /// not take, misses one it does, or holds a value of the wrong type is
    /// [`Refusal::Body`] - 400 - and nothing of it is used.
    pub fn parse(self, body: &str) -> Result<Action, Refusal> {
        match self {
            Self::Send => {
                let send: SendBody = parse(body)?;
                let text = send.text;
                if text.trim().is_empty()
                    || text.chars().count() > MAX_TEXT_CHARS
                    || has_control(&text)
                {
                    return Err(Refusal::Body);
                }
                Ok(Action::Send {
                    chat: send.chat,
                    text,
                })
            }
            Self::Stop => Ok(Action::Stop {
                chat: parse::<StopBody>(body)?.chat,
            }),
            Self::AgentStop => {
                let stop: AgentStopBody = parse(body)?;
                Ok(Action::AgentStop {
                    chat: stop.chat,
                    agent: stop.agent,
                })
            }
            Self::ChatRename => {
                let rename: ChatRenameBody = parse(body)?;
                let name = rename.name;
                if name.trim().is_empty()
                    || name.chars().count() > MAX_TEXT_CHARS
                    || has_control(&name)
                {
                    return Err(Refusal::Body);
                }
                Ok(Action::ChatRename {
                    chat: rename.chat,
                    name,
                })
            }
            Self::ChatDelete => Ok(Action::ChatDelete {
                chat: parse::<ChatDeleteBody>(body)?.chat,
            }),
            Self::ChatComposer => Ok(Action::ChatComposer {
                chat: parse::<StopBody>(body)?.chat,
            }),
            Self::ChatModel => {
                let model: ChatModelBody = parse(body)?;
                if !text_shaped(&model.provider)
                    || !text_shaped(&model.model_id)
                    || model.provider.chars().count() > 200
                    || model.model_id.chars().count() > 200
                {
                    return Err(Refusal::Body);
                }
                Ok(Action::ChatModel {
                    chat: model.chat,
                    provider: model.provider,
                    model_id: model.model_id,
                })
            }
            Self::QueueTake | Self::QueueDrop => {
                let queued: QueueIdBody = parse(body)?;
                if self == Self::QueueTake {
                    Ok(Action::QueueTake {
                        chat: queued.chat,
                        id: queued.id,
                    })
                } else {
                    Ok(Action::QueueDrop {
                        chat: queued.chat,
                        id: queued.id,
                    })
                }
            }
            Self::Diagram => {
                let diagram: DiagramBody = parse(body)?;
                let source = diagram.source;
                if source.trim().is_empty()
                    || source.chars().count() > MAX_SOURCE_CHARS
                    || has_control(&source)
                {
                    return Err(Refusal::Body);
                }
                Ok(Action::Diagram {
                    source,
                    theme: diagram.theme,
                })
            }
            Self::ChatEffort => {
                let effort: ChatEffortBody = parse(body)?;
                if !text_shaped(&effort.level) || effort.level.chars().count() > 40 {
                    return Err(Refusal::Body);
                }
                Ok(Action::ChatEffort {
                    chat: effort.chat,
                    level: effort.level,
                })
            }
            Self::ReviewMode => {
                let mode: ReviewModeBody = parse(body)?;
                if mode.chat.chars().any(char::is_control) {
                    return Err(Refusal::Body);
                }
                let scope = ReviewScope::of(&mode.scope).ok_or(Refusal::Body)?;
                Ok(Action::ReviewMode {
                    chat: mode.chat,
                    enabled: mode.enabled,
                    scope,
                })
            }
            Self::ReviewConfirm => {
                let confirm: ReviewConfirmBody = parse(body)?;
                if confirm.chat.chars().any(char::is_control) {
                    return Err(Refusal::Body);
                }
                Ok(Action::ReviewConfirm { chat: confirm.chat })
            }
            Self::ProfileRefresh | Self::ProfileConfirm => {
                let named: ProfileChatBody = parse(body)?;
                if named.chat.chars().any(char::is_control) {
                    return Err(Refusal::Body);
                }
                if self == Self::ProfileRefresh {
                    Ok(Action::ProfileRefresh { chat: named.chat })
                } else {
                    Ok(Action::ProfileConfirm { chat: named.chat })
                }
            }
            Self::ProfileApply => {
                let apply: ProfileApplyBody = parse(body)?;
                if apply.chat.chars().any(char::is_control)
                    || !text_shaped(&apply.profile)
                    || apply.profile.chars().count() > 200
                {
                    return Err(Refusal::Body);
                }
                Ok(Action::ProfileApply {
                    chat: apply.chat,
                    profile: apply.profile,
                    mode: apply.mode,
                })
            }
            Self::WorkspaceCreate => {
                let create: WorkspaceCreateBody = parse(body)?;
                let name = create.name;
                if name.trim().is_empty()
                    || name.chars().count() > MAX_TEXT_CHARS
                    || has_control(&name)
                {
                    return Err(Refusal::Body);
                }
                Ok(Action::WorkspaceCreate {
                    workspace: create.workspace,
                    name,
                })
            }
            Self::WorkspaceAdopt => {
                let adopt: WorkspaceAdoptBody = parse(body)?;
                if let Some(id) = &adopt.workspace {
                    if id.chars().any(char::is_control) || id.len() > super::MAX_PATH_BYTES {
                        return Err(Refusal::Body);
                    }
                }
                let path = match adopt.path {
                    None => None,
                    Some(raw) => {
                        let normalized = super::relative_path(&raw, true).ok_or(Refusal::Body)?;
                        if normalized.is_empty() {
                            None
                        } else {
                            Some(normalized)
                        }
                    }
                };
                Ok(Action::WorkspaceAdopt {
                    workspace: adopt.workspace,
                    path,
                })
            }
            Self::Answer => {
                let body: AnswerBody = parse(body)?;
                let answer = ui_answer(body.answer);
                // What an Input or an Editor hands back is typed text, so the rule
                // the composer's text follows is the rule its answer follows.
                if let UiAnswer::Value(value) = &answer {
                    if has_control(value) {
                        return Err(Refusal::Body);
                    }
                }
                Ok(Action::Answer {
                    chat: body.chat,
                    dialog: body.dialog,
                    answer,
                })
            }
            // The id is NOT validated here: whether it names a session is the
            // app's index's answer (phone-sessions S3), and the actor refuses every
            // shape that index does not hold as the bare 404 an unknown route is -
            // a path written where an id goes included.
            Self::Continue => Ok(Action::Continue {
                session: parse::<ContinueBody>(body)?.id,
            }),
            Self::New => {
                let new: NewBody = parse(body)?;
                let text = new.text;
                if text.trim().is_empty()
                    || text.chars().count() > MAX_TEXT_CHARS
                    || has_control(&text)
                {
                    return Err(Refusal::Body);
                }
                new_attachment_caps(new.attachments.len(), 0)?;
                let mut attachments = Vec::with_capacity(new.attachments.len());
                let mut total: u64 = 0;
                for item in new.attachments {
                    match item.kind.as_str() {
                        "image" => {
                            let (bytes, mime) = upload::decode_image(&item.data)?;
                            total = total.saturating_add(bytes.len() as u64);
                            attachments.push(NewAttachment::Image {
                                name: item.name,
                                mime,
                                bytes,
                            });
                        }
                        "document" => {
                            let (bytes, document) =
                                upload::decode_document(&item.name, &item.data)?;
                            total = total.saturating_add(bytes.len() as u64);
                            attachments.push(NewAttachment::Document {
                                name: item.name,
                                document,
                                bytes,
                            });
                        }
                        _ => return Err(Refusal::Body),
                    }
                }
                new_attachment_caps(attachments.len(), total)?;
                let model = match new.model {
                    Some(model) => {
                        if !text_shaped(&model.provider)
                            || !text_shaped(&model.model_id)
                            || model.provider.chars().count() > 200
                            || model.model_id.chars().count() > 200
                        {
                            return Err(Refusal::Body);
                        }
                        Some(NewModel {
                            provider: model.provider,
                            model_id: model.model_id,
                        })
                    }
                    None => None,
                };
                let effort = match new.effort {
                    Some(level) => {
                        if !text_shaped(&level) || level.chars().count() > 40 {
                            return Err(Refusal::Body);
                        }
                        Some(level)
                    }
                    None => None,
                };
                Ok(Action::New {
                    workspace: new.workspace,
                    text,
                    attachments,
                    model,
                    effort,
                })
            }
            Self::Close => {
                let close: CloseBody = parse(body)?;
                Ok(Action::Close {
                    chat: close.chat,
                    force: close.force,
                })
            }
            Self::Upload => {
                let upload: UploadBody = parse(body)?;
                match upload.kind.as_str() {
                    "image" => {
                        let (bytes, mime) = upload::decode_image(&upload.data)?;
                        Ok(Action::UploadImage {
                            chat: upload.chat,
                            name: upload.name,
                            mime,
                            bytes,
                        })
                    }
                    "document" => {
                        let (bytes, document) =
                            upload::decode_document(&upload.name, &upload.data)?;
                        Ok(Action::UploadDocument {
                            chat: upload.chat,
                            name: upload.name,
                            document,
                            bytes,
                        })
                    }
                    _ => Err(Refusal::Body),
                }
            }
            Self::UploadRemove => {
                let remove: UploadRemoveBody = parse(body)?;
                Ok(Action::RemoveImage {
                    chat: remove.chat,
                    id: remove.id,
                })
            }
            Self::SettingsImport => Ok(Action::ImportSettings {
                file: settings_commands::parse_import(body).map_err(|_| Refusal::Body)?,
            }),
            Self::SettingsTheme => {
                let body: ThemeBody = parse(body)?;
                Ok(Action::SetTheme { theme: body.theme })
            }
            Self::SettingsFont => {
                let body: FontBody = parse(body)?;
                Ok(Action::SetFont {
                    font: body.font,
                    font_size: body.font_size,
                })
            }
            Self::SettingsLanguage => {
                let body: LanguageBody = parse(body)?;
                let language = match body.language {
                    serde_json::Value::Null => None,
                    value => Some(
                        serde_json::from_value::<LanguageView>(value).map_err(|_| Refusal::Body)?,
                    ),
                };
                Ok(Action::SetLanguage { language })
            }
            Self::SettingsNotifications => {
                let body: NotificationsBody = parse(body)?;
                Ok(Action::SetNotifications { mode: body.mode })
            }
            Self::SettingsTerminal => {
                let body: TerminalBody = parse(body)?;
                let prefs = TerminalPrefsView {
                    shell: body.shell,
                    font_size: body.font_size,
                    scrollback: body.scrollback,
                    cursor_blink: body.cursor_blink,
                    cursor_style: body.cursor_style,
                    right_click: body.right_click,
                };
                settings_commands::validate_terminal(&crate::bridge::prefs::config_terminal_prefs(
                    prefs,
                ))
                .map_err(|_| Refusal::Body)?;
                Ok(Action::SetTerminalPrefs { prefs })
            }
            Self::SettingsTerminalReset => {
                parse_empty(body)?;
                Ok(Action::ResetTerminalPrefs)
            }
            Self::SettingsEditor => {
                let body: EditorBody = parse(body)?;
                let prefs = EditorPrefsView {
                    markdown_view: body.markdown_view,
                    font_size: body.font_size,
                    tab_size: body.tab_size,
                    word_wrap: body.word_wrap,
                    highlight_limit_kb: body.highlight_limit_kb,
                };
                settings_commands::validate_editor(&crate::bridge::prefs::config_editor_prefs(
                    prefs,
                ))
                .map_err(|_| Refusal::Body)?;
                Ok(Action::SetEditorPrefs { prefs })
            }
            Self::SettingsEditorReset => {
                parse_empty(body)?;
                Ok(Action::ResetEditorPrefs)
            }
            Self::SettingsPush => {
                let body: PushBody = parse(body)?;
                Ok(Action::SetPush {
                    enabled: body.enabled,
                })
            }
            Self::SettingsPushRemove => {
                let body: PushRemoveBody = parse(body)?;
                if body.id.is_empty()
                    || body.id.chars().count() > 256
                    || body.id.chars().any(char::is_control)
                {
                    return Err(Refusal::Body);
                }
                Ok(Action::RemovePushDevice { id: body.id })
            }
            Self::SettingsPushTest => {
                parse_empty(body)?;
                Ok(Action::TestPush)
            }
        }
    }
}

impl Outcome {
    /// The answer's body: what happened, in one small object. The prompt is never
    /// echoed, and neither is any text of the chat's. `continue` is the one answer
    /// that names a chat, because that is what the phone has to send to next
    /// (phone-sessions S4).
    pub fn json(self) -> String {
        match self {
            Self::Sent => r#"{"ok":true,"queued":false}"#.to_owned(),
            Self::Queued => r#"{"ok":true,"queued":true}"#.to_owned(),
            Self::Stopped => r#"{"ok":true,"stopped":true}"#.to_owned(),
            Self::Idle => r#"{"ok":true,"stopped":false}"#.to_owned(),
            Self::Answered => r#"{"ok":true}"#.to_owned(),
            Self::Continued { chat, open } => {
                // Built by the JSON writer so the chat's id is escaped like any
                // other string: a path is not a place this module writes by hand.
                serde_json::json!({ "chat": chat, "state": open.name() }).to_string()
            }
            Self::NewChat { chat } => {
                serde_json::json!({ "chat": chat, "state": "opened" }).to_string()
            }
            Self::Closed { chat } => {
                serde_json::json!({ "chat": chat, "state": "closed" }).to_string()
            }
            Self::Uploaded { id, kind } => {
                serde_json::json!({ "id": id, "kind": kind.name() }).to_string()
            }
            Self::Removed => r#"{"ok":true}"#.to_owned(),
            Self::Renamed => r#"{"ok":true}"#.to_owned(),
            Self::Deleted => r#"{"ok":true}"#.to_owned(),
            Self::Workspace { id, label } => {
                serde_json::json!({ "ok": true, "id": id, "label": label }).to_string()
            }
            Self::Synced => r#"{"ok":true}"#.to_owned(),
            Self::QueuedTaken { text } => {
                serde_json::json!({ "ok": true, "text": text }).to_string()
            }
            Self::Diagram { svg } => serde_json::json!({ "ok": true, "svg": svg }).to_string(),
        }
    }
}

impl Complaint {
    /// The refusal this complaint is answered with, so an action's failure travels
    /// the same one line of plain text every other refusal does.
    pub fn refusal(self) -> Refusal {
        match self {
            Self::NoChat => Refusal::Chat,
            Self::Busy => Refusal::ChatBusy,
            Self::Working => Refusal::ChatWorking,
            Self::StaleDialog => Refusal::StaleDialog,
            Self::WrongAnswer => Refusal::WrongAnswer,
            Self::NoSession => Refusal::Chat,
            Self::NoWorkspace => Refusal::Workspace,
            Self::ChatCap => Refusal::ChatCap,
            Self::OpenFailed => Refusal::OpenFailed,
            Self::NotReady => Refusal::NotReady,
            Self::AttachmentCap => Refusal::AttachmentCap,
            Self::AttachmentTooLarge => Refusal::AttachmentTooLarge,
            Self::NoAttachment => Refusal::Attachment,
            Self::StorageFull => Refusal::StorageFull,
            Self::StorageUnavailable => Refusal::StorageUnavailable,
            Self::NoSessionFile => Refusal::NoSessionFile,
            Self::WriteFailed => Refusal::WriteFailed,
            Self::WorkspaceName => Refusal::WorkspaceName,
            Self::WorkspaceExists => Refusal::WorkspaceExists,
            Self::WorkspaceFailed => Refusal::WorkspaceFailed,
            Self::NoQueuedPrompt => Refusal::QueuedPrompt,
            Self::NoPushDevice => Refusal::PushDevice,
        }
    }
}

/// One `api/send` body. `deny_unknown_fields` is the rule the whole module states:
/// a field this action does not take is not read, it is refused.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SendBody {
    chat: String,
    text: String,
}

/// One `api/stop` body.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StopBody {
    chat: String,
}

/// One `api/agent/stop` body (pwa-parity S1): the chat and the agent (helper)
/// the phone's stop names. Neither is validated here: whether the chat is open
/// and whether that agent of it is running is the app's answer, read before the
/// fold (an agent that is not running is a clear no-op, like `stop`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentStopBody {
    chat: String,
    agent: String,
}

/// One `api/chat/rename` body (pwa-parity S2): the chat and its new name. The
/// name's own rule is checked here (trimmed, not blank, no control byte); the
/// chat's own answers (open, has a session file, not working) are the app's.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatRenameBody {
    chat: String,
    name: String,
}

/// One `api/chat/delete` body (pwa-parity S2): the chat to delete. The phone's
/// own confirm sheet is the confirmation the desktop's dialog gives.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatDeleteBody {
    chat: String,
}

/// One `api/chat/model` body (pwa-parity S6): the chat and the model the
/// desktop's own `SelectModel` takes. Provider and model id are names, not
/// paths: bounded, non-blank and carried to the chat's child as they came.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatModelBody {
    chat: String,
    provider: String,
    model_id: String,
}

/// One `api/chat/effort` body (pwa-parity S6): the chat and the thinking level
/// the desktop's own `SelectThinkingLevel` takes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatEffortBody {
    chat: String,
    level: String,
}

/// One `api/review/mode` body (pwa-parity S9): the chat, the wanted switch
/// state and the stored setting it names (`clone` or `global`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewModeBody {
    chat: String,
    enabled: bool,
    scope: String,
}

/// One `api/review/confirm` body (pwa-parity S9): the chat whose pending
/// review-mode change is resent with its confirmation token.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewConfirmBody {
    chat: String,
}

/// One `api/profile/refresh` or `api/profile/confirm` body (pwa-parity S11,
/// T13c): the chat whose profile is read, or whose pending apply is resent.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileChatBody {
    chat: String,
}

/// One `api/profile/apply` body (pwa-parity S11, T13c): the chat, the profile
/// name and the exact `ApplyModeView` wire value (`session` or `default`).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileApplyBody {
    chat: String,
    profile: String,
    mode: ApplyModeView,
}

/// One `api/queue/take` or `api/queue/drop` body (pwa-parity S7): the chat and
/// the queued prompt's id, as the chat snapshot carries it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct QueueIdBody {
    chat: String,
    id: u32,
}

/// One `api/diagram` body (pwa-parity S12, T14): the D2 source and the exact
/// two theme names (`light` / `dark`). The source's rule is checked in `parse`
/// (not blank, at most [`MAX_SOURCE_CHARS`], no control byte other than
/// newline/CR/tab).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DiagramBody {
    source: String,
    theme: DiagramTheme,
}

/// Whether a short name (a provider, a model id, a thinking level) is non-blank
/// without a control byte: what the composer's two selects take.
fn text_shaped(text: &str) -> bool {
    // Every control byte is refused, tab and newline included: a provider, a
    // model id and a thinking level are names, and `has_control` (which lets
    // \n\r\t through for prompts) is the wrong rule for them.
    !text.trim().is_empty() && !text.chars().any(char::is_control)
}

/// One `api/workspace/create` body (pwa-parity S5): the parent workspace's opaque
/// id (absent or null for the home folder) and the folder name. The name's own
/// rule is checked here (not blank, no control byte); the Windows folder-name
/// rules are the desktop's `folder_name::check`, applied by the actor.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkspaceCreateBody {
    #[serde(default)]
    workspace: Option<String>,
    name: String,
}

/// One `api/workspace/adopt` body (pwa-parity S10, T10): the base workspace's
/// opaque id (absent or null for the home folder) and an optional relative
/// subpath (absent, null or empty for the base folder itself). The path is
/// validated here as a strict relative path: no control byte, no absolute/drive
/// prefix, no `..`, at most [`super::MAX_PATH_BYTES`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkspaceAdoptBody {
    #[serde(default)]
    workspace: Option<String>,
    #[serde(default)]
    path: Option<String>,
}

/// One `api/answer` body: the answer is the desktop's own contract shape, so the
/// two sides speak one protocol for it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswerBody {
    chat: String,
    dialog: String,
    answer: DialogAnswer,
}

/// One `api/continue` body (phone-sessions S4): the opaque id a saved-session row
/// carried, and nothing else.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContinueBody {
    id: String,
}

/// One `api/new` body (phone-new-chat S2, T2): the opaque id of a known
/// workspace and the first message to send once the chat is up.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NewBody {
    workspace: String,
    text: String,
    #[serde(default)]
    attachments: Vec<NewAttachmentBody>,
    /// The model the new chat starts on (pwa-parity S6), optional.
    #[serde(default)]
    model: Option<NewModelBody>,
    /// The thinking level the new chat starts on (pwa-parity S6), optional.
    #[serde(default)]
    effort: Option<String>,
}

/// The `model` object of one `api/new` body (pwa-parity S6): the pair the
/// desktop's `SelectModel` takes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NewModelBody {
    provider: String,
    model_id: String,
}

/// One `api/new` attachment (phone-polish S7): the same closed kind, display
/// name and base64 bytes as `api/upload`, with no chat id because the chat does
/// not exist yet.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NewAttachmentBody {
    kind: String,
    name: String,
    data: String,
}

/// One `api/close` body (phone-new-chat S5, T2b): the chat to close and whether
/// the PWA's own confirm sheet was accepted (`force`). An absent `force` is the
/// ordinary refusal path for a busy chat.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CloseBody {
    chat: String,
    #[serde(default)]
    force: bool,
}

/// One `api/upload` body (phone-attachments S3, S4, S5; T2, T3): strict JSON,
/// one closed kind (`image` or `document`), the display name and the base64 bytes.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct UploadBody {
    chat: String,
    kind: String,
    name: String,
    data: String,
}

/// One `api/upload/remove` body (phone-attachments T2): the chat and the
/// pending attachment id to take back off it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct UploadRemoveBody {
    chat: String,
    id: String,
}

/// One `api/settings/theme` body (pwa-parity S11, T13a).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeBody {
    theme: ThemeView,
}

/// One `api/settings/font` body (pwa-parity S11, T13a): the desktop's own
/// `font`/`font_size` pair; `size` is accepted as the compact spelling of the
/// same field.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FontBody {
    font: FontView,
    #[serde(alias = "size")]
    font_size: FontSizeView,
}

/// One `api/settings/language` body: `"en"`, `"es"` or `null` to clear the
/// stored preference.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LanguageBody {
    language: serde_json::Value,
}

/// One `api/settings/notifications` body.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NotificationsBody {
    mode: NotificationsMode,
}

/// One `api/settings/terminal` body: the desktop's own Terminal preferences.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TerminalBody {
    shell: TerminalShellView,
    font_size: u32,
    scrollback: u32,
    cursor_blink: bool,
    cursor_style: TerminalCursorStyleView,
    right_click: TerminalRightClickView,
}

/// One `api/settings/editor` body: the desktop's own Files / Editor preferences.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EditorBody {
    markdown_view: MarkdownModeView,
    font_size: u32,
    tab_size: u32,
    word_wrap: bool,
    highlight_limit_kb: u32,
}

/// One `api/settings/push` body.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PushBody {
    enabled: bool,
}

/// One `api/settings/push/remove` body.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PushRemoveBody {
    id: String,
}

/// The empty strict body of the reset and test-push routes: `{}` and nothing
/// else. Parsed as a JSON object explicitly so an empty array is refused too.
fn parse_empty(body: &str) -> Result<(), Refusal> {
    let value: serde_json::Value = parse(body)?;
    let Some(object) = value.as_object() else {
        return Err(Refusal::Body);
    };
    if object.is_empty() {
        Ok(())
    } else {
        Err(Refusal::Body)
    }
}

/// The contract's answer shape as the child's protocol takes it, one to one: the
/// phone reads the same `DialogAnswer` the window reads, so the two cannot
/// disagree about what a `Confirmed` answers.
fn ui_answer(answer: DialogAnswer) -> UiAnswer {
    match answer {
        DialogAnswer::Value { value } => UiAnswer::Value(value),
        DialogAnswer::Confirmed { confirmed } => UiAnswer::Confirmed(confirmed),
        DialogAnswer::Cancelled => UiAnswer::Cancelled,
    }
}

/// One body of an action, parsed from exactly one JSON value.
///
/// A key named TWICE is a 400 like any other shape this action does not take, and
/// `deny_unknown_fields` is what refuses it: `serde` sees the second occurrence as a
/// field it has already read, so `{"chat":"a","chat":"b"}` never reads as one of the
/// two. `phone_actions.rs` pins that at every depth the shapes have.
fn parse<T: for<'de> Deserialize<'de>>(body: &str) -> Result<T, Refusal> {
    serde_json::from_str(body).map_err(|_error| Refusal::Body)
}

/// The message's caps for a new chat's attachments (phone-polish S7): the same
/// count and decoded-weight envelope the pending attachments enforce.
fn new_attachment_caps(count: usize, total: u64) -> Result<(), Refusal> {
    if count > crate::images::MAX_IMAGES {
        return Err(Refusal::AttachmentCap);
    }
    if total > crate::images::MAX_TOTAL {
        return Err(Refusal::AttachmentTooLarge);
    }
    Ok(())
}

/// Whether `text` carries a character a composer never writes: a C0 control other
/// than the three a keyboard produces (`\n`, `\r`, `\t`), DEL, or a C1 control.
///
/// JSON carries them all (`"\u0000"`), and a byte no renderer draws would stay in a
/// chat's thread for ever (L13's verifier).
fn has_control(text: &str) -> bool {
    text.chars().any(|glyph| {
        matches!(glyph, '\u{0000}'..='\u{001f}' | '\u{007f}'..='\u{009f}')
            && !matches!(glyph, '\n' | '\r' | '\t')
    })
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// bridge from answering.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer_kind(kind: Kind, body: &str) -> Result<Action, Refusal> {
        kind.parse(body)
    }

    #[test]
    fn the_four_bodies_parse_into_the_four_actions() {
        assert_eq!(
            answer_kind(Kind::Send, r#"{"chat":"c","text":"hola"}"#),
            Ok(Action::Send {
                chat: "c".into(),
                text: "hola".into()
            })
        );
        assert_eq!(
            answer_kind(Kind::Stop, r#"{"chat":"c"}"#),
            Ok(Action::Stop { chat: "c".into() })
        );
        assert_eq!(
            answer_kind(
                Kind::Answer,
                r#"{"chat":"c","dialog":"d","answer":{"type":"Confirmed","data":{"confirmed":true}}}"#
            ),
            Ok(Action::Answer {
                chat: "c".into(),
                dialog: "d".into(),
                answer: UiAnswer::Confirmed(true),
            })
        );
        // The opaque id of a saved row, and nothing else (phone-sessions S4). The
        // SHAPE of the id is not this parse's business: whether it names a session
        // is the app's index's answer, and every state of "no" is the same bare 404.
        assert_eq!(
            answer_kind(Kind::Continue, r#"{"id":"0123456789abcdef"}"#),
            Ok(Action::Continue {
                session: "0123456789abcdef".into()
            })
        );
        for body in [
            r#"{"id":""}"#,
            r#"{"id":"../../etc/passwd"}"#,
            r#"{"id":"C:\\dev\\a.jsonl"}"#,
        ] {
            let parsed = answer_kind(Kind::Continue, body);
            assert!(
                matches!(parsed, Ok(Action::Continue { .. })),
                "`{body}` is a body `continue` takes: which id it names is the index's answer"
            );
        }
    }

    #[test]
    fn a_continue_answer_carries_the_chat_and_which_of_the_two_it_was() {
        assert_eq!(
            Outcome::Continued {
                chat: "session:C:\\dev\\a.jsonl".into(),
                open: Open::Opened,
            }
            .json(),
            r#"{"chat":"session:C:\\dev\\a.jsonl","state":"opened"}"#,
            "the chat's id, JSON-escaped by the writer, and the state's own word"
        );
        assert_eq!(
            Outcome::Continued {
                chat: "session:/s/a.jsonl".into(),
                open: Open::AlreadyOpen,
            }
            .json(),
            r#"{"chat":"session:/s/a.jsonl","state":"already_open"}"#
        );
    }

    #[test]
    fn the_three_old_answers_are_the_bytes_they_always_were() {
        // S6: the 0.9.4 actions answer what they answered, byte for byte.
        assert_eq!(Outcome::Sent.json(), r#"{"ok":true,"queued":false}"#);
        assert_eq!(Outcome::Queued.json(), r#"{"ok":true,"queued":true}"#);
        assert_eq!(Outcome::Stopped.json(), r#"{"ok":true,"stopped":true}"#);
        assert_eq!(Outcome::Idle.json(), r#"{"ok":true,"stopped":false}"#);
        assert_eq!(Outcome::Answered.json(), r#"{"ok":true}"#);
    }

    #[test]
    fn the_two_new_complaints_are_the_codes_the_pwa_names() {
        // phone-sessions S5: the cap is a 409 the PWA draws its one sentence from,
        // and a failed spawn is a failure of its own - never the 404 of a session
        // that is not there, and never a 200 with nothing opened.
        assert_eq!(Complaint::ChatCap.refusal().status(), 409);
        assert_eq!(
            Complaint::ChatCap.refusal().reason(),
            "your computer has no room for another chat right now"
        );
        assert_eq!(Complaint::OpenFailed.refusal().status(), 502);
        assert_eq!(
            Complaint::OpenFailed.refusal().reason(),
            "the chat could not be started on the computer"
        );
        // An id the index does not hold is the SAME bare 404 an unknown route is.
        assert_eq!(Complaint::NoSession.refusal().status(), 404);
        assert_eq!(Complaint::NoSession.refusal().reason(), "not found");
    }

    #[test]
    fn an_unknown_field_a_missing_one_a_wrong_type_and_a_blank_text_are_refused() {
        for (kind, body) in [
            (Kind::Send, r#"{"chat":"c","text":"hola","extra":1}"#),
            (Kind::Send, r#"{"chat":"c"}"#),
            (Kind::Send, r#"{"chat":1,"text":"hola"}"#),
            (Kind::Send, r#"{"chat":"c","text":"   "}"#),
            (Kind::Send, "no es json"),
            (Kind::Send, r#"["chat"]"#),
            (Kind::Stop, r#"{"chat":"c","text":"sobra"}"#),
            (Kind::Answer, r#"{"chat":"c","dialog":"d"}"#),
            (Kind::Answer, r#"{"chat":"c","dialog":"d","answer":"yes"}"#),
            (Kind::Continue, r#"{"id":"a","extra":1}"#),
            (Kind::Continue, r#"{}"#),
            (Kind::Continue, r#"{"id":1}"#),
            (Kind::Continue, r#"{"chat":"c"}"#),
        ] {
            assert_eq!(
                answer_kind(kind, body),
                Err(Refusal::Body),
                "`{body}` is not a body {kind:?} takes"
            );
        }
    }

    #[test]
    fn a_control_character_and_a_repeated_key_are_refused() {
        // L13's verifier: JSON carries `\u0000`, and a composer never writes one.
        for body in [
            r#"{"chat":"c","text":"a\u0000b"}"#,
            r#"{"chat":"c","text":"a\u007fb"}"#,
            r#"{"chat":"c","text":"a\u0085b"}"#,
            r#"{"chat":"c","text":"a\u001fb"}"#,
        ] {
            assert_eq!(
                answer_kind(Kind::Send, body),
                Err(Refusal::Body),
                "`{body}` is not text a composer writes"
            );
        }
        // The three a keyboard produces are text, multi-line included.
        for body in [
            r#"{"chat":"c","text":"uno\ndos"}"#,
            r#"{"chat":"c","text":"uno\tdos"}"#,
            r#"{"chat":"c","text":"uno\rdos"}"#,
        ] {
            assert!(answer_kind(Kind::Send, body).is_ok(), "`{body}` is text");
        }
        // The value of an answer follows the same rule.
        assert_eq!(
            answer_kind(
                Kind::Answer,
                r#"{"chat":"c","dialog":"d","answer":{"type":"Value","data":{"value":"a\u0000b"}}}"#
            ),
            Err(Refusal::Body)
        );

        // A key written twice, at every depth these shapes have.
        for (kind, body) in [
            (Kind::Send, r#"{"chat":"c","text":"hola","text":"chau"}"#),
            (Kind::Send, r#"{"chat":"c","chat":"c","text":"hola"}"#),
            (Kind::Stop, r#"{"chat":"c","chat":"c"}"#),
            (
                Kind::Answer,
                r#"{"chat":"c","dialog":"d","answer":{"type":"Cancelled","type":"Cancelled"}}"#,
            ),
            (Kind::Continue, r#"{"id":"a","id":"b"}"#),
        ] {
            assert_eq!(
                answer_kind(kind, body),
                Err(Refusal::Body),
                "`{body}` names a key twice"
            );
        }
    }

    #[test]
    fn new_chat_attachments_use_the_same_count_and_weight_caps() {
        use crate::images::{MAX_IMAGES, MAX_TOTAL};
        assert_eq!(new_attachment_caps(MAX_IMAGES, MAX_TOTAL), Ok(()));
        assert_eq!(
            new_attachment_caps(MAX_IMAGES + 1, 1),
            Err(Refusal::AttachmentCap)
        );
        assert_eq!(
            new_attachment_caps(1, MAX_TOTAL + 1),
            Err(Refusal::AttachmentTooLarge)
        );

        let png = gentle_core::rpc::base64::encode(b"\x89PNG\r\n\x1a\nrest");
        let body = format!(
            r#"{{"workspace":"ws","text":"hola","attachments":[
                {{"kind":"image","name":"shot.png","data":"{png}"}},
                {{"kind":"document","name":"note.txt","data":"aG9sYQ=="}}
            ]}}"#
        );
        let parsed = answer_kind(Kind::New, &body).expect("a new chat with attachments");
        let Action::New {
            workspace,
            text,
            attachments,
            model: _,
            effort: _,
        } = parsed
        else {
            panic!("the action is a new chat");
        };
        assert_eq!(workspace, "ws");
        assert_eq!(text, "hola");
        assert_eq!(attachments.len(), 2);
        assert!(
            matches!(attachments[0], NewAttachment::Image { ref name, mime: Mime::Png, .. } if name == "shot.png")
        );
        assert!(
            matches!(attachments[1], NewAttachment::Document { ref name, document: DocumentType::Txt, .. } if name == "note.txt")
        );

        let nine = (0..9)
            .map(|at| format!(r#"{{"kind":"image","name":"s{at}.png","data":"{png}"}}"#))
            .collect::<Vec<_>>()
            .join(",");
        let body = format!(r#"{{"workspace":"ws","text":"hola","attachments":[{nine}]}}"#);
        assert_eq!(answer_kind(Kind::New, &body), Err(Refusal::AttachmentCap));
    }

    #[test]
    fn a_text_over_the_bound_is_refused_and_the_bound_is_characters() {
        let long = "á".repeat(MAX_TEXT_CHARS);
        assert_eq!(long.len(), MAX_TEXT_CHARS * 2, "two bytes a character");
        assert!(answer_kind(Kind::Send, &format!(r#"{{"chat":"c","text":"{long}"}}"#)).is_ok());
        let longer = "á".repeat(MAX_TEXT_CHARS + 1);
        assert_eq!(
            answer_kind(Kind::Send, &format!(r#"{{"chat":"c","text":"{longer}"}}"#)),
            Err(Refusal::Body)
        );
    }

    #[test]
    fn a_budget_spends_the_burst_then_refills_it() {
        let mut budget = Budget::new(2);
        // Read AFTER the budget exists: it counts from the moment it was made.
        let start = Instant::now();
        assert!(budget.take(2, ACTION_REFILL, start));
        assert!(budget.take(2, ACTION_REFILL, start));
        assert!(!budget.take(2, ACTION_REFILL, start), "the burst is spent");
        assert!(budget.take(2, ACTION_REFILL, start + ACTION_REFILL));
        assert!(!budget.take(2, ACTION_REFILL, start + ACTION_REFILL));
    }

    #[test]
    fn a_budget_of_zero_bounds_nothing() {
        let mut budget = Budget::new(0);
        for _ in 0..10 {
            assert!(budget.take(0, ACTION_REFILL, Instant::now()));
        }
    }

    #[test]
    fn a_waited_out_budget_never_banks_more_than_the_burst() {
        let mut budget = Budget::new(1);
        let start = Instant::now();
        assert!(budget.take(1, ACTION_REFILL, start));
        let much_later = start + ACTION_REFILL * 100;
        assert!(budget.take(1, ACTION_REFILL, much_later));
        assert!(
            !budget.take(1, ACTION_REFILL, much_later),
            "one burst, one spend: the wait did not buy a second"
        );
    }
}
