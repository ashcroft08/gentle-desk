//! Rust-to-web contract types.
//!
//! The TypeScript declarations that the Svelte view compiles against are
//! GENERATED from the definitions below into
//! `apps/desktop/src/contract/bindings.ts`. A change on the Rust side must
//! land together with a regenerated file; `tests/contract_bindings.rs` fails
//! the build when the committed file no longer matches.
//!
//! These types are the SLICES the web state renders (S2 of the migration),
//! never the whole `AppState`: the mapping to and from `gentle-app` lives in
//! `bridge`, so nothing here derives on a `crates/app` type.

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ChatBadge {
    pub chat_id: String,
    pub activity: ChatActivityMark,
    pub unread: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ChatActivityMark {
    Working,
    Queued,
    Opening,
    NewReply,
    NeedsAttention,
    Ended,
}

/// One chat that has something to show, as a list row sees it: the id the app
/// names it by (the same text `ViewState::foreground_chat` carries) and its
/// mark. Only chats that are not idle are listed, so the push stays as small as
/// the working set, and the mark itself is chosen by the rule `crates/runtime`
/// owns ([`gentle_runtime::badge`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatActivityView {
    pub chat_id: String,
    pub activity: ChatActivityMark,
}

/// The six themes the whole window can be set to (the v1 Appearance setting),
/// named exactly as `design/system.md` and the artboard's picker name them: one
/// spelling for the config file, the `data-theme` attribute the page paints, and
/// the label the picker draws, so no side translates a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ThemeView {
    /// The reader's own setting, and the theme of a run that chose none.
    #[serde(rename = "system")]
    System,
    #[serde(rename = "dark")]
    Dark,
    #[serde(rename = "Gentle")]
    Gentle,
    #[serde(rename = "Gentleman-Cute")]
    GentlemanCute,
    #[serde(rename = "Gentleman-Sexy")]
    GentlemanSexy,
    #[serde(rename = "light")]
    Light,
}

/// The four families the whole window can be drawn in (typography S1, S4), named
/// exactly as the approved artboard (`design/appearance-typography/
/// 01-typography.html`) and the config file name them: one spelling for the
/// stored value, the contract and the picker, so no side translates a family.
///
/// A CLOSED set of the four families the system ships, so no choice waits for a
/// font someone would have to install: Inter is left out on purpose. Which CSS
/// family list each one paints is the config's own
/// (`gentle_runtime::app_config::Font::css_stack`), never this enum's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum FontView {
    /// The reader's own interface font, and the family of a run that chose none.
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "arial")]
    Arial,
    #[serde(rename = "verdana")]
    Verdana,
    #[serde(rename = "georgia")]
    Georgia,
}

/// The four steps of the base text size (typography S2, S4), named exactly as the
/// approved artboard and the config file name them: `"90"`, `"100"`, `"110"` and
/// `"125"` over the 14px base the window draws today.
///
/// A CLOSED set and a UNIT value: no free number reaches a page, and 150% is out
/// by the artboard.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum FontSizeView {
    #[serde(rename = "90")]
    S90,
    /// The base size, and the size of a run that chose none.
    #[default]
    #[serde(rename = "100")]
    S100,
    #[serde(rename = "110")]
    S110,
    #[serde(rename = "125")]
    S125,
}

/// The widths of the resizable panels, in logical pixels: the left sidebar, the
/// right status panel, the agent/subagent thread drawer and the terminal view
/// that shares the right panel (with a wider range of its own).
///
/// The ranges live in the config's own layout module (`gentle_runtime::app_config`)
/// and are enforced there; this is only the shape both sides read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PanelWidthsView {
    pub sidebar: u32,
    pub status: u32,
    pub thread: u32,
    pub terminal: u32,
}

impl Default for PanelWidthsView {
    fn default() -> Self {
        let widths = gentle_runtime::app_config::PanelWidths::default();
        Self {
            sidebar: widths.sidebar,
            status: widths.status,
            thread: widths.thread,
            terminal: widths.terminal,
        }
    }
}

/// The two languages the app's own words can be written in (0.2.0, S4), named
/// exactly as the config file stores them and as the web's dictionaries are
/// keyed: one spelling for the stored value, the contract and the copy module,
/// so no side translates a language's own name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum LanguageView {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "es")]
    Es,
}

/// When the app notifies the user about a chat that needs them (notifications
/// S4), named exactly as the config file stores it: one spelling for the stored
/// value, the contract and the Settings pane, so no side translates a mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum NotificationsMode {
    /// A tone and a system notification, only while the window is not in front.
    /// The mode of a run that chose none.
    #[serde(rename = "when-unfocused")]
    WhenUnfocused,
    /// Nothing: no tone, no system notification, whatever the window is doing.
    #[serde(rename = "off")]
    Off,
}

/// Which shell a new terminal tab starts (settings-improvements T1), named
/// exactly as the config file stores it: one spelling for the stored value, the
/// contract and the Settings pane, so no side translates a shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
pub enum TerminalShellView {
    /// The platform discovery order.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "pwsh")]
    Pwsh,
    #[serde(rename = "windows-powershell")]
    WindowsPowerShell,
    #[serde(rename = "cmd")]
    Cmd,
    #[serde(rename = "git-bash")]
    GitBash,
}

/// The cursor shape the terminal draws (settings-improvements T1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
pub enum TerminalCursorStyleView {
    #[default]
    #[serde(rename = "block")]
    Block,
    #[serde(rename = "underline")]
    Underline,
    #[serde(rename = "bar")]
    Bar,
}

/// What a right click inside the terminal does (settings-improvements T1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
pub enum TerminalRightClickView {
    #[default]
    #[serde(rename = "smart")]
    Smart,
    #[serde(rename = "paste")]
    Paste,
    #[serde(rename = "copy")]
    Copy,
}

/// The Terminal preferences this run holds (settings-improvements T1), as the
/// config remembers them: default shell, font size, scrollback, cursor blink,
/// cursor style and right-click behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalPrefsView {
    pub shell: TerminalShellView,
    pub font_size: u32,
    pub scrollback: u32,
    pub cursor_blink: bool,
    pub cursor_style: TerminalCursorStyleView,
    pub right_click: TerminalRightClickView,
}

impl Default for TerminalPrefsView {
    fn default() -> Self {
        let prefs = gentle_runtime::app_config::TerminalPrefs::default();
        Self {
            shell: TerminalShellView::Auto,
            font_size: prefs.font_size,
            scrollback: prefs.scrollback,
            cursor_blink: prefs.cursor_blink,
            cursor_style: TerminalCursorStyleView::Block,
            right_click: TerminalRightClickView::Smart,
        }
    }
}

/// Which markdown view the file drawer opens in (settings-improvements T1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Type)]
pub enum MarkdownModeView {
    #[default]
    #[serde(rename = "preview")]
    Preview,
    #[serde(rename = "split")]
    Split,
    #[serde(rename = "edit")]
    Edit,
}

/// The Files / Editor preferences this run holds (settings-improvements T1), as
/// the config remembers them: default markdown view, font size, tab size, word
/// wrap and the large-file highlight threshold in kilobytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EditorPrefsView {
    pub markdown_view: MarkdownModeView,
    pub font_size: u32,
    pub tab_size: u32,
    pub word_wrap: bool,
    pub highlight_limit_kb: u32,
}

impl Default for EditorPrefsView {
    fn default() -> Self {
        let prefs = gentle_runtime::app_config::EditorPrefs::default();
        Self {
            markdown_view: MarkdownModeView::Preview,
            font_size: prefs.font_size,
            tab_size: prefs.tab_size,
            word_wrap: prefs.word_wrap,
            highlight_limit_kb: prefs.highlight_limit_kb,
        }
    }
}

/// One gentle-desk alert that can play a configured Gentle Shell sound
/// (notification-sounds T2): reply → agent.completed, needs-you →
/// agent.attention, failure → agent.failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum NotificationAlert {
    Reply,
    NeedsYou,
    Failure,
}

/// The bundled tones Gentle Shell publishes (`builtin:success|error|attention`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum NotificationBuiltInTone {
    Success,
    Error,
    Attention,
}

/// What one alert's tone selector shows: off, a bundled tone, or a custom file
/// configured in Gentle Shell (the path stays in notifications.json).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum NotificationToneView {
    Off,
    Success,
    Error,
    Attention,
    Custom,
}

/// How the shared notifications.json read: missing, valid, or rejected as
/// Gentle Shell would reject it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum NotificationPolicyState {
    Missing,
    Valid,
    Invalid,
    Unreadable,
}

/// One alert row of the shared sound settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct NotificationSoundRow {
    pub alert: NotificationAlert,
    /// Whether this alert currently has a sound (not `null` in the file).
    pub on: bool,
    pub tone: NotificationToneView,
    /// The file name of the custom sound when `tone` is `Custom`.
    pub custom: Option<String>,
}

/// The shared Gentle Shell notification sound settings the pane draws.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct NotificationSoundsView {
    /// The notifications.json path, for the pane's file line and warnings.
    pub file: String,
    pub state: NotificationPolicyState,
    /// The master sounds switch.
    pub enabled: bool,
    pub rows: Vec<NotificationSoundRow>,
}

/// What one per-alert Test says: it played, or why it did not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum NotificationTestOutcome {
    Played,
    FileMissing,
    FileInvalid,
    FileUnreadable,
    SoundsOff,
    AlertOff,
    Busy,
    CacheUnavailable,
    CacheWrite,
    NoPlayer,
    StartFailed,
    Exited,
    TimedOut,
    WaitFailed,
}

/// The outcome of one test playback, with the player's own detail line when an
/// error carries one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct NotificationTestView {
    pub played: bool,
    pub outcome: NotificationTestOutcome,
    pub detail: Option<String>,
}

/// Where Tailscale stands for the phone section (phone-access T1b, S3, S7): the
/// facts read from `tailscale status --json`, or the reason they could not be
/// read.
///
/// Three states and no fourth: the section has to tell "not read yet" (the
/// switch was just turned on) from "no Tailscale here" (state C of the approved
/// artboard), because the first is a moment and the second is what the user has
/// to fix.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum PhoneTailnetView {
    /// Nothing was read yet: the switch is on and the CLI has not answered.
    #[default]
    Unread,
    /// This computer is on a tailnet: the MagicDNS name the phone opens, and
    /// whether an owner was read for the login the admission compares against.
    Ready {
        machine: String,
        owner_verified: bool,
    },
    /// Tailscale is not on this computer, does not answer, or reports no owner.
    /// `reason` is the shell's own line - English, like every refusal the
    /// server words - kept for the dot's tooltip; the pane draws its own
    /// localized one under it (S7).
    Unavailable { reason: String },
}

/// The closed outcome of the last send attempt, as Settings draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PhonePushOutcomeView {
    /// The push service accepted it.
    Ok,
    /// The subscription is gone (404/410).
    Gone,
    /// The push service throttled it (429).
    Throttled,
    /// Any other HTTP status refused it.
    Refused,
    /// The request failed before an HTTP response.
    Network,
}

/// The closed vocabulary of network failures a device line may show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum PhonePushNetworkView {
    /// The request ran out of its timeout budget.
    Timeout,
    /// The connection could not be established.
    Connect,
    /// Any other transport failure.
    Other,
}

/// One recorded send attempt: its closed outcome and time, never the endpoint,
/// payload or response body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhonePushLastResultView {
    /// Which kind of outcome the last attempt had.
    pub outcome: PhonePushOutcomeView,
    /// The HTTP status for gone/refused outcomes, `None` otherwise.
    pub status: Option<u16>,
    /// The closed network failure kind for network outcomes, `None` otherwise.
    pub network: Option<PhonePushNetworkView>,
    /// Epoch milliseconds of the attempt.
    pub at_ms: f64,
}

/// One stored Web Push subscription as Settings › Phone draws it (web-push S3,
/// T5): the fixed-vocabulary device label, the two times the store records and
/// the outcome of its last send attempt. The endpoint and the browser keys never
/// leave the store through this view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhonePushDeviceView {
    /// The fixed-vocabulary label derived from the User-Agent (e.g. `Android · Chrome`).
    pub label: String,
    /// When the subscription was created or replaced, epoch milliseconds. An
    /// `f64` like every other millisecond timestamp on this wire (the generated
    /// bindings refuse a 64-bit integer).
    pub created_at: f64,
    /// When a push last succeeded, `None` until one does.
    pub last_push_at: Option<f64>,
    /// The outcome of the last send attempt, `None` until one runs.
    pub last_result: Option<PhonePushLastResultView>,
}

/// One paired machine of the hub's directory as the desktop's Settings › Phone
/// draws it (phone-hub T5b, S1-S3): the opaque id, display name, tailnet base
/// URL, derived online state and last seen (epoch seconds, as an `f64` like
/// every other timestamp on this wire). The pairing token never travels here,
/// and the phone's own `api/machines` route stays without the base URL.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneHubMachineView {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub online: bool,
    /// Epoch seconds of the last observed seen moment, `None` until one exists.
    pub last_seen: Option<f64>,
}

/// The Settings section's whole slice (phone-access T1b, S2, S3, S7, S8): the
/// switch, what the server is listening on, the facts Tailscale reports, whether
/// the access is already published, and the copyable lines.
///
/// Every string the section draws is DERIVED here and never assembled by the
/// page: the serve line, the address and the loopback addresses are the server's
/// own facts, so the pane cannot print an address the server is not serving. The
/// words are the copy module's (`settings/phone-copy.ts`), in both languages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneView {
    /// Whether the switch is on, as the app config remembers it (S2).
    pub on: bool,
    /// Whether the loopback server is listening right now. A switch that is on
    /// with `running` false is the state a failed start leaves, and
    /// [`notice`](Self::notice) says why.
    pub running: bool,
    /// The one port the bridge serves on and the serve line prints.
    pub port: u16,
    /// The secret path prefix the running server compares, `None` while nothing
    /// runs: the address on the phone is never shown for a server that is not
    /// there.
    pub prefix: Option<String>,
    /// The exact line the user runs once, `tailscale serve --bg
    /// http://127.0.0.1:<port>/<prefix>` (S2, S8). `None` while nothing runs.
    pub command: Option<String>,
    /// The address the phone opens, `https://<machine>/`, once the MagicDNS
    /// name is known (S8). `None` before the facts answer - the pane never
    /// guesses a machine name.
    ///
    /// It is the ROOT of the tailnet host and never `/<prefix>/`: the serve line
    /// [`command`](Self::command) prints mounts `/` and proxies to the secret
    /// path, so Tailscale prepends that path itself. The root arrives at the
    /// server as `/<prefix>/` (the shell), while a prefixed address would arrive
    /// as `/<prefix>/<prefix>/`, which is a 404.
    pub address: Option<String>,
    /// The loopback addresses actually bound (`127.0.0.1:47480`, `[::1]:47480`),
    /// so the section states where it listens instead of claiming broadly.
    pub listening: Vec<String>,
    /// What Tailscale reports, or why it reports nothing.
    pub tailnet: PhoneTailnetView,
    /// Whether `tailscale serve status --json` shows this server's port
    /// proxied at this prefix (L7): once true the setup steps fold away.
    pub published: bool,
    /// Why the server did not start (a port another process holds, a secret that
    /// could not be kept), as one plain line. `None` while it runs or while the
    /// switch is off.
    pub notice: Option<String>,
    /// Whether Web Push notifications are on, as the app config remembers it
    /// (web-push S1, S3, T5). OFF stores no subscription and sends nothing.
    pub push: bool,
    /// The devices currently subscribed, as the push store holds them. Empty
    /// while notifications are off or no device has subscribed yet.
    pub push_devices: Vec<PhonePushDeviceView>,
    /// This machine's hub agent pairing token, shown on its own Settings like the
    /// secret prefix is (phone-hub T5b, S2, S3): `None` until one is generated.
    /// It travels only over the local Tauri bridge, never to the phone.
    #[serde(default)]
    #[specta(optional)]
    pub hub_agent_token: Option<String>,
    /// The hub's paired machines as the desktop draws them (phone-hub T5b): id,
    /// name, base URL, online and last seen. The phone's own `api/machines` view
    /// remains without the URL.
    #[serde(default)]
    #[specta(optional)]
    pub hub_machines: Vec<PhoneHubMachineView>,
    /// Whether this machine is connected to a hub as an agent (phone-hub T4):
    /// a valid owner-only `hub-client.json` exists and its token is usable. The
    /// pairing token itself never travels in the view.
    #[serde(default)]
    #[specta(optional)]
    pub hub_client_connected: bool,
    /// The hub events URL this agent reports finished replies to (phone-hub
    /// T4), when connected; `None` otherwise. Never the pairing token.
    #[serde(default)]
    #[specta(optional)]
    pub hub_client_url: Option<String>,
}

impl Default for PhoneView {
    /// The slice of a run whose switch is off and whose CLI read nothing: what
    /// a payload written before this field existed reads as.
    fn default() -> Self {
        Self {
            on: false,
            running: false,
            port: crate::phone::PORT,
            prefix: None,
            command: None,
            address: None,
            listening: Vec::new(),
            tailnet: PhoneTailnetView::Unread,
            published: false,
            notice: None,
            push: false,
            push_devices: Vec::new(),
            hub_agent_token: None,
            hub_machines: Vec::new(),
            hub_client_connected: false,
            hub_client_url: None,
        }
    }
}

/// One provider the phone's Settings account section lists (pwa-parity S11,
/// T13a): the same name, status and reason the desktop Account pane draws, and
/// never a value, key, token or account identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneAccountView {
    pub name: String,
    pub status: ProviderStatusView,
    /// The shell's own reason, when it gave one without a machine path.
    pub reason: Option<String>,
}

/// The phone's view of Web Push (pwa-parity S11, T13a): whether the flag is ON
/// and the stored devices, in the same safe device view Settings draws. The
/// endpoint, browser keys and VAPID key never travel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhonePushSettingsView {
    pub enabled: bool,
    pub devices: Vec<PhonePushDeviceView>,
}

/// The phone's safe Settings view (pwa-parity S11, T13a): the current
/// preferences, account status names only and phone push status/devices.
///
/// Deliberately absent: the config folder, any absolute path, the secret
/// prefix, phone access state, and every credential or key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneSettingsView {
    pub theme: ThemeView,
    pub font: FontView,
    pub font_size: FontSizeView,
    pub language: Option<LanguageView>,
    pub notifications: NotificationsMode,
    pub terminal: TerminalPrefsView,
    pub editor: EditorPrefsView,
    /// Provider names, status and sanitized reasons only.
    pub account: Vec<PhoneAccountView>,
    pub phone_push: PhonePushSettingsView,
}

// ---------------------------------------------------------------------------
// The phone's own contract (phone-access S4, T2): the snapshots the three GET
// streams carry to the PWA. Nothing of them is drawn by the window, and nothing
// of `ViewState` is reused whole: these are the slices a phone needs, built from
// the app's FULL state so a chat the desktop is not showing is still drivable to
// the last row.
// ---------------------------------------------------------------------------

/// How many chats one inbox snapshot carries at most.
///
/// The app's open set is small (a handful of chats with children), but a bound is
/// a bound: the tail of a huge set is dropped and
/// [`PhoneInboxView::total`] says how many there really are, so nothing is
/// silently mislaid.
pub const MAX_PHONE_CHATS: usize = 64;

/// How many agent cards one chat's agents slice carries at most, in the child's
/// own order (running first, then the finished ones - the panel's merge rule).
/// [`PhoneAgentsView::total`] carries the full count.
pub const MAX_PHONE_AGENTS: usize = 32;

/// How many saved sessions one list snapshot carries at most (phone-sessions
/// S1): the same pattern [`MAX_PHONE_CHATS`] follows beside the open set.
///
/// [`PhoneSavedView::total`] carries how many the app really has saved and not
/// open, so a phone shown fewer rows than there are can say so instead of
/// quietly lying.
pub const MAX_SAVED: usize = 50;

/// How many workspace chips one saved list carries at most (phone-sessions S8).
/// The chips are the workspaces with saved sessions, most recent first;
/// [`PhoneSavedView::workspaces`] is bounded while the list's own `total` stays
/// the real count for whichever filter was asked for.
pub const MAX_PHONE_WORKSPACES: usize = 32;

/// How many child folders one phone folders listing carries at most (pwa-parity
/// S10, T10). The list is sorted before it is cut, so a phone shown fewer names
/// still has the first ones in the folder's own order.
pub const MAX_PHONE_FOLDERS: usize = 200;

/// Which card of the inbox a chat is drawn in (phone-access S4, T2; artboard
/// `design/phone-access/02-pwa.html`, screen A: Te necesitan / Trabajando /
/// Respuesta nueva / Abiertos).
///
/// The six marked states are exactly [`ChatActivityMark`]'s, chosen by the same
/// rule (`gentle_runtime::badge::Badge::on`), and `Idle` is the seventh the
/// phone needs and the window's badge list does not: the inbox lists EVERY open
/// chat, so the quiet ones carry a mark of their own instead of being absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum PhoneMarkView {
    /// Nothing running and nothing waiting to be read.
    Idle,
    Working,
    Queued,
    Opening,
    NewReply,
    NeedsAttention,
    Ended,
}

impl PhoneMarkView {
    /// The phone's name for a mark the window draws: the same meaning, spelled
    /// once more so the reading side has one closed set. `Idle` has no window
    /// counterpart and never comes from here.
    pub(crate) fn of(mark: ChatActivityMark) -> Self {
        match mark {
            ChatActivityMark::Working => Self::Working,
            ChatActivityMark::Queued => Self::Queued,
            ChatActivityMark::Opening => Self::Opening,
            ChatActivityMark::NewReply => Self::NewReply,
            ChatActivityMark::NeedsAttention => Self::NeedsAttention,
            ChatActivityMark::Ended => Self::Ended,
        }
    }
}

/// One chat as the phone's inbox lists it (phone-access S4, T2): what a card of
/// screen A draws, and nothing a stranger could use.
///
/// No path travels: `workspace` is the LABEL the desktop's folder chip draws
/// (`SessionItem::project`, the last segment of the chat's folder), never the
/// directory. The title is the header's own (`sessions::view::header_title`), so
/// the phone and the window name the same chat the same way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneChatView {
    /// The id the other two routes take back: the very text
    /// `ViewState::foreground_chat` carries.
    pub id: String,
    pub title: String,
    /// The chat's folder, by name: the label the window draws, `None` for a chat
    /// whose session row does not exist yet.
    pub workspace: Option<String>,
    /// The model this chat's own child reported, by name, `None` until that
    /// child answers `get_state` (the app remembers it per chat,
    /// `Chats::model`).
    pub model: Option<String>,
    /// The mark the inbox groups it under.
    pub mark: PhoneMarkView,
    /// The OPAQUE id of the workspace this chat belongs to (phone-sessions S8):
    /// the same id the saved list's chips carry, so the PWA can filter the
    /// cards it already draws without a second list and without a path. `None`
    /// for a chat with no folder at all.
    pub workspace_id: Option<String>,
    /// Whether this is the chat the DESKTOP has in front. The phone may open any
    /// chat, so this is information, never a gate.
    pub foreground: bool,
    /// One line of what is happening there: the pending question, the last step
    /// an agent ran, or the last thing the chat said (bounded).
    pub preview: Option<String>,
    /// How long ago the chat's session file last moved, in milliseconds, read
    /// with THIS server's clock so a phone whose clock is off still reads it
    /// right (`None` for a chat with no session row).
    pub age_ms: Option<f64>,
    /// The agents of this chat and how many of them are running.
    pub agents: u32,
    pub agents_running: u32,
}

/// What the phone draws its own chrome with (phone-access S5): the language this
/// app's words are written in and the theme this run paints.
///
/// Both are the DESKTOP's choice, carried so the phone has none of its own: the
/// PWA writes `data-theme` on its root element from `theme` (the six blocks of
/// `theme.css` are the same stylesheet the window draws with), and the words of
/// its chrome are the app's dictionary in `language`. A page keeps no copy - no
/// `localStorage` - for the reason `theme/paint.ts` gives: a second copy could
/// disagree with the config and would outlive it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneChromeView {
    pub language: LanguageView,
    pub theme: ThemeView,
}

/// The inbox as one snapshot carries it (phone-access S4, T2): every chat this
/// app has open, and when the snapshot was built.
///
/// The chats are BOUNDED ([`MAX_PHONE_CHATS`]):
/// `total` is how many the app really has open, so a phone that is shown less
/// than the whole set can say so instead of quietly lying.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneInboxView {
    /// When this snapshot was built, in epoch milliseconds by the server's own
    /// clock.
    pub at_ms: f64,
    /// How many chats the app has open.
    pub total: u32,
    /// One row per chat the app has open, in the app's own id order.
    pub chats: Vec<PhoneChatView>,
    /// The look and the words the phone's chrome draws with (S5).
    pub chrome: PhoneChromeView,
}

/// One of a chat's agents as screen C of the artboard draws a card: the panel's
/// own row ([`HelperRowView`]) plus the child's OWN clock for that card
/// (status-panel S10), so the phone states a time only where the child did.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneAgentView {
    /// The id the agent route takes back.
    pub id: String,
    pub title: String,
    pub agent: String,
    pub status: HelperStatusView,
    pub status_label: String,
    pub turns: u32,
    pub tool_calls: u32,
    /// The step the agent is on or was last on, when it reported one.
    pub last_step: Option<String>,
    pub error: Option<String>,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

/// A chat's agents as one snapshot carries them (phone-access S4, T2): the
/// panel's counters line and counts, the chat's total clock, and the cards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneAgentsView {
    /// The counters line the desktop panel draws, from the runtime's own rule.
    pub summary_line: String,
    pub running: u32,
    pub queued: u32,
    pub waiting: u32,
    pub finished: u32,
    /// How many agents this chat has: the app's own count, even when
    /// [`rows`](Self::rows) carries fewer ([`MAX_PHONE_AGENTS`]).
    pub total: u32,
    /// The earliest start the children reported, and the latest end - `None`
    /// while any agent still runs. Both are the children's own times: the phone
    /// derives the elapsed total from them and never from a clock of this app's.
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
    pub rows: Vec<PhoneAgentView>,
}

/// One model the phone may pick for a chat (pwa-parity S6): the provider and the
/// model id the action sends back, and the name the sheet draws.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneModelView {
    pub provider: String,
    pub model_id: String,
    pub name: String,
}

/// One chat's context usage, as its child last reported it (pwa-parity S6). Each
/// reading is optional: a child that reports none leaves it null, never zero.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneContextView {
    /// The tokens the context holds, when the child counted them.
    pub tokens: Option<f64>,
    /// The model's context window, the denominator of `percent`.
    pub window: Option<f64>,
    /// The share of the window in use, as the child computed it.
    pub percent: Option<f64>,
}

/// One chat's composer options (pwa-parity S6): the model and thinking level the
/// chat's own child reported, the lists that child offers, and its context
/// usage. Per chat, so the phone can read and change them for a chat the desktop
/// window is not on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneComposerView {
    /// The chat's current model, `None` until its child answered.
    pub model: Option<PhoneModelView>,
    /// The chat's thinking level; `None` is unknown, not off.
    pub thinking_level: Option<String>,
    /// The thinking levels the chat's model supports, as its child listed them.
    pub thinking_levels: Vec<String>,
    /// The models the chat's child offers, empty until it answers
    /// `get_available_models` (`POST api/chat/composer` asks).
    pub models: Vec<PhoneModelView>,
    /// The chat's context usage, `None` until its child reported a reading.
    pub context: Option<PhoneContextView>,
}

/// One prompt waiting in a chat's queue (pwa-parity S7): the id the queue gave
/// it (the one `TakeQueuedPrompt` takes) and its text, verbatim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneQueuedPromptView {
    pub id: u32,
    pub text: String,
}

/// The screen's own apply dialog as the phone carries it (pwa-parity S11,
/// T13c): the child's own title and message, verbatim, and the profile and mode
/// the dialog is about. The confirmation token stays on the computer in that
/// chat's profile work and never travels to the phone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneProfileApplyConfirmationView {
    /// The profile the dialog is about, as the child echoed it.
    pub profile: String,
    /// The mode it asks about (`default` today: `session` never asks).
    pub mode: ApplyModeView,
    /// The child's own title, verbatim.
    pub title: String,
    /// The child's own message (the diff and the question), verbatim.
    pub message: String,
}

/// One chat's profile view as the phone reads it (pwa-parity S11, T13c): the
/// desktop Profile tab's own data for `chat_id`, read-only, with the apply
/// state and the apply confirmation prompt stripped of its token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneProfileView {
    /// The chat this view belongs to.
    pub chat_id: String,
    /// The profile this chat BOUND, `None` for a chat that uses the default.
    pub bound: Option<String>,
    /// Whether `bound` came from the chat's session file.
    pub bound_from_session_file: bool,
    /// The layer the session file recorded the binding for.
    pub bound_origin: Option<String>,
    /// The profiles store's `active`.
    pub default_profile: Option<String>,
    /// Every profile the store defines, in the order it reports them.
    pub profiles: Vec<ChatProfileDefinitionView>,
    /// The pins as this chat's own worktree resolves them.
    pub pins: Option<ChatProfilePinsView>,
    /// How each of the three stores answered.
    pub stores: ChatProfileStoresView,
    /// Whether a save of this profile's mode is in flight.
    pub saving: bool,
    /// Whether the last mode-save attempt failed.
    pub save_failed: bool,
    /// Whether the last controlled-engineering save failed.
    pub controlled_failed: bool,
    /// Whether an apply of this chat's profile is in flight.
    pub applying: bool,
    /// The one short line the last apply that wrote nothing left.
    pub apply_notice: Option<ChatProfileApplyNoticeView>,
    /// The child's own answer to the last apply that RAN, verbatim.
    pub apply_answer: Option<ChatProfileApplyAnswerView>,
    /// The child's own apply confirmation dialog, without its token.
    pub apply_confirmation: Option<PhoneProfileApplyConfirmationView>,
    /// Whether the last fallback-chain save failed.
    pub chain_failed: bool,
    /// Whether the last agent-row save failed.
    pub agents_failed: bool,
    /// Whether the last profile creation failed.
    pub new_profile_failed: bool,
    /// Whether the last new-chain write failed.
    pub new_chain_failed: bool,
    /// Whether the last pin write failed.
    pub pin_failed: bool,
    /// The one line a rename, duplicate or delete that did not finish left.
    pub manage_notice: Option<ChatProfileManageNoticeView>,
}

/// One chat as the phone's chat screen draws it (phone-access S4, T2; artboard
/// screens B and C): the same row the inbox lists, its live thread window, the
/// question it waits on, and its agents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneChatDetailView {
    /// When this snapshot was built, by the server's clock.
    pub at_ms: f64,
    /// The row the inbox draws for the same chat, so one chat reads the same
    /// wherever it is shown.
    pub chat: PhoneChatView,
    /// Whether that chat's child is running a turn right now.
    pub working: bool,
    /// The thread's tail, oldest row first and newest last, in the window's own
    /// shapes ([`ChatItemView`]): the phone draws a message, a reasoning row and
    /// a tool card with the components the window uses.
    pub items: Vec<ChatItemView>,
    /// How many older rows the window left out.
    pub dropped: u32,
    /// Whether this chat's row list has reached its first settled state
    /// (phone-loading-thumbs T5/S6): `true` once the chat holds rows of its own,
    /// its child answered `get_messages` (an empty answer is an answer), its child
    /// is gone so no answer will come, or it is a new chat with no stored history
    /// to wait for. `false` while a stored chat's history is still on its way with
    /// an empty thread - the fact the phone draws its loading screen from instead
    /// of the empty-chat text. Absent in a payload written before this field
    /// existed, which reads as loaded.
    #[serde(default = "rows_loaded_default")]
    #[specta(optional)]
    pub rows_loaded: bool,
    /// The first question the chat waits on, in the shape the window answers.
    pub dialog: Option<DialogView>,
    /// How many questions the chat waits on in all, `dialog` being the FIRST of
    /// them. The phone answers one at a time, in the composer's place (artboard
    /// `03-pwa-actions.html`, G, L12), and this is the count that lets it say
    /// "Pregunta 1 de N" instead of pretending no other waits. `1` is the ordinary
    /// case and `0` means nothing waits.
    pub dialogs: u32,
    pub agents: PhoneAgentsView,
    /// How many prompts of this chat wait above its composer, up to two
    /// (composer-queued-redesign S2): the phone's dock allows a second send and
    /// waits at the cap. Optional so a snapshot written before it existed reads
    /// as `0`.
    #[serde(default)]
    #[specta(optional)]
    pub queued_prompts: u32,
    /// The prompts waiting in this chat's queue, oldest first (pwa-parity S7):
    /// what the phone's queued rows draw, each with the id an edit or a drop
    /// names. Absent in a payload written before it existed, which reads as
    /// none.
    #[serde(default)]
    #[specta(optional)]
    pub queued: Vec<PhoneQueuedPromptView>,
    /// The chat's own Tareas tab (phone-todo T1/S1), projected from the same
    /// `panel.todo` the desktop panel draws and in the desktop's own shapes
    /// ([`PanelTodoView`]): the phone and the window show one list, never a
    /// second count. `None` until the child answered a todo; an answer with no
    /// items is an empty list, which the phone draws as its empty state.
    pub todo: Option<PanelTodoView>,
    /// The chat's own Cambios tab (pwa-parity S9), projected from the same
    /// `panel.changes` the desktop panel draws and in the desktop's own shapes
    /// ([`PanelChangesView`]). `None` until the child answered changes; absent
    /// in a payload written before it existed, which reads as none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub changes: Option<PanelChangesView>,
    /// The chat's own Trabajos tab (pwa-parity S9), projected from the same
    /// `panel.jobs` the desktop panel draws and in the desktop's own shapes
    /// ([`PanelJobsView`]). `None` until the child answered jobs; absent in a
    /// payload written before it existed, which reads as none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub jobs: Option<PanelJobsView>,
    /// The chat's own Revisión tab (pwa-parity S9), projected from the same
    /// `panel.review` and `panel.review_change` the desktop panel draws and in
    /// the desktop's own shapes ([`PanelReviewView`]). `None` until the child
    /// answered the review mode or its live review state; absent in a payload
    /// written before it existed, which reads as none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub review: Option<PanelReviewView>,
    /// The chat's own profile (pwa-parity S11, T13c): its bound profile, the
    /// definitions, pins and apply state, read-only and tokenless. `None` until
    /// the chat's child answered a profile read; absent in a payload written
    /// before it existed, which reads as none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub profile: Option<PhoneProfileView>,
    /// This chat's composer options and context usage (pwa-parity S6): its
    /// model, thinking level, the lists its child offers and its context.
    pub composer: PhoneComposerView,
    /// The look and the words the phone's chrome draws with (S5). Carried by
    /// every snapshot, not only the inbox's: a page opened straight at a chat
    /// (a deep link, a reload) never asks for the inbox, and it must still draw
    /// in this run's theme and language.
    pub chrome: PhoneChromeView,
}

/// The default of a snapshot written before `rows_loaded` existed: an older
/// payload that carries no such field is a loaded snapshot, never a stuck spinner.
fn rows_loaded_default() -> bool {
    true
}

/// One agent's thread as screen D draws it (phone-access S4, T2): the panel's
/// own thread slice, the chat it belongs to, and that agent's own card.
///
/// [`HelperThreadView`] is reused whole: the items are the panel's (`Said`,
/// `Thinking`, `Note`, `Tool` with the chat's own payload bounds), so the phone
/// cannot draw a step the window would draw differently.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneAgentThreadView {
    /// When this snapshot was built, by the server's clock.
    pub at_ms: f64,
    /// The chat the agent belongs to.
    pub chat_id: String,
    pub thread: HelperThreadView,
    /// The agent's own card as the agents screen draws it (phone-access S5,
    /// screen D): the panel's row beside the child's OWN clock, the same
    /// [`PhoneAgentView`] screen C's card carries. Screen D's header writes that
    /// card's meta - the counts and the child's time - so the header and the card
    /// can never disagree, and no clock is derived a second time here.
    pub agent: PhoneAgentView,
    /// The look and the words the phone's chrome draws with (S5).
    pub chrome: PhoneChromeView,
}

/// One saved session as the phone's list draws it (phone-sessions S1): a stored
/// session the app does NOT hold open.
///
/// No path travels, in either direction. `id` is an opaque name this run issues
/// for the session and the only thing the transcript route accepts: a value the
/// app's own session index does not hold is answered as an unknown topic (404)
/// before any file is touched (S3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneSavedChatView {
    /// The opaque id the transcript route takes back. Never a path, never a
    /// separator, and never anything the phone can turn into one.
    pub id: String,
    /// The stored title cut as the sidebar cuts it (the 32-character row rule),
    /// which the app applies when it hands the row over.
    pub title: String,
    /// The workspace LABEL the sidebar's folder chip draws, never its path.
    pub workspace: Option<String>,
    /// How many messages the session holds, from the app's own index.
    pub message_count: u32,
    /// How long ago the session file last moved, in milliseconds, by THIS
    /// server's clock (`None` for a row the app has no timestamp for).
    pub age_ms: Option<f64>,
}

/// One workspace chip of the saved list (phone-sessions S8): the OPAQUE id the
/// `workspace` query takes, the label the phone draws, and how many saved
/// sessions it holds.
///
/// The label is the sidebar's own naming rule (a repeated folder name extended
/// with the parent segments it takes to tell two workspaces apart), written
/// without a path separator: no chip can ever be read as a path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneWorkspaceView {
    /// The opaque id: what `GET /<prefix>/api/saved?workspace=<id>` filters by.
    pub id: String,
    /// The label the chip draws, never a path and never containing a separator.
    pub label: String,
    /// How many SAVED sessions (the ones that are not open) this workspace has.
    pub count: u32,
}

/// The saved sessions, as the phone's "Guardadas" list carries them
/// (phone-sessions S1): the stored sessions that are NOT open on the computer,
/// most recent first.
///
/// [`rows`](Self::rows) is BOUNDED ([`MAX_SAVED`]) and [`total`](Self::total) is
/// the real count FOR THE FILTER THAT WAS ASKED FOR, so a phone shown fewer rows
/// than there are can say so.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneSavedView {
    /// When this snapshot was built, in epoch milliseconds by the server's own
    /// clock.
    pub at_ms: f64,
    /// How many saved sessions match this request: the real count of the list,
    /// or of the one workspace it filtered by.
    pub total: u32,
    /// One row per saved session, most recent first.
    pub rows: Vec<PhoneSavedChatView>,
    /// The workspaces that hold saved sessions, most recent first and bounded
    /// ([`MAX_PHONE_WORKSPACES`]): what the PWA draws its chips from. Carried by
    /// a filtered list too, so one request keeps the chips and the rows in step.
    pub workspaces: Vec<PhoneWorkspaceView>,
    /// The look and the words the phone's chrome draws with (S5).
    pub chrome: PhoneChromeView,
}

/// One workspace the app knows, as `GET /<prefix>/api/workspaces` lists it
/// (phone-new-chat S2, T2): the opaque id `POST api/new` takes and the label the
/// phone draws. NO path travels: `id` is the existing SHA-256 name of the
/// workspace key and `label` is the sidebar's own naming rule written without a
/// path separator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneKnownWorkspaceView {
    /// The opaque workspace id: what `POST /<prefix>/api/new` accepts.
    pub id: String,
    /// The label the phone draws, never a path and never containing a separator.
    pub label: String,
}

/// The app's known workspaces as the phone's new-chat sheet lists them
/// (phone-new-chat S2, T2): config entries plus session-derived ones, in the
/// sidebar's own order and bounded by [`MAX_PHONE_WORKSPACES`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneWorkspacesView {
    /// How many workspaces the app knows, even when the bounded list carries
    /// fewer ([`MAX_PHONE_WORKSPACES`]).
    pub total: u32,
    /// The known workspaces, in the sidebar's order and bounded.
    pub workspaces: Vec<PhoneKnownWorkspaceView>,
}

/// One workspace's files as the phone's read-only file browser lists them
/// (pwa-parity S10, T10): relative normalized paths only, never the workspace's
/// own absolute path or display name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneTreeView {
    /// Every file under the workspace, relative and normalized with `/`.
    pub files: Vec<String>,
    /// The workspace held more files than the desktop's cap: the list is cut.
    pub truncated: bool,
}

/// One workspace's code search result as the phone reads it (pwa-parity S10,
/// T11): the desktop search's own matches and caps, with NO display folder - the
/// phone names the workspace by its opaque id and every match path is relative.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneSearchView {
    /// Matches found, bounded by the desktop search caps.
    pub matches: Vec<WorkspaceSearchMatchView>,
    /// How many matches `matches` carries.
    pub count: u32,
    /// The search stopped at a cap before finishing: the list is cut.
    pub truncated: bool,
}

/// The candidate child folders of one base folder, for adopting an existing
/// folder from the phone (pwa-parity S10, T10). Every path here is RELATIVE to
/// the base: `path` is `""` at the base and `a/b` under it, `parent` is the
/// relative parent (`None` at the base), and `folders` are child directory names
/// only. No absolute path ever travels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhoneFoldersView {
    /// The relative path of the folder being listed (`""` at the base).
    pub path: String,
    /// The relative parent of `path`, `None` when `path` is the base itself.
    pub parent: Option<String>,
    /// Child directory names only, sorted, no files, no symlinked folders, and
    /// bounded by [`MAX_PHONE_FOLDERS`].
    pub folders: Vec<String>,
    /// The folder held more subfolders than the bound: the list is cut.
    pub truncated: bool,
}

/// What a saved session's transcript answers (phone-sessions S2): the state the
/// screen words, and the bounded rows when there are any.
///
/// Two states, never a partial guess: a page is [`Ready`](Self::Ready) with the
/// rows it read, and a file this run cannot read is
/// [`Unreadable`](Self::Unreadable) rather than an empty thread that would read
/// as "this session said nothing". No file is too long to read: the transcript
/// is read backwards in pages (pwa-parity S4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum PhoneTranscriptStateView {
    /// The page's rows are here, in [`PhoneSavedThreadView::items`].
    Ready,
    /// The file is gone, unreadable, or outside this run's sessions store.
    Unreadable,
}

/// One page of one saved session's thread, READ-ONLY (phone-sessions S2;
/// pwa-parity S4): the row the list drew for the same session, the page of what
/// its file holds, whether older turns exist before it, and why there is nothing
/// when there is nothing.
///
/// [`items`](Self::items) is the SAME window the open chat's thread draws (up to
/// `THREAD_ITEMS` rows, oldest first, newest last) in the window's own shapes,
/// and every text row is capped, so one stored session can never cost this
/// server a body that grows with the length of its file. The phone reads a long
/// session in parts: `before` asks the page older than the rows it already holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PhoneSavedThreadView {
    /// When this snapshot was built, by the server's clock.
    pub at_ms: f64,
    /// The row the list draws for the same session, so the screen's header and
    /// its list row can never name it two ways.
    pub chat: PhoneSavedChatView,
    /// What the file answered (S2).
    pub state: PhoneTranscriptStateView,
    /// The page's rows, oldest row first: empty unless the state is `Ready`.
    pub items: Vec<ChatItemView>,
    /// Whether older messages exist before this page (pwa-parity S4): the phone
    /// asks the next earlier page with `before = items already loaded`, and the
    /// newest page of a session with `before = 0`.
    pub more: bool,
    /// The look and the words the phone's chrome draws with (S5).
    pub chrome: PhoneChromeView,
}

/// Where installing gentle-shell stands (shell-choice S4, gentle-shell-only T2).
/// It leaves `Idle` when the repair screen starts the install silently on mount.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum InstallView {
    #[default]
    Idle,
    Running,
    Done,
    /// The install ended badly; `message` is its exit code and the last lines
    /// of what it printed, bounded.
    Failed {
        message: String,
    },
}

/// What the app knows about the shell: whether the launcher resolves and where
/// installing it stands (shell-choice S1-S4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ShellView {
    /// Whether the `gentle-shell` launcher resolves on this machine. `true`
    /// until the app has looked, so a run that did not look never claims it is
    /// missing.
    pub launcher_found: bool,
    /// Where installing gentle-shell stands.
    pub install: InstallView,
}

/// What the user asked for, as the web side sends it. Only the intents the
/// current slice needs; the rest are added when their views arrive. The
/// explicit mapping into `gentle-app`'s [`gentle_app::Intent`] keeps this
/// enum free of every `crates/app` type.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum UiIntent {
    SendPrompt {
        text: String,
    },
    Abort,
    NewChat,
    /// Make that chat the foreground one, asking the host for its child.
    OpenChat {
        chat_id: String,
    },
    /// The same for a chat that did not exist before.
    OpenNewChat,
    /// Start the child of that chat, if this run never started one for it
    /// (welcome-screen T4, R2).
    ///
    /// A new chat is ALLOCATED when it opens and its process starts on this ask:
    /// the composer sends it the first time its box is focused for that chat, or
    /// when the first key lands in it, so opening a new session (or the app
    /// itself) starts no child and costs no process. Until the child answers, the
    /// chat is Opening and its composer is disabled with the reason it has today;
    /// the draft is kept and an Enter sends nothing.
    ///
    /// The ask is IDEMPOTENT by the state: a chat whose child was asked for
    /// already - Opening, working, queued, idle or ended - sends no command and
    /// changes nothing, so a focus and a keystroke can never start two children.
    /// A stored chat starts its child when it is opened, so it never needs this.
    EnsureStarted {
        chat_id: String,
    },
    /// Take one waiting prompt back into the composer (composer-queued-redesign
    /// S2): it leaves that chat's queue and the shell restores its attached
    /// images and marker references into the draft. Nothing is sent.
    TakeQueuedPrompt {
        chat_id: String,
        id: u32,
    },
    /// Start a NEW chat in the workspace at `path`: what the header's New
    /// session button (D2) and a workspace's own new-chat icon (D3) send. The
    /// web side decides which workspace is the current one and names it; the
    /// chat started here is the same new chat `OpenNewChat` starts, only in
    /// that folder, and never the legacy single-child `NewChat`.
    NewChatInWorkspace {
        path: String,
    },
    /// Fold or unfold the chats of the workspace at `path` in the sidebar (D8):
    /// the state is remembered in the app config, so it survives the run.
    SetWorkspaceCollapsed {
        path: String,
        collapsed: bool,
    },
    /// Fold every workspace of the sidebar at once: the collapse-all control of
    /// the header. The state is remembered in the app config like one row's fold
    /// (`SetWorkspaceCollapsed`), and a folder the history derived is remembered
    /// folded too.
    CollapseAllWorkspaces,
    /// Choose the window's theme (the v1 Appearance setting). The choice is
    /// remembered in the app config, so it survives the run, and the window's
    /// own chrome follows it ([`gentle_runtime::app_config::Theme`]).
    SetTheme {
        theme: ThemeView,
    },
    /// Choose the family and the base text size of the whole window (the
    /// Appearance section's Typography block, S1, S2).
    ///
    /// ONE intent carries both, because they are two choices of one block and
    /// they travel through the same single config edit: the pair is remembered in
    /// the app config, so it survives the run, and the page paints both from the
    /// re-emitted slice ([`FontView`], [`FontSizeView`]) before its first paint.
    /// The same pair again changes nothing, saves nothing and moves no revision.
    ///
    /// Nothing here touches a chat, and the window's own chrome is asked for
    /// nothing: the typography is the web's presentation alone (S5).
    SetFont {
        font: FontView,
        font_size: FontSizeView,
    },
    /// Resize the resizable panels (the left sidebar, the right status panel,
    /// the agent/subagent thread drawer and the terminal view), in logical
    /// pixels. The widths are clamped into their panels' ranges and remembered in
    /// the app config, so they survive the run, and re-emitted as the slice this
    /// call answers with ([`PanelWidthsView`]). The same widths again change
    /// nothing and save nothing.
    SetPanelWidths {
        sidebar: u32,
        status: u32,
        thread: u32,
        terminal: u32,
    },
    /// Choose the language the app's own words are written in (0.2.0, S2): the
    /// one tag the picker sent, stored in the app config so it survives the run,
    /// and re-emitted as the very slice this call answers with - the words change
    /// in this same tick, with no restart and no webview reload ([`LanguageView`]).
    /// The same language again changes nothing and saves nothing.
    SetLanguage {
        language: LanguageView,
    },
    /// Choose when the app notifies the user about a chat that needs them
    /// (notifications S4): while the window is not in front (the default), or
    /// never. The choice is remembered in the app config, so it survives the
    /// run, and re-emitted as the slice this call answers with. The same mode
    /// again changes nothing and saves nothing ([`NotificationsMode`]).
    SetNotifications {
        mode: NotificationsMode,
    },
    /// Choose the Terminal preferences (settings-improvements T1): default shell,
    /// font size, scrollback, cursor blink and cursor style. The values are
    /// clamped by the config, remembered in the app config, and re-emitted as the
    /// slice this call answers with. The same clamped preferences again change
    /// nothing and save nothing.
    SetTerminalPrefs {
        prefs: TerminalPrefsView,
    },
    /// Reset the Terminal preferences to their defaults. Already-default
    /// preferences change nothing and save nothing.
    ResetTerminalPrefs,
    /// Choose the Files / Editor preferences (settings-improvements T1): default
    /// markdown view, font size, tab size, word wrap and the large-file highlight
    /// threshold. Clamped by the config and re-emitted like the Terminal prefs.
    SetEditorPrefs {
        prefs: EditorPrefsView,
    },
    /// Reset the Files / Editor preferences to their defaults. Already-default
    /// preferences change nothing and save nothing.
    ResetEditorPrefs,
    /// Start the silent repair install of gentle-shell (the missing-shell
    /// screen sends this once on mount, and again on a retry after failure).
    /// Nothing installs without this intent.
    InstallShell,
    /// Look for the `gentle-shell` launcher once more ("Check again").
    CheckShellAgain,
    /// Run one update action in-app with captured output (gentle-shell-only
    /// T3, S3): the resolved launcher runs the shell's own command without a
    /// visible console, and its output streams into `ViewState.update_run`.
    /// A start while one is already running is refused honestly.
    RunUpdateAction {
        action: UpdateRunActionView,
    },
    /// Ask the running update action to stop, killing its whole process tree.
    StopUpdateRun,
    /// Clear the finished update run's block from the pane.
    ClearUpdateRun,
    /// Install or manage packages with a user-typed pi command line, rewritten
    /// to gentle-shell and streamed into the update-run bash block.
    RunPackageInstall {
        line: String,
    },
    /// Start the child of a chat that died again and reopen it (S3).
    RestartChat {
        chat_id: String,
    },
    /// Close one chat (0.1.14): stop that chat's child and take it off the open
    /// set, which is what the Updates pane's chats-closed gate counts. NOT a
    /// delete: nothing on disk changes and the session list keeps its row, so
    /// the row opens the chat again. A chat that is running a turn is refused,
    /// with the same rule and words the delete flow refuses with.
    CloseChat {
        chat_id: String,
    },
    /// Close EVERY open chat at once (close-chats S2, S3): each chat is closed
    /// through exactly what [`UiIntent::CloseChat`] does for it - its child is
    /// stopped and it leaves the open set the Updates pane's gate counts, while
    /// nothing on disk changes and the session list keeps its rows. A chat that
    /// is working is SKIPPED silently: closing it is refused by the same rule
    /// `CloseChat` refuses with (stopping a turn is the user's), so the count
    /// only reaches zero once nothing is running any more.
    CloseAllChats,
    /// Copy one message's raw markdown: the message is named by the id the
    /// thread was given ([`MessageView::id`]), and the copy itself is the
    /// shell's side effect, never the view's.
    CopyMessage {
        message_id: String,
    },
    DismissNotice {
        id: u32,
    },
    /// Answer the foreground chat's pending dialog, named by [`DialogView`]'s
    /// `id`. An id that is no longer pending answers nothing, so a second click
    /// on the same dialog never reaches the child twice.
    AnswerDialog {
        id: String,
        answer: DialogAnswer,
    },
    /// Open the thread of one delegated helper (T7b-2). The id is the one
    /// [`HelperRowView::id`] carried, and the reducer only selects a helper of
    /// the foreground chat: an id that names no task changes nothing.
    SelectHelper {
        helper_id: String,
    },
    /// Back from a helper's thread to the helpers list: the same intent the
    /// iced panel's Back sends (`crates/ui/src/app.rs`).
    CloseHelper,
    /// Read one background job's bounded output tail for the foreground chat;
    /// the answer travels back on [`PanelView::job_output`].
    ReadJobOutput {
        job_id: String,
    },
    /// Stop the RUNNING helper whose thread is open (helper-stop S2): one helper,
    /// never the chat. The id is the one [`HelperRowView::id`] carried, and the
    /// reducer only stops a helper of the foreground chat that is running and is
    /// that chat's own: any other id changes nothing and asks nothing of the
    /// child.
    StopHelper {
        helper_id: String,
    },
    /// Ask the child what models it offers: what the chip's dropdown shows
    /// (0.1.11). The answer travels back on
    /// [`ViewState::model_chip`].
    RequestModels,
    /// Make a model the session's model (RPC `set_model`). The chip updates
    /// from the reply's Model object, never from the choice alone.
    SelectModel {
        provider: String,
        model_id: String,
    },
    /// Set the session's thinking level (RPC `set_thinking_level`).
    SelectThinkingLevel {
        level: String,
    },
    /// Re-read THIS chat's own profile configuration (profiles-editor T2b-2,
    /// L11): the profiles, their fallback chains and the pin of that chat's
    /// worktree, asked of that chat's OWN child, which is the only one that knows
    /// them. The Profile tab sends it when it opens and when it asks again.
    /// Nothing is written, and a read that reached no store leaves the view as it
    /// was. The answer travels back on [`ViewState::chat_profile`], for that chat
    /// alone.
    RefreshChatProfile {
        chat_id: String,
    },
    /// Save ONE profile's orchestration mode, the way the terminal does: the
    /// value `profiles.json` stores under `workflow.<profile>.orchestratorMode`,
    /// which EVERY chat using that profile reads, never this chat alone (L20,
    /// L22).
    ///
    /// The write is the whole `profiles` document as this chat's own child read
    /// it, with only that profile's entry changed, preconditioned on the read's
    /// `writeTargets[global].writeRevision` (S2, S3), and it is followed by a
    /// fresh read of that chat's configuration. A write that did not happen - a
    /// stale token, a document the owner refuses, an apply in flight, a child
    /// that does not answer - changes nothing and leaves
    /// [`ChatProfileView::save_failed`] set, which the tab says in one short
    /// line and clears on the next successful read.
    SaveChatProfileMode {
        chat_id: String,
        /// The profiles store's own key for the profile (the one this chat uses).
        profile: String,
        /// The mode to store. `organic` is stored as the ABSENCE of the entry.
        mode: OrchestratorModeView,
    },
    /// Save ONE profile's controlled-engineering switch, the way gentle-pi's
    /// `workflow.<profile>.controlledEngineering` stores it: exact `true` when
    /// on, absent when off, preserving the sibling `orchestratorMode`
    /// (profile-controlled T1, S1).
    ///
    /// The write is the whole `profiles` document as this chat's own child read
    /// it, preconditioned on the read's `writeTargets[global].writeRevision`,
    /// and followed by a fresh read of that chat's configuration. A write that
    /// did not happen changes nothing and leaves
    /// [`ChatProfileView::controlled_failed`] set, cleared on the next successful
    /// read.
    SaveChatProfileControlledEngineering {
        chat_id: String,
        /// The profiles store's own key for the profile.
        profile: String,
        /// Whether controlled engineering is on.
        controlled_engineering: bool,
    },
    /// Apply one saved profile over THIS chat's own child (profiles-editor T3b,
    /// S4, S8, S9): the terminal's other two outcomes, which a save never
    /// reaches.
    ///
    /// `Use in this chat` ([`ApplyModeView::Session`]) binds the profile to the
    /// chat the intent names and to no other, so the other open chats keep the
    /// routing they started with. `Make default` ([`ApplyModeView::Default`]) is
    /// the channel's own global apply (L30 ruling 1): it writes the store's
    /// `active` and claims the routing of every new chat, and it is the only mode
    /// that answers `confirmation_required` - the screen's own dialog, whose
    /// title and message are shown AS THEY ARRIVED (L30 ruling 2) and whose
    /// `token` comes back in [`confirmation`](Self::ApplyChatProfile::confirmation)
    /// when, and only when, the human accepts.
    ///
    /// The answer travels back on [`ViewState::chat_profile`]: the buttons are
    /// disabled while it is in flight, the dialog is drawn verbatim, every answer
    /// that wrote nothing leaves one short notice
    /// ([`ChatProfileView::apply_notice`]), and every answer that RAN leaves the
    /// child's own notes, verbatim, in
    /// [`ChatProfileView::apply_answer`] - the only thing an `applied` answer that
    /// asked nothing says.
    ApplyChatProfile {
        chat_id: String,
        /// The profiles store's own key for the profile to apply.
        profile: String,
        mode: ApplyModeView,
        /// The token of the dialog that was SHOWN, and nothing else: a first
        /// apply carries none, and an empty or unrecognisable string is not a
        /// token at all - it is dropped, so the apply asks again and a fresh
        /// dialog (with a fresh token) answers instead of writing.
        confirmation: Option<String>,
    },
    /// Save ONE fallback chain of the used profile, the way the terminal edits
    /// `profile-fallbacks.json` (profiles-editor T5, S2, S3, L30-3): the chain of
    /// one agent, or the profile-wide `*` one, stored under
    /// `profiles.<profile>.<agent>`. Every chat using that profile reads it, never
    /// this chat alone.
    ///
    /// The write is the whole `profile_fallbacks` document as this chat's own
    /// child read it, with only that chain replaced, preconditioned on THAT
    /// store's `writeTargets[global].writeRevision` (S2, S3), and it is followed
    /// by a fresh read of that chat's configuration. The chain is checked against
    /// the owner's own rules before anything is sent (at most eight steps, a model
    /// per step, no model twice, never empty); a write that did not happen - a
    /// stale token, a document the owner refuses, an apply in flight, a child that
    /// does not answer - changes nothing and leaves
    /// [`ChatProfileView::chain_failed`] set, which the tab says in one short line
    /// and clears on the next successful read.
    SaveChatProfileChain {
        chat_id: String,
        /// The profiles store's own key for the profile (the one this chat uses).
        profile: String,
        /// The chain's own key: an agent's name, or `*` for the profile-wide one.
        agent: String,
        /// The chain as the user built it, in the order gentle-pi would move
        /// through it. An empty list is a page bug, not a way to delete a chain:
        /// the owner keeps no empty chain, so the shell refuses it too.
        steps: Vec<ChatProfileStepView>,
    },
    /// Save ONE agent row of the used profile, the way the terminal edits a
    /// profile's agent table (profiles-editor T4, S2, S3, S4): the row's `model`
    /// and its `thinking`, stored under `profiles.<profile>.<agent>`. Every chat
    /// using that profile reads it, never this chat alone.
    ///
    /// The route is the row's WHOLE route and not a patch: `None` in either cell
    /// CLEARS that member, and the pair is exactly what the two cells of that row
    /// hold, so a change of one still sends the other. `tier` and every member
    /// this editor does not name survive untouched, and no row is created: an
    /// agent key the store does not hold answers a refusal and nothing is
    /// written.
    ///
    /// The model is one of the models the app's own catalog pushed
    /// ([`ViewState::model_chip`]), spelled exactly as the catalog does; the
    /// effort is one of the seven gentle-pi writes. The write is the whole
    /// `profiles` document as this chat's own child read it, with only that row
    /// changed, preconditioned on THAT store's `writeTargets[global].writeRevision`
    /// (S2, S3), and it is followed by a fresh read of that chat's configuration.
    ///
    /// It STORES the definition and applies nothing (S4): no chat's routing moves,
    /// and making a profile usable is [`Self::ApplyChatProfile`]'s job and nobody
    /// else's. A write that did not happen - a stale token, a document the owner
    /// refuses, an apply in flight, a child that does not answer, a route the
    /// owner's rules refuse, a profile or agent the store does not record -
    /// changes nothing and leaves [`ChatProfileView::agents_failed`] set, which the
    /// tab says in one short line and clears on the next successful read.
    SaveChatProfileAgent {
        chat_id: String,
        /// The profiles store's own key for the profile (the one this chat uses).
        profile: String,
        /// The store's own agent key, which must already have a row.
        agent: String,
        /// The chosen model as the catalog spells it (`provider/modelId`), or
        /// `None` to clear the cell.
        model: Option<String>,
        /// The chosen effort, one of the seven gentle-pi writes, or `None` to
        /// clear the cell.
        thinking: Option<String>,
    },
    /// CREATE one profile in the `profiles` store (profile-management T1, S1, S4):
    /// one name, stored as a new key holding an EMPTY routing object, with the rest
    /// of the document byte-identical.
    ///
    /// The name is checked HERE, against the store's own rule before any request
    /// exists: `^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`, never `__proto__`,
    /// `constructor` or `prototype`, and never a name the document already
    /// records - so a create can neither be answered `invalid_data` for its name
    /// nor replace a profile that exists. The write is the whole `profiles`
    /// document as this chat's own child read it, with only that key added,
    /// preconditioned on THAT store's `writeTargets[global].writeRevision` (S1,
    /// S4), and it is followed by a fresh read of that chat's configuration, so
    /// the ledger draws the store's truth.
    ///
    /// It STORES the definition and applies nothing (S1, S8): no chat's routing
    /// moves, no agent key is invented (S2, L3), and making a profile usable is
    /// [`Self::ApplyChatProfile`]'s job and nobody else's. A write that did not
    /// happen - a stale token, a document the owner refuses, an apply in flight, a
    /// child that does not answer, a name the owner's rules refuse - changes
    /// nothing and leaves [`ChatProfileView::new_profile_failed`] set, which the
    /// tab says in one short line and clears on the next successful read.
    ///
    /// The new profile is born with the SAME AGENTS, WITHOUT A MODEL (L5(a), L6):
    /// `source` names the profile this chat uses, and the shell reads that
    /// profile's agent keys from the `profiles` document it already has - so the
    /// page names a profile and never a list of agent keys.
    SaveChatProfileNew {
        chat_id: String,
        /// The name the user typed, checked against the store's own rule.
        name: String,
        /// The profile this chat USES - the one the tab draws and its editors write -
        /// whose agent keys the new profile is born with, or `null` when it uses
        /// none. Only the name travels: the shell reads the keys from the store's
        /// own document, so the new profile can carry no agent key the store does
        /// not record, and no model, thinking or tier is copied with them.
        source: Option<String>,
    },
    /// ADD one fallback chain to one profile's `profile_fallbacks` entry
    /// (profile-management T2, S3, S4): one key and the chain's steps, stored
    /// with the rest of that document byte-identical.
    ///
    /// The key and the steps are checked HERE, against the owner's own rules
    /// before any request exists: `*` or an agent key the PROFILE records that
    /// holds no chain yet, and 1..=8 steps, each naming a model, no model twice -
    /// so a write can neither be answered `invalid_data` for them nor replace a
    /// chain that exists (the editor is what edits one). The write is the whole
    /// `profile_fallbacks` document as this chat's own child read it, with only
    /// that chain added, preconditioned on THAT store's
    /// `writeTargets[global].writeRevision` (S3), and it is followed by a fresh
    /// read of that chat's configuration, so the tab draws the store's truth.
    ///
    /// It STORES the definition and applies nothing (S8): no chat's routing
    /// moves. A write that did not happen - a stale token, a document the owner
    /// refuses, an apply in flight, a child that does not answer, a key or steps
    /// the owner's rules refuse - changes nothing and leaves
    /// [`ChatProfileView::new_chain_failed`] set, which the tab says in one short
    /// line and clears on the next successful read.
    SaveChatProfileNewChain {
        chat_id: String,
        /// The profiles store's own key for the profile the chain belongs to.
        profile: String,
        /// `*` (the profile-wide chain) or an agent key the profile records.
        key: String,
        /// The steps the dialog built, in the order they were added.
        steps: Vec<ChatProfileStepView>,
    },
    /// RENAME one profile (profile-management T3, S5): the profile under the new
    /// name with the same routing, the old key removed, in ONE `profiles` write
    /// that also moves its `workflow` entry and rewrites `active` when it named
    /// the old profile - then, when the store has them, its chains in a second
    /// write and the pin layer that named it in a third.
    ///
    /// `set_config` maintains none of those neighbours (L2), which is why the app
    /// does: an `active` left naming a removed profile is `invalid_data` for the
    /// whole document, and the chains and the pin live in other stores. Each
    /// write carries ITS store's own `writeRevision`, the `profiles` document
    /// goes first in every case, and a write that fails stops the action there -
    /// the tab then says in one line what was done and what was not (S9).
    ///
    /// The new name is checked HERE against the store's own rule before a request
    /// exists: `^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`, never a reserved name, and
    /// never a name another profile records (the old name is freed by the rename
    /// itself, so renaming to it is simply nothing to do).
    ///
    /// It STORES the definition and applies nothing (S8): no chat's routing moves,
    /// and the chat that was using the old name keeps its current routing until a
    /// profile is applied again. A failure - a stale token, a document the owner
    /// refuses, a name the rules refuse, no answer - leaves
    /// [`ChatProfileView::manage_notice`] set, in one line.
    RenameChatProfile {
        chat_id: String,
        /// The store's own key now.
        profile: String,
        /// The name the store should record instead.
        name: String,
    },
    /// DUPLICATE one profile under a new name (profile-management T3, S5): ONE
    /// `profiles` write adding `profiles.<name>` as a copy of the source's routing
    /// object, verbatim.
    ///
    /// It copies no fallback chain and no orchestration mode - they are other
    /// members and another store, and the dialog says so - and it applies nothing
    /// (S8). The name is checked with the same rule a create uses, so a duplicate
    /// can neither be answered `invalid_data` for its name nor replace a profile
    /// that exists. A failure leaves [`ChatProfileView::manage_notice`] set.
    DuplicateChatProfile {
        chat_id: String,
        /// The profile whose routing object is copied.
        profile: String,
        /// The name the copy is written under.
        name: String,
    },
    /// DELETE one profile (profile-management T3, S5, L11 b): the profile and its
    /// `workflow` entry removed from the `profiles` document, with `default` set
    /// as the new `active` in that SAME write when the deleted profile was the
    /// default - the store refuses a document whose default names a profile it
    /// does not have; then its chains in their own write; then the pin layer that
    /// named it, cleared.
    ///
    /// A delete of the ONLY profile, and of the default without `default`, is
    /// refused here before a request exists. Nothing is applied (S8). A failure
    /// leaves [`ChatProfileView::manage_notice`] set, naming the step it stopped
    /// at.
    DeleteChatProfile {
        chat_id: String,
        /// The profile to remove.
        profile: String,
        /// The profile that becomes the default when the removed one WAS the
        /// default, and `null` otherwise.
        default: Option<String>,
    },
    /// Write ONE pin layer of this chat's WORKTREE, the way the terminal pins a
    /// profile (profiles-editor T6, S2, S3): the `pins` store's `data` for that
    /// layer, exactly `{source, profile}`, where a `null` profile CLEARS the
    /// layer.
    ///
    /// The pin is per LAYER and per worktree, never per profile: `local` is the
    /// clone-wide file in the Git common dir, `repo` the committable one of this
    /// chat's worktree. The write is preconditioned on THAT layer's own
    /// `writeTargets[].writeRevision` (S3), it is followed by a fresh read of that
    /// chat's configuration, and it writes nothing of the other layer - the
    /// channel's pin payload names one file, so there is no document to rebuild.
    ///
    /// A name the profiles store does not define, a stale token, an apply in
    /// flight, a chat with no resolvable worktree and a child that does not
    /// answer all change nothing and leave [`ChatProfileView::pin_failed`] set,
    /// which the tab says in one short line and clears on the next successful
    /// read.
    SaveChatProfilePin {
        chat_id: String,
        /// The layer to write: `local` or `repo`, and nothing else. Anything
        /// else is a page bug and is dropped, so no request leaves for it.
        source: String,
        /// A profile name the store defines, or `null` to clear that layer.
        profile: Option<String>,
    },
    /// Read the SESSION permission mode of one chat (composer-dock T3b, L7):
    /// `get_permission_mode` over that chat's OWN child, which is the only one
    /// that knows the mode of the session it runs. Nothing is written.
    ///
    /// The answer travels back on [`ViewState::session_mode`], for that chat
    /// alone, and it is the owner's own string, never a name this app coined.
    /// A read that did not answer draws no mode at all: the control is absent
    /// rather than guessed at.
    ReadSessionMode {
        chat_id: String,
    },
    /// Ask the SESSION permission mode of one chat to change (composer-dock T3b,
    /// L7): `set_permission_mode { mode }` over that chat's own child, and never
    /// `persist` - this changes the mode of THIS session and leaves the saved
    /// default exactly as it was.
    ///
    /// The shown mode changes only on the confirmed answer, never optimistically
    /// (L7), so the answer that travels back on [`ViewState::session_mode`] is
    /// the state the owner re-read after the attempt. A refused or unanswered
    /// write keeps the mode it had and leaves its own `refusal`, which the page
    /// shows; `yolo` and `super-yolo` are the page's confirmation step to ask
    /// for, never this intent's.
    SetSessionMode {
        chat_id: String,
        mode: SessionModeChoice,
    },
    /// Skip the version the Updates pane offered (0.8.0 settings-polish S1): the
    /// version the check reported, remembered in the app config so it survives a
    /// restart, and beside the rows of every later push as
    /// [`UpdatesView::skipped`]. From then on the check that runs when the app
    /// opens does not offer it again; a version NEWER than the skipped one is
    /// offered as usual (S2).
    ///
    /// Versions are compared as versions, never as text, and a `version` this
    /// app cannot read as a strict `x.y.z` stores nothing - the same rule the
    /// stored value is read with - so a bad value hides no update.
    SkipUpdate {
        version: String,
    },
    /// Stop skipping that version (S2): the next check offers it again. Answers
    /// the re-emitted slice like every other config intent, and nothing is
    /// installed or uninstalled by it.
    UnskipUpdate,
    /// Turn the phone's access on or off (phone-access S2, T1b): the one switch
    /// of the Settings section.
    ///
    /// ON starts the loopback server IMMEDIATELY - the port opens in this same
    /// answer, with no restart - and OFF stops it, closing the port before the
    /// answer travels. The choice is remembered in the app config, so the next
    /// start of the app opens the server again while the switch is on; the same
    /// switch again changes nothing, saves nothing and leaves a running server
    /// exactly as it is. A start that fails (another process holds the port)
    /// answers the slice with [`PhoneView::notice`] saying so, never an error.
    SetPhoneAccess {
        on: bool,
    },
    /// Give the phone a new secret path (S3, L7): a fresh 64-hex prefix is
    /// written to the app's own folder and the running server compares it from
    /// the next request on.
    ///
    /// The serve entry the user published still names the OLD prefix, so the
    /// access stops being published - [`PhoneView::published`] turns false and
    /// the setup steps come back with the new line to run (L7). The new value
    /// travels in [`PhoneView::prefix`] and the serve line; the address is the
    /// tailnet's root and does not change, because the secret lives in
    /// Tailscale's serve config and never in what the phone opens.
    RotatePhonePrefix,
    /// Read the machine again, now (T1b): `tailscale status --json` and
    /// `tailscale serve status --json` are asked once more, on a thread of their
    /// own, and the slice that carries their answer is pushed. Nothing is
    /// written and nothing is served differently: this only READS (L7).
    RecheckPhoneAccess,
    /// Turn phone Web Push notifications on or off (web-push S1, S3, T5): the
    /// config flag and the running service's push routes move together, and OFF
    /// stores no subscription and sends nothing.
    SetPhonePush {
        on: bool,
    },
    /// Remove one stored push subscription from the devices list (web-push T5),
    /// by its stable key as [`PhoneView::push_devices`] exposes it: the fixed
    /// vocabulary label and `created_at` (an `f64` like the view's, for the same
    /// generated-bindings reason). The endpoint and browser keys never reach
    /// this wire; the bridge removes only the exact matching entry from the
    /// store directly, with no HTTP route, and a key that matches nothing changes
    /// nothing.
    RemovePhonePushDevice {
        label: String,
        created_at: f64,
    },
    /// Send one test notification now (web-push T5): the sender is called
    /// directly with kind `done` and the chat title `gentle-desk`.
    TestPhonePush,
    /// Generate this machine's hub agent pairing token (phone-hub T5b, S2, S3):
    /// 32 bytes from the OS CSPRNG stored owner-only beside the secret prefix,
    /// answering the slice with [`PhoneView::hub_agent_token`].
    GenerateHubAgentToken,
    /// Clear this machine's hub agent pairing token (phone-hub T5b): the agent
    /// entry point stops admitting the old token and the slice says `None`.
    ClearHubAgentToken,
    /// Pair one hub machine (phone-hub T5b, S1-S3): validate the name, tailnet
    /// base URL and pairing token, probe `/hub/v1/api/ping` with the Bearer token
    /// through the forwarder seam off the window thread, then save it through the
    /// owner-only directory store. A refusal pushes a localized typed notice and
    /// changes nothing on disk.
    AddHubMachine {
        name: String,
        base_url: String,
        token: String,
    },
    /// Unpair one hub machine by its opaque id (phone-hub T5b): remove its row
    /// and refresh the slice. An unknown id pushes a localized notice and changes
    /// nothing on disk.
    RemoveHubMachine {
        id: String,
    },
    /// Connect this machine to a hub as an agent (phone-hub T4): validate the
    /// hub events URL, copy this machine's own pairing token (the value
    /// `hub-agent-token` holds) beside it in the owner-only `hub-client.json`
    /// and refresh the slice with [`PhoneView::hub_client_connected`] and
    /// [`PhoneView::hub_client_url`]. Without an agent token, an invalid URL or
    /// an invalid existing file, a localized typed notice is pushed and storage
    /// is left untouched.
    SaveHubClient {
        events_url: String,
    },
    /// Disconnect this machine from its hub (phone-hub T4): remove
    /// `hub-client.json`; an absent file is a successful no-op. The pairing
    /// token is left alone.
    ClearHubClient,
    /// Put one exact string on the system clipboard (T1b): what the phone
    /// section's Copy buttons send - the serve line, and the address the phone
    /// opens.
    ///
    /// The text is the shell's own, taken from [`PhoneView`] and handed back
    /// unchanged, so the page never composes an address the server is not
    /// serving. The write is the same clipboard seam the thread's Copy already
    /// uses and it runs on a thread of its own; nothing of the state changes.
    CopyText {
        text: String,
    },
    /// Draw the thread as the session's rows AROUND one message the user sent
    /// (thread-navigation T1, S4): the jump of the rail's tick for a message the
    /// tail does not hold.
    ///
    /// The message is named by the id [`UserIndexEntryView::id`] carried, and the
    /// rows are the session's OWN: the shell slices what the chat already holds, so
    /// the push that answers this one carries the window and no page waits on a
    /// read. That is the whole of the "loading" question this slice had to answer:
    /// there is no loading state here, because the rows are ready before the intent
    /// is asked - the artboard's «Cargando…» is the web side's own frame between the
    /// click and this answer (T3), never a state the shell holds.
    ///
    /// An id the foreground chat's session does not hold changes nothing - the tail
    /// keeps drawing, exactly as before - and the reader is reading history from
    /// here, so the web side ends following on the push that carries the window
    /// (T2/T3 own that flag; the follow rule itself is untouched).
    ///
    /// The slice answers on [`ViewState::thread_window`] and in the thread's two
    /// lists; [`ViewState::user_index`] keeps the whole session's index, so the rail
    /// does not thin out while a window is drawn.
    ShowThreadAt {
        chat_id: String,
        message_id: String,
    },
    /// Draw the thread's tail again (thread-navigation T1, S4): what the
    /// jump-to-latest arrow does after a jump into history, and what makes the rows
    /// that streamed while the reader was away visible.
    ///
    /// It clears the window of the chat it names and nothing else, so a turn that
    /// ran meanwhile is drawn with its whole text; a chat that holds no window
    /// changes nothing.
    ShowThreadLatest {
        chat_id: String,
    },
}

/// One mode the page may ask the session to switch to (composer-dock T3b, S1).
///
/// A closed set, named exactly as the channel's own wire spells the four modes
/// (`normal`, `auto`, `yolo`, `super-yolo`), so neither side translates a value
/// and no string a page sends can become a mode nobody offers. Which of them
/// needs a confirmation step first is the page's business and its design's
/// (`yolo` and `super-yolo`), never this enum's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum SessionModeChoice {
    /// Asks before a tool the mode would otherwise allow.
    #[serde(rename = "normal")]
    Normal,
    /// Chooses by the owner's own rules without asking.
    #[serde(rename = "auto")]
    Auto,
    /// Never asks: the session runs unattended.
    #[serde(rename = "yolo")]
    Yolo,
    /// The widest of the four: never asks, and takes the owner's own widest
    /// permission set. The status text reads `SUPER-YOLO`; the wire is
    /// `super-yolo`.
    #[serde(rename = "super-yolo")]
    SuperYolo,
}

/// The session's permission mode as the slice carries it (composer-dock T3b,
/// L7): what the chat's own child reported, and what became of the last attempt
/// to change it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SessionModeView {
    /// The mode in effect, in the channel's OWN string, exactly as it arrived.
    /// A value this build does not know is shown as-is, never hidden and never
    /// mapped onto a mode the app does know, so an upstream mode the page has
    /// not learned yet still says what the session really runs.
    pub mode: String,
    /// The owner's own code for the last attempt that did not happen
    /// (`permission_denied`, `permission_unavailable`, `invalid_request`, ...),
    /// or `no_answer`/`unsupported` when the child did not answer at all. `None`
    /// while nothing was refused, and cleared by the next answered exchange.
    /// The mode above is left exactly as it was: a failure shows its code and
    /// changes nothing (L7).
    pub refusal: Option<String>,
    /// How many WRITE attempts this chat has answered since it opened. A read is
    /// no attempt, and the page tells one confirmed change from the next by it.
    pub attempt: u32,
}

/// One model pi offers, flattened for the chip's dropdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct ModelChoiceView {
    pub provider: String,
    pub model_id: String,
    pub name: String,
    /// Whether the model does reasoning, pi's own `reasoning` flag.
    pub reasoning: bool,
}

/// Where the model list stands, matching `gentle_app::ModelsStatus` one to one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum ModelListStatusView {
    Unknown,
    Loading,
    Ready,
    Empty,
    Failed(String),
}

/// What the composer's model chip shows: the models the child offers, the
/// session's current model and thinking level, and the levels it supports.
/// All of it is the child's truth, never the page's guess: the chip renders a
/// state, it does not invent one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct ModelChipView {
    pub status: ModelListStatusView,
    pub models: Vec<ModelChoiceView>,
    pub current: Option<ModelChoiceView>,
    /// The session's thinking level; `None` is unknown, not off.
    pub thinking_level: Option<String>,
    /// The levels the current model supports, in pi's order.
    pub thinking_levels: Vec<String>,
}

/// How the orchestrator runs a turn, named exactly as gentle-pi's
/// `profiles.json` `workflow.<profile>.orchestratorMode` names them (`organic`,
/// `full-delegation`), so neither side translates a value. The value a view
/// carries is the PROFILE's, which every chat using that profile runs with
/// (profiles-editor L20, L22); the session-only switch that used to carry it to
/// children at spawn time is gone with the Settings pane (T2d).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum OrchestratorModeView {
    /// gentle-pi's own default: the orchestrator works and delegates as it
    /// chooses. A run that never chose shows this one.
    #[default]
    #[serde(rename = "organic")]
    Organic,
    #[serde(rename = "full-delegation")]
    FullDelegation,
}

/// Which of the terminal's two APPLY outcomes a request asks for, named exactly
/// as the channel's `apply_profile` params name them (`session`, `default`), so
/// neither side translates the value (profiles-editor T3b, S8, S9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ApplyModeView {
    /// `Use in this chat`: bind the profile to this chat's OWN child, write no
    /// store, and never ask for a confirmation. The other open chats keep the
    /// routing they started with.
    #[serde(rename = "session")]
    Session,
    /// `Make default`: the channel's own global apply, which writes the store's
    /// `active` and may answer `confirmation_required` first (L30 ruling 1).
    #[serde(rename = "default")]
    Default,
}

/// The one short line an apply that wrote nothing leaves, in the cases the
/// channel names (profiles-editor T3b, S4).
///
/// It is a TYPE, not a sentence: the page words each case in its own language
/// (D4), and Rust never writes a user-facing line for a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ChatProfileApplyNoticeView {
    /// No profile by that name is saved, and nothing was written.
    UnknownProfile,
    /// Another apply is already running: nothing was written, and it can be
    /// retried after it finishes.
    Busy,
    /// The store moved between the read and the write: nothing was written.
    RevisionConflict,
    /// The owner refused the data it was given: nothing was written.
    InvalidData,
    /// No answer at all: a deadline, a child that is gone, a host that is not
    /// interactive. Nothing was written.
    NoAnswer,
    /// This chat's child does not advertise `apply_profile` at all. Nothing was
    /// sent.
    Unsupported,
    /// The apply ran and its own notices did not end well: the screen's path
    /// rolled its write back, so nothing stands.
    NotApplied,
    /// Any other refusal, reported as the one line a case this slice does not
    /// model deserves.
    Refused,
}

/// The screen's own dialog, carried to the page EXACTLY as the child wrote it
/// (profiles-editor T3b, L30 ruling 2).
///
/// `title` and `message` are the child's text, in the child's language, never
/// translated and never re-worded: this is the same dialog the terminal shows.
/// `token` is what the acceptance carries back, and it is bound to the content it
/// was issued for, so a resend with anything else re-asks instead of writing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfileApplyConfirmationView {
    /// The profile the dialog is about, as the child echoed it.
    pub profile: String,
    /// The mode it asks about (`default` today: `session` never asks).
    pub mode: ApplyModeView,
    /// The child's own title, verbatim.
    pub title: String,
    /// The child's own message (the diff and the question), verbatim.
    pub message: String,
    /// The token to carry back if, and only if, the human accepts.
    pub token: String,
}

/// The child's own ANSWER to an apply that RAN - `applied` or `not_applied`,
/// which both ran - carried to the page as it wrote it (profiles-editor T3b, S4,
/// L32).
///
/// Its notes are the child's text, in the child's language, in its own voice: the
/// approved probe of L32 has them start with `el Gentleman applied profile ...`,
/// and the one for a profile whose routing already matches says so instead of
/// claiming a change. The page draws them VERBATIM and wraps them in no sentence
/// of its own, exactly as it draws the child's dialog (L30 ruling 2) - a
/// maintainer's real-window finding (2026-11-17) was that an apply that ran left
/// the tab with nothing at all said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfileApplyAnswerView {
    /// One entry per note the child wrote, in the child's own order, each with its
    /// OWN line breaks kept (a note is two or three lines long).
    pub notes: Vec<String>,
}

/// One agent of one profile, as the chat's Profile tab draws it (profiles-editor
/// T2b-2, S1): the key the store names the agent by and the route it stores.
/// Every route member is optional because the file allows a partial row, and a
/// missing one is drawn as nothing rather than as a guess.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfileAgentView {
    /// The agent's name, the store's own key (`orchestrator`, `worker`, ...).
    pub agent: String,
    pub model: Option<String>,
    pub thinking: Option<String>,
    pub tier: Option<String>,
}

/// One step of a fallback chain: the model, and the effort gentle-pi switches to
/// with it when the step names one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfileStepView {
    pub model: String,
    pub thinking: Option<String>,
}

/// One fallback chain of one profile: the agent it is for, and the models in the
/// order gentle-pi would move through them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfileChainView {
    /// The store's own key: an agent's name, or `*` for the profile-wide chain.
    pub agent: String,
    pub steps: Vec<ChatProfileStepView>,
}

/// One profile definition, so the tab can draw a profile this chat is not bound
/// to. The chains are the ones the sibling `profile_fallbacks` store records for
/// it, and an empty list means the store names none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfileDefinitionView {
    pub name: String,
    /// Every agent of the profile, in the order the store reports them.
    pub agents: Vec<ChatProfileAgentView>,
    /// Every chain this profile has, `*` included, in the store's own order.
    pub chains: Vec<ChatProfileChainView>,
    /// The mode this profile's `workflow` entry stores in `profiles.json`, which
    /// applies to EVERY chat that uses the profile, not to this one alone (L20,
    /// L22). An absent entry is `Organic`, gentle-pi's own default, so the field
    /// is defaulted rather than optional: the page always has a word to draw.
    #[serde(default)]
    pub mode: OrchestratorModeView,
    /// The sibling `workflow.<profile>.controlledEngineering` flag gentle-pi
    /// persists beside the mode: only exact `true` is on, and an absent or
    /// non-true value reads off.
    #[serde(default)]
    pub controlled_engineering: bool,
}

/// Where one pin layer stands, in the three states the `pins` value itself
/// names (`desktop-rpc.md:211-234`).
///
/// A layer that holds a VALID profile another layer outranks is not reported by
/// that value at all, so it carries no mark: the tab shows the winner and the two
/// broken lists, and invents no third mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ChatProfilePinMarkView {
    /// The layer that decides which profile this chat's worktree uses.
    Winner,
    /// The layer names a profile the profiles store no longer defines.
    Stale,
    /// The layer is not a pin at all.
    Invalid,
}

/// The state of ONE pin FILE, as the `pins` store's own `layers[]` reports it
/// (`desktop-rpc.md:196-234`). It is per file and independent of what the file
/// amounts to: a layer can read `ok` and still be outranked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ChatProfilePinStatusView {
    /// The file exists and holds a pin the owner could read.
    Ok,
    /// No file of that layer exists.
    Missing,
    /// The file exists and is not a pin.
    Invalid,
}

/// One pin layer: the file it lives in, the profile it names, and what became of
/// it.
///
/// Everything an EDITOR needs is here too (profiles-editor T6): the file's own
/// state, whether a valid pin in it is merely outranked (and so not reported at
/// all), and whether a write may replace it - which is what tells the tab to draw
/// a picker instead of a value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfilePinLayerView {
    /// `local` or `repo`: the file the pin is kept in.
    pub source: String,
    /// The state of that FILE, from the store's `layers[]`.
    pub status: ChatProfilePinStatusView,
    /// The profile the layer names, `None` when it names none - and `None` for a
    /// layer whose valid pin another layer outranks, whose content is not
    /// reported by the value at all.
    pub profile: Option<String>,
    /// What the value makes of this layer, `None` when it does not name it: a
    /// valid pin another layer outranks carries no mark.
    pub mark: Option<ChatProfilePinMarkView>,
    /// Whether this layer reads `ok` and the value does not name it, i.e. a
    /// VALID pin here is outranked by another layer (`desktop-rpc.md:211-234`).
    /// Its content is then UNKNOWN to this client, and the editor must not claim
    /// to know it.
    pub outranked: bool,
    /// Whether a write may replace this layer's file: its `writeTargets` entry is
    /// present, which outside a resolvable Git worktree it is not
    /// (`desktop-rpc.md:273`). Only a writable layer is editable.
    pub writable: bool,
}

/// What the `pins` store answered for THIS chat's own worktree: the pins belong
/// to a folder, so they are read from the chat's child and never globally.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfilePinsView {
    /// Whether a layer named a profile the profiles store still defines.
    pub resolved: bool,
    /// The layer that decides here, when one does.
    pub winner: Option<ChatProfilePinLayerView>,
    /// Every layer the answer reports, one per pin FILE this worktree has (the
    /// store's `layers[]`), each with its own mark, its own state and whether it
    /// may be written: the winner first, then the stale ones, then the ones that
    /// are not a pin at all, and a layer the value does not name last.
    pub layers: Vec<ChatProfilePinLayerView>,
    /// The owner's own code for why nothing resolved; `worktree_unresolved`
    /// today.
    pub reason: Option<String>,
    /// Whether `reason` is the no-worktree case: no working directory inside a
    /// resolvable Git worktree, so there is no pin file to read or write (state 5
    /// of the artboard).
    pub worktree_unresolved: bool,
}

/// How one of the three stores a chat's profile is read from answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ChatProfileAvailabilityView {
    /// The store answered with its content.
    Read,
    /// The store answered, and the answer carried no content this contract
    /// reads: a refusal the owner words itself, or an unusable payload.
    Unavailable,
    /// The store was NEVER ASKED, because an earlier one got no answer at all
    /// and asking could only wait out another deadline. It is state 10 of the
    /// artboard - this chat's child is not answering - and it reaches the page
    /// without a channel error.
    Skipped,
}

/// How each of the three stores answered, so the page can draw "unavailable"
/// without knowing one channel error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfileStoresView {
    /// `profiles`: the definitions and the global `active` marker.
    pub profiles: ChatProfileAvailabilityView,
    /// `profile_fallbacks`: the chains per profile and agent.
    pub fallbacks: ChatProfileAvailabilityView,
    /// `pins`: the layers of this chat's own worktree.
    pub pins: ChatProfileAvailabilityView,
}

/// The Profile tab's view of ONE chat (profiles-editor T2b-2, L8, L9, L11): which
/// profile this chat uses, the definitions it could switch to, their fallback
/// chains, and the pin of its own worktree.
///
/// It carries codes and names only - the words the tab says are its own, in the
/// page (T2b-3) - and no revision and no write token: the shell keeps the token
/// a write needs to itself, inside the chat's own client, and this view only
/// says whether a save is in flight and whether the last one failed
/// (profiles-editor T3-mode).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfileView {
    /// The chat this view belongs to. [`ViewState::chat_profile`] carries it only
    /// while that chat is the foreground one.
    pub chat_id: String,
    /// The profile this chat BOUND, `None` for a chat that uses the default: a
    /// chat with no session file, a session file with no bind entry, a cleared
    /// one, and an unreadable one are all the default.
    pub bound: Option<String>,
    /// Whether `bound` came from the chat's session file - which is the only way
    /// it can be read (L8: no channel read exposes the binding), so the tab
    /// labels the answer as the approximation the maintainer accepted in L9.
    /// `false` for a chat that bound nothing.
    pub bound_from_session_file: bool,
    /// The layer the session file recorded the binding for: `user`, `local`,
    /// `repo` or `global`, as the record itself names them.
    pub bound_origin: Option<String>,
    /// The profiles store's `active`: the GLOBAL default, which a valid pin
    /// outranks (L8). `None` when that store was not read, and when it names no
    /// active profile.
    pub default_profile: Option<String>,
    /// Every profile the store defines, in the order it reports them.
    pub profiles: Vec<ChatProfileDefinitionView>,
    /// The pins as this chat's own worktree resolves them, `None` when that store
    /// was not read ([`ChatProfileStoresView::pins`] then says why).
    pub pins: Option<ChatProfilePinsView>,
    /// How each of the three stores answered.
    pub stores: ChatProfileStoresView,
    /// Whether a save of this profile's mode is in flight right now: the switch
    /// is DISABLED while it is, so a second click cannot write twice
    /// (profiles-editor T3-mode). Shell-owned: it is cleared by the save's own
    /// answer, and a chat that closes drops it with the view.
    pub saving: bool,
    /// Whether the last attempt to save this profile's mode FAILED, and nothing
    /// was written: a stale `expectedRevision`, a document the owner refuses, an
    /// apply in flight, a child that did not answer, or a method it does not
    /// advertise. The tab says so in one short line next to the switch and draws
    /// the re-read truth. Cleared by the next successful read, by a save that
    /// worked, and never set by the read itself.
    pub save_failed: bool,
    /// Whether the last attempt to save this profile's controlled-engineering
    /// switch FAILED, and nothing was written (profile-controlled T1): the parallel
    /// of [`Self::save_failed`] - one notice per control, never one for both -
    /// with the same lifecycle: cleared by the next successful read, by a save
    /// that worked, and never set by the read itself.
    pub controlled_failed: bool,
    /// Whether an APPLY of the used profile is in flight right now (profiles-editor
    /// T3b): both buttons - `Use in this chat` and `Make default` - are DISABLED
    /// while it is, so one click cannot become two applies. Shell-owned and
    /// shell-side capped like the save: a second ask is dropped, never queued
    /// (L18, L29), and a chat that closes drops it with the view.
    pub applying: bool,
    /// The one short line the last apply that WROTE NOTHING left, `None` when it
    /// worked, when it is still in flight, and when the child is asking its own
    /// confirmation. Cleared by the next apply's own answer and by the next
    /// successful read.
    pub apply_notice: Option<ChatProfileApplyNoticeView>,
    /// The child's own answer to the last apply that RAN, `None` for an attempt
    /// still in flight, one that wrote nothing (its
    /// [`apply_notice`](Self::apply_notice) says why), and one the child is asking
    /// about (its [`apply_confirmation`](Self::apply_confirmation) is the words).
    ///
    /// `applied` and `not_applied` both RAN, and both said what they did: a
    /// profile whose routing already matches answers `applied` with the child's
    /// own "already matches" line, and a dialog never appears for it, so this is
    /// the ONLY thing the user learns from clicking. A `not_applied` answer
    /// carries both the short notice that nothing stands and these notes, which
    /// say why.
    ///
    /// Cleared by the next apply's own answer and by the next successful read, the
    /// same one lifecycle the notice keeps: no second rule, no timer.
    pub apply_answer: Option<ChatProfileApplyAnswerView>,
    /// The screen's own confirmation, when the child answered
    /// `confirmation_required` and nothing was written yet. Its `title` and
    /// `message` are the CHILD's text and are drawn verbatim (L30 ruling 2);
    /// accepting sends the SAME profile and mode back with its `token`, and
    /// cancelling sends nothing at all.
    pub apply_confirmation: Option<ChatProfileApplyConfirmationView>,
    /// Whether the last attempt to save ONE of this profile's fallback chains
    /// FAILED, and nothing was written (profiles-editor T5, L30-3): a stale
    /// `expectedRevision`, a document the owner refuses, an apply in flight, a
    /// child that did not answer, a chain the owner's own rules refuse, or a
    /// profile/chain key the store does not record. It is the PARALLEL of
    /// [`Self::save_failed`] - one notice per control, never one for both - and
    /// its lifecycle is the same: cleared by the next successful read, by a save
    /// that worked, and never set by the read itself. A chain save holds the SAME
    /// one-save slot as the mode switch, so [`Self::saving`] disables both.
    pub chain_failed: bool,
    /// Whether the last attempt to save ONE agent row of this profile FAILED, and
    /// nothing was written (profiles-editor T4): a stale `expectedRevision`, a
    /// document the owner refuses, an apply in flight, a child that did not
    /// answer, a route the owner's own rules refuse, or a profile/agent key the
    /// store does not record. It is the PARALLEL of [`Self::chain_failed`] and
    /// [`Self::save_failed`] - one notice per control, never one for all - with
    /// the same lifecycle: cleared by the next successful read, by a save that
    /// worked, and never set by the read itself. An agent save holds the SAME
    /// one-save slot as the other two, so [`Self::saving`] disables all three.
    pub agents_failed: bool,
    /// Whether the last attempt to CREATE a profile FAILED, and nothing was
    /// written (profile-management T1): a stale `expectedRevision`, a document the
    /// owner refuses, an apply in flight, a child that did not answer, or a name
    /// the store's own rule refuses (the pattern, a reserved name, or one the
    /// document already records). It is the PARALLEL of [`Self::agents_failed`] -
    /// one notice per control, never one for all - with the same lifecycle:
    /// cleared by the next successful read, by a create that worked, and never set
    /// by the read itself. A create holds the SAME one-save slot as the other
    /// writes, so [`Self::saving`] disables it.
    pub new_profile_failed: bool,
    /// Whether the last attempt to ADD a fallback chain FAILED, and nothing was
    /// written (profile-management T2): a stale `expectedRevision`, a document
    /// the owner refuses, an apply in flight, a child that did not answer, a
    /// profile the store does not define, a key the profile does not record, a
    /// key that already has a chain, or steps the owner's rules refuse. It is the
    /// PARALLEL of [`Self::chain_failed`] - one notice per control, never one for
    /// both: the editor's line says a chain could not be SAVED, this one says a
    /// chain could not be ADDED - with the same lifecycle: cleared by the next
    /// successful read, by a write that worked, and never set by the read itself.
    /// A new chain holds the SAME one-save slot as the other writes, so
    /// [`Self::saving`] disables it.
    pub new_chain_failed: bool,
    /// Whether the last attempt to write ONE pin layer FAILED, and nothing was
    /// written (profiles-editor T6): a stale `expectedRevision`, a name the
    /// profiles store does not define, no resolvable Git worktree, a child that
    /// did not answer, a method it does not advertise. It is the PARALLEL of
    /// [`Self::save_failed`] and [`Self::chain_failed`] - one notice per control,
    /// never one for every write - and its lifecycle is the same: cleared by the
    /// next successful read, by a save that worked, and never set by the read
    /// itself. A pin save holds the SAME one-save slot as the mode switch and the
    /// chain editor, so [`Self::saving`] disables all three.
    pub pin_failed: bool,
    /// The one line a RENAME, a DUPLICATE or a DELETE that did not finish leaves
    /// (profile-management T3, S9): the action, and the first of its writes that
    /// did not happen. `None` when every write the action needed landed, and when
    /// nothing was attempted yet.
    ///
    /// It is separate from the row, chain, mode, pin and create notices for the
    /// same reason they are separate from each other: one notice per control, so a
    /// failed delete never lights a line that says a chain could not be saved. Its
    /// lifecycle is theirs too - cleared by the next successful read and by an
    /// action that finished, never set by the read itself - and a manage action
    /// holds the SAME one-save slot, so [`Self::saving`] disables it.
    pub manage_notice: Option<ChatProfileManageNoticeView>,
}

/// The action one failed manage write belongs to (profile-management T3): what
/// the tab's one line names, so the sentence says "renamed" or "deleted" and
/// never a word that covers all three.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ChatProfileManageActionView {
    Rename,
    Duplicate,
    Delete,
}

/// The write of a manage action that did not happen, in the order it makes them
/// (profile-management T3, S5): everything before it happened, nothing after it
/// did - which is exactly what the tab's one line says (S9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ChatProfileManageStepView {
    /// The `profiles` document: the action itself.
    Profiles,
    /// The `profile_fallbacks` document: the chains the action drags.
    Chains,
    /// The `pins` store: the layer that named the profile.
    Pin,
}

/// The one line a rename, a duplicate or a delete that did not finish leaves
/// (profile-management T3, S9): which action it was, and the first write of it
/// that did not happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChatProfileManageNoticeView {
    pub action: ChatProfileManageActionView,
    /// The first write the action needed and did not make. Every write before it
    /// landed, and none after it was attempted.
    pub step: ChatProfileManageStepView,
}

/// What one "Open in terminal" button asks the shell to do (0.1.12, S1, S2,
/// T2, T3). It is a COMMAND and not an intent, like `open_link`: nothing of the
/// app state changes when a terminal window opens, and the `argv` the shell is
/// run with is the shell's business ([`crate::terminal`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum TerminalActionView {
    /// The shell's profiles screen, as its opening prompt: the chat's own
    /// Profile tab sends every edit, create and switch there (L9, and T2d moved
    /// the button out of Settings).
    Profiles,
    /// The shell's own `auth login`.
    Login,
    /// The shell's own `auth logout`.
    Logout,
    /// The shell's own `update`, which forwards to pi's updater (L5): run from a
    /// terminal, and only offered with every chat closed (S4).
    Update,
    /// The same shell update with pi's `--extensions` flag passed straight
    /// through, so only the packages the shell has installed are touched: safe
    /// to run any time, and offered without a check (nothing can say which
    /// extensions are behind).
    UpdateExtensions,
    /// The shell's own `upgrade` (0.8.1 settings-polish S7): its stable-channel
    /// upgrade, run from a terminal window like its `update`, and offered only
    /// when the shell's own row is behind against npm's stable `latest`.
    UpgradeShell,
    /// The shell's own install of the usage sources
    /// (`pi install git:github.com/ashcroft08/pi-usage-sources`): the one way
    /// the Usage pane offers to add them, EXPLICIT and in a terminal window the
    /// user reads - never a silent install from the desk.
    InstallUsageSources,
}

/// One update action the Updates pane runs IN-APP with captured output
/// (gentle-shell-only T3, S3): the shell's own `update`, its `upgrade`, or
/// `update --extensions`. The three commands are the ones the pane draws under
/// its buttons; no terminal window is opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum UpdateRunActionView {
    Update,
    UpgradeShell,
    UpdateExtensions,
    /// The optional D2 CLI install (odd/tasks/diagram-tool.md, T4): runs winget
    /// in-app with captured output into the same `update_run` slice, so Settings
    /// draws it as a bash block instead of opening a terminal window.
    InstallD2,
    /// A package install line the user typed in the Packages section: the pi
    /// command is rewritten to gentle-shell and streamed into the same run block.
    InstallPackage,
}

/// How one provider's `auth check` stands: the four states the shell reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ProviderStatusView {
    Ready,
    NotReady,
    /// The store lists the provider, but pi's registry does not know the name
    /// (a custom provider), so the check cannot speak: the credentials exist,
    /// nobody verified them.
    Unverified,
    Invalid,
    Error,
}

/// One provider the shell's auth store lists, with what its own check said. The
/// NAME is all that is read from the store: no key, token or account identity
/// travels up (S1's refinement, L11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AuthProviderView {
    pub name: String,
    pub status: ProviderStatusView,
    /// The shell's own reason, when it gave one.
    pub reason: Option<String>,
}

/// Where the auth read stands.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum AuthStatusView {
    /// Not read yet.
    #[default]
    Unknown,
    /// Read: every provider listed was checked.
    Ready,
    /// The store could not be read; the string is why.
    Failed(String),
}

/// The Account pane (0.1.12, S1, T3): one row per connected provider, as the
/// shell's own check answered.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AuthView {
    pub status: AuthStatusView,
    pub providers: Vec<AuthProviderView>,
}

/// Why one row of the Updates pane has no answer (0.8.1 settings-polish S8): the
/// SHORT clause the pane words its row with, never the address, the status or the
/// client message a read failed with (D12).
///
/// It is a reason and not a message: `None` on a row that answered, and one of
/// these exactly when that row's own read failed, so an unknown row always says
/// which read failed and why and is never drawn as "up to date".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum UpdateReasonView {
    /// The lookup never reached the network: no connection, a machine that is
    /// offline. The common failure, and the one the user can fix.
    Offline,
    /// The lookup produced no usable answer: a server that did not answer, a
    /// status that is not a success, a body that is not the entry asked for.
    NoAnswer,
    /// The installed version could not be read: the `--version` probe did not
    /// answer, so the row has no `current` and draws the unknown word beside this
    /// clause.
    InstalledUnreadable,
}

/// One version row of the Updates pane: what is installed, what is published,
/// and whether the second is newer. `update_available: None` means the
/// comparison cannot be made - a probe that failed, a registry that did not
/// answer, or a shell whose channel the desk cannot compare against npm - and it
/// is never drawn as "up to date".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct VersionRowView {
    pub current: Option<String>,
    pub latest: Option<String>,
    pub update_available: Option<bool>,
    /// Why THIS row has no answer, when its own read failed (0.8.1
    /// settings-polish S8): the lookup that would have named the published
    /// version, or the installed-version probe that would have named `current`.
    ///
    /// Absent from the push for a row that answered, like the config's own
    /// optional fields, so a healthy machine sends what older builds sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub reason: Option<UpdateReasonView>,
}

/// One extension pi's own update check says is behind (packages-status T1, S1):
/// the shell's own display name and the version it runs. Never a raw source, a
/// path or a scope (S4), and never `latest`, which is always null today.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PackagesBehindView {
    pub name: String,
    /// The version installed, when pi's check reports one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub current: Option<String>,
}

/// The Updates pane's Extensions block (packages-status T1, S1-S5): which
/// extensions pi's own check reports as behind, and what this app could learn.
///
/// The members are DERIVED, never the child's own words: only
/// `update_available` reads as behind ([`Self::behind`]), while
/// `no_update_reported`, `skipped`, `unknown` and any state this build has not
/// learned never do.
///
/// `unknown` is a read that ran and could not produce a listing - the child said
/// `available: false`, its answer carried no packages slice, or no answer came
/// at all - so the block says the read could not run and never "up to date"
/// (S1).
///
/// `unchecked` is the OTHER fact, and the one 0.9.0 had to add (S6): the child
/// produced a listing, but pi's own check has not run for every extension in it.
/// The shell reports a package as `update_available` only after its own check
/// ran and reports every checkable package as `unknown` until it does, so
/// `available: true` with nothing behind is a machine nobody has checked - not a
/// machine that is up to date. "Up to date" is only ever `available: true`,
/// `unchecked: false` and an empty `behind`; a machine with one package behind
/// AND one pi has not checked carries both, and `skipped` items alone leave the
/// listing checked (they are not checkable).
///
/// [`Self::default`] is [`Self::unasked`], the value a block draws as its honest
/// sentence (S3) and what an older shell that does not advertise the method
/// degrades to (S5). It travels as a VALUE, never as an absence that could be
/// read as "nothing is behind".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct PackagesView {
    /// Whether pi's check produced a listing at all: the child's own
    /// `available`, and `false` for every read that did not answer.
    pub available: bool,
    /// The extensions pi reports as behind, in its own order, each with its own
    /// display name (the block counts them, S1).
    pub behind: Vec<PackagesBehindView>,
    /// A read that ran and could not produce a listing: the block says the read
    /// could not run, never "up to date" (S1).
    pub unknown: bool,
    /// Whether pi's own check has NOT run for the whole listing (packages-status
    /// T4, S6): `available` and at least one item still `unknown`. It is its own
    /// state with its own words - "not checked yet" - never "up to date" (the
    /// claim this field exists to stop) and never "the read could not run"
    /// either: nothing failed, the check simply has not run.
    pub unchecked: bool,
    /// Whether the listing is cut by the contract's own bound, so the block can
    /// say there are more than it draws.
    pub truncated: bool,
    /// When pi's check last read the machine, in epoch milliseconds, when the
    /// child reports one. `None` is a child that does not report it, never a
    /// clock of this app's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub checked: Option<f64>,
}

impl PackagesView {
    /// Nothing was asked: no chat has a child to ask, or the child does not
    /// advertise the method (S3, S5).
    pub fn unasked() -> Self {
        Self::default()
    }
}

/// One tool the app and the shell depend on, as the General page's environment
/// check draws it (0.9.0 general S2).
///
/// The order of the members IS the order of the rows: the shell first, then the
/// two tools the shell's own work needs. The web draws the
/// name, the words and the fix hint (S5); nothing of that is on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ToolKind {
    /// `gentle-shell`, resolved through the launcher.
    GentleShell,
    /// `node`, which the usage sources' script needs.
    Node,
    /// `git`, which the folder chips read branch names with (S6).
    Git,
}

/// How one tool of the environment check stands (0.9.0 general S2, S5).
///
/// `Missing` and `Unreadable` are two different facts and two different words:
/// the tool is not on this machine at all, or it is there and did not answer
/// with a version. The web never sees one drawn as the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ToolState {
    /// The tool answered with a version.
    Installed,
    /// The tool is not there: nothing resolved the launcher, or the program was
    /// not found when it was started.
    Missing,
    /// The tool ran and printed nothing this app can read as a version (a
    /// non-zero exit, no answer inside its budget, or words that are not one).
    Unreadable,
}

/// What the optional D2 CLI check found (odd/tasks/diagram-tool.md, T4): the
/// command that exports PDF/ASCII, never needed to draw diagrams in the app.
/// Same three states as the environment rows, so the pane words them apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct D2CliView {
    pub state: ToolState,
    pub version: Option<String>,
    /// The install command line of this machine's route (winget, brew or the
    /// official script): the very line the Install button runs.
    pub command: String,
}

/// One row of the environment check (0.9.0 general S2): the tool, how it
/// stands, and the version it printed when it printed one.
///
/// Never a command line, never a path and never a tool's raw output (S5): the
/// version is the token the tool itself printed (`v24.11.1`, `2.51.0`), and the
/// fix hint the row draws is the web's own words for the state, not a message of
/// this app's machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ToolRow {
    pub tool: ToolKind,
    pub state: ToolState,
    /// The version the tool printed, when it printed one: `None` for every row
    /// that is not [`ToolState::Installed`], and never an empty string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub version: Option<String>,
}

/// The General page's slice (0.9.0 general S2-S6): the environment check's rows,
/// state only.
///
/// One row per tool, in [`ToolKind`]'s own order, always all of them: git's row
/// exists whether or not git does (S6), so a failed probe is that row's state
/// and nothing else in the app takes a different path.
///
/// The members are FACTS, never the tool's words: no path, no command line and
/// no raw stderr travels (S5). The web words the row and its fix hint from
/// [`ToolRow::state`] in both languages.
///
/// [`Self::default`] - no rows, no instant - is what a payload from a build
/// without this page reads as: nothing was read yet, never "nothing is
/// installed".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct GeneralView {
    /// The environment check's rows, in [`ToolKind`]'s order.
    pub tools: Vec<ToolRow>,
    /// When the load read the machine, in epoch milliseconds (S4): the dialog's
    /// ONE read per open is this check, and "Check again" on the page re-runs it
    /// once, so the page words its last-checked line from this and never from a
    /// clock of its own. It is the same instant the Updates rows carry, read
    /// from the same clock.
    ///
    /// `None` is a run that read nothing at all - the value of a payload written
    /// before this page existed. An `f64` for the same reason
    /// [`UpdatesView::checked_ms`] is: the generated bindings refuse a 64-bit
    /// integer on the wire, and a real millisecond count is exact in a double.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub checked_ms: Option<f64>,
}

/// One update action run IN-APP (gentle-shell-only T3, S3): the command the pane
/// draws, the lines it has printed so far (bounded tail), whether it still runs,
/// its exit code when it ended, an honest spawn/timeout/stop error when it could
/// not run to completion, and whether the kept tail was cut.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UpdateRunView {
    pub action: UpdateRunActionView,
    /// The human command line from the pane's table (`gentle-shell update`,
    /// `gentle-shell upgrade`, `gentle-shell update --extensions`).
    pub command: String,
    /// The merged stdout+stderr lines, kept to a bounded tail.
    pub lines: Vec<String>,
    pub running: bool,
    /// The command's own exit code when it ended on its own.
    pub exit_code: Option<i32>,
    /// Why the run could not start or finish: spawn failure, missing launcher,
    /// timeout or stop. `None` for a command that started and exited.
    pub error: Option<String>,
    /// Whether older lines (or an over-long line) were dropped from the tail.
    pub truncated: bool,
}

/// Where the update check stands. It runs once when the app opens (S3) and again
/// only when the user asks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum UpdatesStatusView {
    /// Not checked yet.
    #[default]
    Unknown,
    Checking,
    /// The check ran; each row says what it found on its own.
    Ready,
}

/// The Updates pane (0.1.12, S2, S7): the two pieces this machine runs, and the
/// one check the app made for them. It is read-only: no update is installed
/// from the contract.
///
/// It carries `f64` milliseconds, so it is `PartialEq` and not `Eq`, like
/// [`WelcomeChat`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct UpdatesView {
    pub status: UpdatesStatusView,
    /// The version the user skipped (0.8.0 settings-polish S1, S2), `None`
    /// while nothing is skipped, and always the config's own value - so it is
    /// here before the first check has run and right after a restart.
    ///
    /// It travels BESIDE the rows and never instead of them: a row keeps what is
    /// published, and only the check the app runs when it opens stops offering
    /// that version (`update_available: false`). A check the user asked for
    /// reports the real state with this field set, which is what the pane draws
    /// its offer to stop skipping from. A value that is not a strict `x.y.z` is
    /// no skip at all, so it never hides anything.
    ///
    /// Absent from the push while nothing is skipped, like the config's own
    /// optional fields: a run that skipped nothing sends what older builds sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub skipped: Option<String>,
    /// When the last check that FINISHED read the machine, in epoch milliseconds
    /// (0.8.1 settings-polish S8): what the card's "last checked" line is worded
    /// from, so the pane can say when it last knew instead of leaving a blank.
    ///
    /// `None` is a run that has not finished a check at all - the card says
    /// "never" - and it is kept while a new check is on its way, because what is
    /// being checked now does not erase what was last known. An `f64` for the
    /// same reason [`WelcomeChat::modified_ms`] is: the generated bindings refuse
    /// a 64-bit integer on the wire, and a real millisecond count is exact in a
    /// double.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub checked_ms: Option<f64>,
    /// The desk itself, against the release manifest the updater reads.
    pub desk: VersionRowView,
    /// pi, against the npm registry's published version
    /// (`@earendil-works/pi-coding-agent`), measured from the `pi` line of
    /// `gentle-shell --version`. Additive on the wire, like the fields above: a
    /// payload from before the row existed reads it as unknown.
    #[serde(default)]
    pub pi: VersionRowView,
    /// gentle-shell, against the npm registry's STABLE published version
    /// (`gentle-pi`, 0.8.1 settings-polish S6). The row carries no published
    /// version at all when the installed shell is not a stable `x.y.z`: a
    /// main-channel shell compares commit SHAs, and no npm version is its newer
    /// one.
    pub shell: VersionRowView,
    /// The extensions pi's own update check reports (packages-status T1, S1-S5):
    /// which are behind, and what this app could learn.
    ///
    /// Additive and optional on the wire: a payload without it reads as
    /// [`PackagesView::unasked`], which is exactly the block today's builds
    /// draw. This build always carries it as a VALUE, so an unanswered read is
    /// never an absence that could look like "nothing is behind".
    #[serde(default)]
    pub packages: PackagesView,
}

/// How one provider of the usage document stands: the three statuses the
/// shell's own sources print. `NoData` is drawn as "no data" and never as a
/// zero percent, and `Failed` carries the source's own redacted reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum UsageProviderStatusView {
    Ok,
    NoData,
    Failed,
}

/// One usage window: its label as the provider names it ("5h", "week"), the
/// share of it used, and the countdown to its reset when the provider reports
/// one. `resets_in` is already a phrase ("resets in 4h", "resets now"), built
/// by [`gentle_runtime::usage::reset_label`]: `None` is a provider that reports
/// no reset time, never a countdown into the past.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct UsageWindowView {
    pub label: String,
    pub used_percent: f64,
    pub resets_in: Option<String>,
}

/// One named limit of a provider, with its windows. `limit_reached` is the
/// provider's own mark: the pane draws it beside the limit's name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct UsageLimitView {
    pub name: String,
    pub limit_reached: bool,
    pub windows: Vec<UsageWindowView>,
}

/// One provider of the subscription usage view: its name, how its last read
/// stands, the plan when it reports one, the source's own failure reason, and
/// its limits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct UsageProviderView {
    pub provider: String,
    pub status: UsageProviderStatusView,
    pub plan: Option<String>,
    pub error: Option<String>,
    pub limits: Vec<UsageLimitView>,
}

/// Where the subscription usage stands, in the four states the pane draws plus
/// the two waiting ones. `Installed` is the only one that carries providers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum UsageStatusView {
    /// Not read yet.
    #[default]
    Unknown,
    /// The read is running: the pane says so quietly and never blocks.
    Reading,
    /// The sources are installed and answered: `providers` is what they said.
    Installed,
    /// The sources are not installed for this shell; the string is why (a
    /// plain sentence, never a file name).
    Missing(String),
    /// Something that had to be read could not be: the shell's settings, or the
    /// installed sources' own folder. The string is why.
    Unreadable(String),
    /// The sources ran and their answer could not be used: a run that failed, a
    /// document of another shape. The string is why.
    Failed(String),
}

/// The Usage pane's slice (settings-0.1.12 S6's deferred half): the
/// subscription usage the shell's own sources report, read-only and never
/// written. Nothing here touches a chat.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct UsageView {
    pub status: UsageStatusView,
    pub providers: Vec<UsageProviderView>,
}

/// How full the foreground chat's context is (0.1.12, S5): pi's own
/// `contextUsage` numbers, one reading per chat. Every field is nullable and a
/// null is drawn as nothing at all - never as `0` - because pi answers null
/// right after a compaction.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct ContextUsageView {
    /// The tokens the session's context holds.
    pub tokens: Option<u32>,
    /// The share of the window in use, in percent, as pi computed it.
    pub percent: Option<f64>,
    /// The model's window, the denominator of the percentage.
    pub window: Option<u32>,
}

/// The folder the foreground chat runs in (design/composer-dock S2, R4): the
/// last segment of its working directory - the name its sidebar row draws - and
/// the whole directory, which is only ever the hover.
///
/// The name is the app's own rule ([`SessionItem::project`](gentle_app::SessionItem::project)),
/// the one the session rows use, so the composer's chip and the sidebar row can
/// never name the same folder differently.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct FolderView {
    /// The last segment of the chat's working directory, as the sidebar draws it.
    pub name: String,
    /// The whole working directory: the chip's `title`, never its text.
    pub path: String,
}

/// The branch the foreground chat's working directory is on (design/composer-dock
/// S2, R3, R4): the branch's name, and the directory it was read from, which is
/// only ever the hover.
///
/// There is no "no repository" variant on purpose: a folder outside a work tree,
/// a bare one, a machine without git and every other refusal are all `None` on
/// [`ViewState::foreground_branch`], and a `None` draws no chip at all - no
/// gap, no dash, no placeholder (R3).
///
/// A detached HEAD carries the SHORT sha as its name, because the word git
/// answers there (`HEAD`) names no branch and the chip never lies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct BranchView {
    /// The branch's name as git spells it, or the short sha of a detached HEAD.
    pub name: String,
    /// The working directory the branch was read from: the chip's `title`, never
    /// its text. It is also what ties the answer to the folder beside it.
    pub path: String,
}

/// How complete the session list is, matching `gentle_app::ListStatus` one to
/// one. `Loading` carries how far the first pass got, so the sidebar can say it
/// is still reading; only `Complete` lets an empty list call itself empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum ListStatusView {
    Loading { done: u32, total: u32 },
    Complete,
}

/// One row of the session list, flattened for display. Rows are served a
/// WINDOW at a time ([`SessionsWindow`], S3); the whole list is never pushed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SessionRowView {
    /// The session file path: the id `OpenChat` takes back, which is exactly
    /// what `gentle_app::ChatId::of_session` builds a stored chat's id from.
    pub id: String,
    pub title: String,
    pub project: String,
    pub message_count: u32,
    /// How long ago the session was last written, as the text the sidebar shows
    /// (the rule is [`gentle_runtime::time_ago`]).
    pub modified_ago: String,
}

/// One workspace row of the flattened tree: the folder the user works in, with
/// the state the sidebar draws and whether new chats can start there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorkspaceRowView {
    /// The folder identity two spellings share
    /// ([`gentle_runtime::app_config::folder_key`]).
    pub key: String,
    /// The name extended with the parent segments it takes to tell two
    /// workspaces with the same name apart.
    pub label: String,
    /// The canonical spelling of the folder.
    pub path: String,
    /// The last segment of the path.
    pub name: String,
    /// Whether the chats of the workspace are folded away (D8).
    pub collapsed: bool,
    /// How many chats the workspace holds, folded or not.
    pub chat_count: u32,
    /// Whether the folder is there right now, so new chats can start in it.
    pub available: bool,
    /// Why a folder that is not available cannot host a chat.
    pub reason: Option<String>,
}

/// The removal offer of one workspace (S1, S2): the chats a removal would
/// delete, and how much they weigh. The count is what the dialog's consequence
/// line names in bold and the bytes are what stands beside it ("2 chats
/// (1.7 MB)"), so the sentence is drawn from these two numbers and never from
/// text built here.
///
/// Both come from the session index, filtered by the folder each session header
/// reports ([`gentle_runtime::app_config::folder_key`]), which is the same
/// identity the sidebar groups by: a removal offers exactly the chats the row
/// shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct WorkspaceRemovalView {
    /// The folder identity two spellings share, as [`WorkspaceRowView::key`]
    /// carries it.
    pub key: String,
    /// The canonical spelling of the folder: the config's, when the config holds
    /// it, else the spelling the caller named.
    pub path: String,
    /// The label the sidebar draws for the workspace, so the dialog names it the
    /// way the row does.
    pub label: String,
    /// How many chats the workspace holds: the removal deletes exactly these.
    pub chats: u32,
    /// Their total size in bytes, from the session index. A `f64` because the
    /// generated bindings forbid 64-bit integers on the wire (a `number` that
    /// could lose precision): a byte count is exact in a double far past any
    /// real session store, and the web side is what turns it into "1.7 MB". The
    /// sum of the chats' sizes is always written, so the generated `| null` of
    /// this contract's other measured values never arrives here.
    pub bytes: f64,
}

/// One row of the flattened workspace tree the sidebar draws: a workspace
/// header, then - only when the workspace is not collapsed - its chats.
///
/// The two kinds share one row height on the web side, so the tree is one
/// virtualized list of rows rather than a nested one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind")]
pub enum SessionTreeRow {
    Workspace(WorkspaceRowView),
    Chat(SessionRowView),
}

/// One page of the workspace tree as `sessions_window` answers it (S3): the rows
/// `[offset, offset + length)` of the flattened tree, and how many rows the tree
/// has in total - workspace headers included - so the sidebar knows how far it
/// can scroll.
///
/// The length is capped ([`MAX_WINDOW`](crate::sessions::window::MAX_WINDOW)),
/// so this type never carries the whole list of a 50 000-chat home.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SessionsWindow {
    /// The count of the flattened rows: headers and chats, collapsed groups
    /// skipped, never the page's length.
    pub total: u32,
    pub rows: Vec<SessionTreeRow>,
}

/// Who wrote one message of the thread. The two roles a chat thread displays,
/// matching `gentle_core`'s chat roles one to one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum MessageRole {
    User,
    Assistant,
}

/// One image a chat holds, as the composer and the thread draw it.
///
/// It is a NAME and a URL, never a byte of the image: the shell reads the file
/// and serves its thumbnail from the drop's own path, so nothing but a path ever
/// travels up from the page (S4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ImageView {
    /// The id the remove intent takes back.
    pub id: String,
    /// The file's own name, for the thumbnail's accessible text.
    pub name: String,
    /// Where the webview loads this thumbnail from: the shell's own scheme,
    /// served from the file the user dropped.
    pub preview_url: String,
}

/// Where one file the composer attached stands (design/composer-dock T4, R5,
/// R6): an image still travels as an image, every other file travels as a path,
/// and one that cannot be attached says why instead of becoming a chip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum AttachmentKindView {
    /// One of the four image types a message carries: it goes to
    /// `attach_images`, so it still travels as an image and not as a path (R6).
    Image,
    /// Every other file: it becomes a chip, and its absolute path is what the
    /// message carries.
    File,
    /// A path that cannot be attached at all, and the reason, which is the one
    /// line the composer draws in place of a chip.
    Rejected(AttachmentRejectView),
}

/// Why one path the user chose or dropped was not attached.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub enum AttachmentRejectView {
    /// Nothing exists at that path.
    NotFound,
    /// A folder, which is not a file to open.
    IsDirectory,
    /// Something is there but could not be read.
    Unreadable,
}

/// One file the composer attached, as the web side draws it: the whole path
/// (absolute, as the app shows paths elsewhere), the name the chip draws, what
/// it is, and whether it lives outside the chat's folder (R5).
///
/// Nothing here is decided twice: the image rule is [`crate::images::Mime`]'s own
/// and the path is classified once, in [`crate::attachments`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct AttachmentView {
    /// The absolute path, with no Windows verbatim prefix: what the message
    /// carries and what the agent's own tools open. It is also the chip's hover.
    pub path: String,
    /// The last segment of that path: what the chip draws.
    pub name: String,
    /// What this file is, or why it was not attached.
    pub kind: AttachmentKindView,
    /// Whether the file lives outside the chat's folder, so the agent may not be
    /// able to open it. A path with no chat folder is never outside.
    pub outside: bool,
}

/// One message of the foreground chat's thread, flattened for display.
///
/// The three fields after the text are what a streamed thread needs and the
/// text alone cannot offer (T5a): the id the Copy intent names back, whether
/// the message is still growing (no Copy, no "done" mark before it ends), and
/// the provider's failure text when this turn was a model error, which is drawn
/// as a failure instead of a normal reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MessageView {
    /// `msg-<n>` in the chat's own scheme: what [`UiIntent::CopyMessage`] takes.
    pub id: String,
    pub role: MessageRole,
    pub text: String,
    /// True between the message's start and its end.
    pub streaming: bool,
    /// The provider's own error text when this turn ended in `stopReason:
    /// error`. The text above is then the provider's message, never a reply.
    pub error: Option<String>,
    /// The images this message was sent with, drawn as the same thumbnails the
    /// composer showed (S2). Empty for every message that carried none, which
    /// is every assistant reply and every prompt typed without a drop.
    pub images: Vec<ImageView>,
}

/// One row of the foreground chat's transcript, in the order the child produced
/// it: the text messages, the reasoning blocks and the tool calls the core keeps
/// as ONE ordered list (chat-transcript T2a, L4, S3).
///
/// It is a list of rows and not a tree, and every variant carries the id a keyed
/// view keys the row by. The text variant carries exactly the [`MessageView`]
/// built by the one `message_view` rule, and [`ViewState::items`] is the one list
/// the push carries for text rows too: the separate `messages` duplicate was
/// dropped by stream-perf S3.
///
/// A tool's arguments and output stay the child's own untyped JSON: each tool's
/// shape is its own, and how to show a command or an output is the card's
/// decision, never this contract's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", content = "data")]
pub enum ChatItemView {
    /// A text row: a prompt or a reply, exactly as [`MessageView`] carries it.
    Message(MessageView),
    /// A reasoning block, drawn as a collapsible row of its own.
    Thinking(ThinkingItemView),
    /// One tool call, drawn as one card.
    Tool(ToolCallItemView),
}

/// One reasoning block of the transcript: its text, whether it is still
/// arriving, and how long it ran when the child's clock was known.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct ThinkingItemView {
    /// `think-<n>` in the chat's own scheme: the key a list keys the row by.
    pub id: String,
    /// The reasoning text the child wrote.
    pub text: String,
    /// True between the block's start and its end: the row is open while it is,
    /// because the text is still growing.
    pub streaming: bool,
    /// How long the block ran, in milliseconds, from its own start and end
    /// stamps. `None` when either stamp is missing (the `prompt-turn` fixture
    /// carries no timestamps), because a row never invents the duration it has
    /// no evidence for.
    ///
    /// An `f64` rather than the core's `u64` because the generated bindings
    /// refuse a 64-bit integer on the wire - a `number` could lose precision -
    /// and every real millisecond count is exact in a double.
    pub duration_ms: Option<f64>,
}

/// One tool call of the transcript, as its card draws it: the tool's own name,
/// the arguments it was given, the output it had produced while running, the
/// result it ended with, how it stands, and the two marks that say a payload did
/// not arrive whole.
///
/// The three payloads are the child's JSON, untyped and NOT flattened into text:
/// how to show a command, an output or an argument is the card's decision. Each
/// of them is `null` when the call carried none, which the generated bindings
/// state as `unknown` - the wire carries the JSON value itself, and `null` is a
/// value of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct ToolCallItemView {
    /// `tool-<toolCallId>`: the key a list keys the row by.
    pub id: String,
    /// The tool's own name ("bash", "read", ...), as the child sent it.
    pub tool_name: String,
    /// The arguments the call was made with, when it carried any.
    #[specta(type = specta_typescript::Unknown)]
    pub args: Option<serde_json::Value>,
    /// The output the tool had produced at its last update, dropped the moment
    /// the `result` that supersedes it arrives: one call keeps one output, so
    /// this is what a RUNNING call has to show and `null` once it ends.
    #[specta(type = specta_typescript::Unknown)]
    pub partial_result: Option<serde_json::Value>,
    /// The result the tool ended with, `null` until it ends.
    #[specta(type = specta_typescript::Unknown)]
    pub result: Option<serde_json::Value>,
    /// The child's own verdict on the result: the card's failure mark.
    pub is_error: bool,
    /// True between the execution's start and its end: the card's "Running"
    /// instead of its "Done".
    pub running: bool,
    /// How long the execution ran, in milliseconds, from its own two stamps;
    /// `None` while it runs and when the clock was not supplied. A `f64` for the
    /// reason [`ThinkingItemView::duration_ms`] gives.
    pub duration_ms: Option<f64>,
    /// True when a payload of this call had a string longer than the core keeps
    /// and was cut to the bound: the card says the output was cut short instead
    /// of drawing the head as the whole of it.
    pub truncated: bool,
    /// True when a FIELD of a payload was lost - cutting one of an object's keys
    /// made it collide with another - which [`truncated`](Self::truncated)
    /// cannot say: the card words the two losses differently.
    pub dropped: bool,
}

/// The first blocking dialog the foreground chat's extension is waiting on,
/// flattened for display: exactly the fields the iced shell draws
/// (`crates/ui/src/view/dialog.rs`), never a `crates/gentle-core` type.
///
/// The app queues dialogs oldest first, and a dialog blocks its chat until it is
/// answered, so the view draws the FIRST pending one at a time; the next arrives
/// in a later slice, once this one is answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind")]
pub enum DialogView {
    /// Yes / No / Cancel, with the question above the buttons.
    Confirm {
        id: String,
        title: String,
        message: String,
    },
    /// One button per option, in the order the extension sent them.
    Select {
        id: String,
        title: String,
        options: Vec<String>,
    },
    /// One line of text; `placeholder` is the hint an empty field shows.
    Input {
        id: String,
        title: String,
        placeholder: Option<String>,
    },
    /// A multiline box; `prefill` is the text it starts with.
    Editor {
        id: String,
        title: String,
        prefill: Option<String>,
    },
}

/// How the user answered a dialog, as the web side sends it back. The three
/// shapes are the child's own protocol (`gentle_core::rpc::UiAnswer`), named
/// here so the contract stays free of that type (S2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum DialogAnswer {
    /// What a select option or a typed value answers.
    Value { value: String },
    /// What a confirm dialog's Yes (`true`) or No (`false`) answers.
    Confirmed { confirmed: bool },
    /// Escape, Cancel or a closed dialog: the extension decides what that means.
    Cancelled,
}

/// The level of a notice, matching `gentle_app`'s notice kinds one to one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum NoticeLevel {
    Info,
    Warning,
    Error,
}

/// The one thing the user can do about a notice, when the notice reports
/// something the app can fix by itself (S3). It names its own target, so a
/// notice about a background chat is fixed without opening that chat first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum NoticeActionView {
    /// Start that chat's child again and reopen it: what a death notice offers
    /// as its one action ([`UiIntent::RestartChat`], which takes this id back).
    RestartChat { chat_id: String },
}

/// One notice, flattened for display: id, text, level, and the one action that
/// fixes it when there is one. The id is the one the dismiss intent refers back
/// to. The app lays notices out newest last and keeps the most recent ones,
/// which the view reflects as received.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct NoticeView {
    pub id: u32,
    pub text: String,
    pub level: NoticeLevel,
    /// `None` for a notice that only reports something (an extension's own
    /// message), so the view never draws a button that does nothing.
    pub action: Option<NoticeActionView>,
}

/// The status of one delegated helper, matching `gentle_core`'s helper statuses
/// one to one. The TEXT of a status is never built here: it is
/// [`gentle_runtime::helper_text::status_label`]'s, carried beside the enum in
/// [`HelperRowView::status_label`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum HelperStatusView {
    Queued,
    Running,
    Waiting,
    Done,
    Failed,
    Cancelled,
}

/// One card of the helpers panel, flattened for display: what the iced panel
/// draws for a task (`crates/ui/src/view/helpers.rs`) and nothing more. The
/// helper's thread is NOT here - the said/thought/ran view is T7b-2 - so the
/// slice stays a handful of short lines per task, not a transcript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct HelperRowView {
    /// The id [`UiIntent::SelectHelper`] takes back.
    pub id: String,
    /// The card's headline, from [`gentle_runtime::helper_text::task_title`].
    pub title: String,
    pub agent: String,
    pub status: HelperStatusView,
    /// The status as text, from
    /// [`gentle_runtime::helper_text::status_label`]: it is the card's
    /// accessible name, so the text, not the colour, carries the state.
    pub status_label: String,
    pub turns: u32,
    pub tool_calls: u32,
    /// The last REAL step the helper took, when it ran anything: the last tool
    /// call of its own thread, as `bash · cargo test` (status-panel S12).
    ///
    /// It is DERIVED from the thread's tool items ([`crate::helpers`]) and is
    /// never the child's own `lastStep` field, which carries its status phrases -
    /// `running`, `completed`, `prompt accepted` - the very words the card's
    /// spinner, check or cross already says, so the card never repeats them.
    /// `None` for a helper that ran no call yet.
    pub last_step: Option<String>,
    /// The failure the helper ended with, when it failed.
    pub error: Option<String>,
}

/// The helpers panel of the foreground chat: the counters line both windows
/// draw, the four counts the working badge is derived from, and one row per
/// task.
///
/// The counters include tasks no longer listed (gentle-agents reports them
/// that way), so the line and the rows never disagree about the counts. The
/// line itself is [`gentle_runtime::helper_text::summary_line`]'s, computed
/// once here; the counts travel beside it because the tab's badge depends on
/// `running` and the web side never parses text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct HelpersView {
    /// The runtime's own counters line, four counts separated as that
    /// rule separates them.
    pub summary_line: String,
    pub running: u32,
    pub queued: u32,
    pub waiting: u32,
    pub finished: u32,
    /// The tasks in the order the state keeps them: running, waiting, queued,
    /// then the finished ones newest first (`gentle_core::helpers::merge_tasks`
    /// orders them that way), so the panel draws what iced draws.
    pub tasks: Vec<HelperRowView>,
}

/// The mark one task of the panel's Tareas tab draws (status-panel S4).
///
/// The child's own list spells five states; the six names here keep them and add
/// `other`, which is a state this build does not know yet: the row still draws,
/// with a neutral mark, instead of vanishing from a list the child sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum PanelTodoMark {
    Pending,
    InProgress,
    Blocked,
    Done,
    Dropped,
    Other,
}

/// One task of the panel's Tareas tab (S4): its number, its title, its mark and
/// the note it carries (the reason a blocked task waits, the active form of a
/// running one).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PanelTodoItemView {
    /// The child's own task number. An `f64` rather than the core's `i64` because
    /// the generated bindings refuse a 64-bit integer on the wire; a task number
    /// is exact in a double.
    pub id: f64,
    pub title: String,
    pub mark: PanelTodoMark,
    pub note: Option<String>,
}

/// The Tareas tab (S4): "N of M", the bar under it, the task in progress and one
/// row per task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PanelTodoView {
    pub items: Vec<PanelTodoItemView>,
    /// The title of the task in progress, drawn above the list when there is one.
    pub current: Option<String>,
    /// The child's own counts: the "N of M" and the bar.
    pub done: u32,
    pub total: u32,
    pub open: u32,
    /// The child cut its own list, so the panel says so instead of drawing the
    /// rows it holds as all of them.
    pub truncated: bool,
}

/// One worktree root the Cambios tab names (S5): the child's own display label,
/// never a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PanelRootView {
    pub label: String,
}

/// The letter one changed file's row draws (S5), the shell's own status letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum PanelChangeMark {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    /// A status this build does not know: drawn as `?`, never dropped.
    Other,
}

/// One changed file of the Cambios tab (S5): its path relative to the root that
/// holds it, the letter its status draws, and its two line counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PanelFileView {
    pub path: String,
    pub mark: PanelChangeMark,
    pub added: u32,
    pub deleted: u32,
}

/// The Cambios tab (S5): the worktree line, the file count and the two column
/// totals, then one row per file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PanelChangesView {
    pub roots: Vec<PanelRootView>,
    pub files: Vec<PanelFileView>,
    pub count: u32,
    pub added: u32,
    pub deleted: u32,
    /// The child capped its file list.
    pub truncated: bool,
    /// Some line counts are still being read, so a zero may be a "not yet".
    pub counts_pending: bool,
}

/// One background job of the Trabajos tab (S6), display only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PanelJobView {
    pub id: String,
    pub label: String,
    /// The child's own status word: `running`, `exited`, `stopped` or `failed`.
    pub status: String,
    /// Epoch milliseconds the job started at, which the page formats in the
    /// reader's own locale. An `f64` for the reason
    /// [`ThinkingItemView::duration_ms`] gives: the bindings refuse a 64-bit
    /// integer on the wire, and an epoch millisecond is exact in a double.
    pub started_at: f64,
    /// Epoch milliseconds it ended at, `None` while it runs.
    pub ended_at: Option<f64>,
    /// The code it exited with, `None` when the child recorded none - which is
    /// not a zero.
    pub exit_code: Option<f64>,
}

/// The Trabajos tab (S6): one row per job, running ones first, exactly as the
/// child listed them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PanelJobsView {
    pub jobs: Vec<PanelJobView>,
}

/// One job's bounded output tail from `get_job_output`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PanelJobOutputView {
    pub job: PanelJobView,
    pub output: String,
    pub truncated: bool,
}

/// The receipt-driven-development mode in effect (S7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum PanelReviewEffective {
    Enabled,
    Disabled,
    /// The child could not read it: the tab draws a dash, never a guess.
    Unknown,
}

/// The layer that decided the review mode (S7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum PanelReviewSource {
    Default,
    Global,
    Clone,
    Unknown,
}

/// The Revisión tab (S7): the mode in effect and the layer it came from, beside
/// the live review state the session's sidebar reports (S1).
///
/// `state`, `label` and `scope` are the child's own sidebar review state from
/// snapshots and `session_snapshot` events. They are additive and optional so a
/// payload written before they existed, or a session that never reported one,
/// still reads as a whole review mode with its existing meaning.
/// One stored review-mode setting (`scopes.global` or `scopes.clone`) as the
/// Revisión tab draws it: `enabled`, `disabled`, `unset` (no stored setting at
/// that layer) or `unknown`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum PanelReviewScopeStateView {
    Enabled,
    Disabled,
    Unset,
    #[default]
    Unknown,
}

/// Which stored setting a review-mode change names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum PanelReviewScopeView {
    /// This repository's setting.
    Clone,
    /// The machine-wide setting.
    Global,
}

/// Where the desk's last review-mode change stands (the switch's control in the
/// Revisión tab).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum PanelReviewChangeStatus {
    /// The child asks the human to confirm: show `title` and `message` verbatim
    /// and resend the change with `confirm_review_mode` only after approval.
    ConfirmationRequired,
    /// The switch was written (or already had that value): `changed` says
    /// whether the mode moved, and the mode is in the review fields beside it.
    Applied,
    /// The child refused or the request could not be made: `error` is its code
    /// (`review_mode_busy`, `review_unavailable`, `invalid_request`, ...).
    Refused,
}

/// The last review-mode change answer, as the Revisión tab draws it. Never
/// carries the confirmation token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PanelReviewChangeView {
    pub status: PanelReviewChangeStatus,
    /// The state that was asked for, when the answer names it.
    pub enabled: Option<bool>,
    /// The scope that was asked for, when the answer names it.
    pub scope: Option<PanelReviewScopeView>,
    /// The confirmation dialog's title, verbatim (confirmation_required).
    pub title: Option<String>,
    /// The confirmation dialog's message, verbatim (confirmation_required).
    pub message: Option<String>,
    /// Whether the re-read mode differs from the state the confirmation was
    /// computed from (applied).
    pub changed: Option<bool>,
    /// The child's error code (refused).
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PanelReviewView {
    pub effective: PanelReviewEffective,
    pub source: PanelReviewSource,
    /// The machine-wide stored setting (`scopes.global`), `unknown` when the
    /// child did not report it.
    #[serde(default)]
    pub global: PanelReviewScopeStateView,
    /// This repository's stored setting (`scopes.clone`).
    #[serde(default)]
    pub clone: PanelReviewScopeStateView,
    /// The desk's last review-mode change, `None` until it asked for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub change: Option<PanelReviewChangeView>,
    /// The child's own sidebar review state word, when it reported one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub state: Option<String>,
    /// The label the session reports for its review state, verbatim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub label: Option<String>,
    /// The scope the review covers, when the session reported one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub scope: Option<String>,
}

/// The clock of ONE agent the status panel's Agentes tab draws (status-panel
/// S10): the moment the child started it and the moment it ended, both the
/// child's own.
///
/// The values are the ones the child publishes in its activity frame
/// (`gentle-agents.activity/v1`, gentle-pi `lib/agents-rpc-publisher.ts:40-44`:
/// `startedAt` / `endedAt`, epoch milliseconds), which the helpers fold already
/// keeps ([`gentle_core::helpers::HelperTask`]). They are `f64` because the
/// generated bindings refuse a 64-bit integer, and an epoch millisecond is exact
/// in a double - the same rule the transcript's durations follow.
///
/// `started_at` is absent for an agent that is still queued (it has not started)
/// and `ended_at` while it runs, so the card never draws a time it has no
/// evidence for: the reading is a duration, which is what the tab shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PanelAgentClockView {
    /// The id of the card this clock belongs to: the [`HelperRowView::id`] the
    /// Agents tab already draws, so the tab and its clock are the same agent.
    pub id: String,
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
}

/// The status panel beside the chat (status-panel S4-S8): the four tabs' data,
/// each one absent until the child's own answer or event carried it.
///
/// This is the FOREGROUND chat's panel and nobody else's: the panel lives in that
/// chat's state ([`gentle_core::chat::ChatState::panel`]), so a chat switch draws
/// the chat on screen and never a row of the one the user left. An absent tab is
/// a tab that draws nothing (or its dash), which is exactly how a child that does
/// not serve the panel degrades.
/// One subagent of the panel's live `agents` section (shell-rail-pickers-modal
/// T1): the safe projection the Agents modal draws beside the helpers rows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PanelAgentDetailView {
    pub id: String,
    pub name: String,
    pub state: String,
    pub step: String,
    pub model: String,
    pub thinking: Option<String>,
    pub tokens: f64,
    pub cost: f64,
}

/// The panel's live subagents section: the items plus the session spend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PanelAgentsView {
    pub items: Vec<PanelAgentDetailView>,
    pub active: u32,
    pub runs: u32,
    pub tokens: f64,
    pub cost: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
pub struct PanelView {
    pub todo: Option<PanelTodoView>,
    pub changes: Option<PanelChangesView>,
    pub jobs: Option<PanelJobsView>,
    /// The last job output tail the desk asked for, when a job was opened.
    #[serde(default)]
    #[specta(optional)]
    pub job_output: Option<PanelJobOutputView>,
    pub review: Option<PanelReviewView>,
    /// One clock per agent the Agentes tab draws (status-panel S10), keyed by the
    /// id of the helpers row that draws the card. The cards themselves stay the
    /// chat's helpers (`ViewState::helpers`), so an agent's words, status and
    /// counts are spelled once; this carries only the child's own times, which
    /// the helpers row has no field for.
    ///
    /// `None` with no foreground chat, and `Some` (possibly empty) for a chat
    /// whose child has reported no agents - the same rule
    /// [`helpers`](ViewState::helpers) follows. A payload written before this
    /// slice existed reads as `None`, so an older push is still a whole panel.
    #[serde(default)]
    #[specta(optional)]
    pub agents: Option<Vec<PanelAgentClockView>>,
    /// The live subagents with model, thinking and spend from the child's
    /// snapshot `agents` section, when it sent one (shell-rail-pickers-modal T1).
    pub agent_details: Option<PanelAgentsView>,
    /// Whether the chat's child advertises the desktop channel's `cancel_job`
    /// method, as its last `capabilities` answer reported (jobs-controls T3).
    /// `None` until one answered, and for a payload written before this field
    /// existed; the Agents modal shows a job's cancel control only on `Some(true)`.
    #[serde(default)]
    #[specta(optional)]
    pub jobs_can_cancel: Option<bool>,
}

/// The failure the child's voice slice reported (voice-dictation S2), as its own
/// fixed CODE.
///
/// The codes are the whole vocabulary the child publishes: a raw install failure
/// carries URLs and paths, and a raw worker failure a device name, so neither
/// ever crosses. `Unknown` is a code this build does not know yet - the composer
/// still knows a failure happened, which is what keeps it from drawing a status
/// that is not the child's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum VoiceErrorView {
    InstallFailed,
    Unavailable,
    NotInstalled,
    AlreadyInstalled,
    AlreadyInstalling,
    AlreadyRecording,
    NotRecording,
    CaptureFailed,
    NoSpeech,
    DecodeFailed,
    Unknown,
}

/// Install progress as the composer's bar draws it (S3): the child's own byte
/// counts, across runtime and model.
///
/// Both are `f64` for the reason [`PanelJobView::started_at`] gives: the
/// generated bindings refuse a 64-bit integer on the wire, and a byte count well
/// under 2^53 is exact in a double.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct VoiceDownloadView {
    pub done_bytes: f64,
    pub total_bytes: f64,
}

/// A finished dictation's transcript (S2, S5), delivered exactly once: the text
/// the composer puts at the caret, and whether the child cut the recording.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct VoiceTranscriptView {
    pub text: String,
    /// The child cut the recording (its own length limit), so the composer says
    /// so quietly instead of pretending the text is all of it.
    pub truncated: bool,
}

/// The child's voice state for the FOREGROUND chat (voice-dictation S2): whether
/// the local model is installed, an install's progress, whether a dictation is
/// recording or transcribing, the last failure's code, and the one-shot
/// transcript and live partial the last update delivered.
///
/// `None` is a real answer and the one the composer draws nothing for: the state
/// exists only once the child answered a status read or pushed an update, so a
/// child that does not serve voice at all never looks like one that reported
/// "not installed".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct VoiceView {
    pub installed: bool,
    pub installing: bool,
    /// The bytes of an install in flight, absent when none runs.
    pub download: Option<VoiceDownloadView>,
    pub recording: bool,
    pub transcribing: bool,
    pub error: Option<VoiceErrorView>,
    /// The transcript the ONE event that delivered it carried; a later event or
    /// update replaces it, and a status read does not.
    pub transcript: Option<VoiceTranscriptView>,
    /// The live text so far, one-shot per event like the transcript.
    pub partial: Option<String>,
    /// The child's own `seq` of the event this state came from, absent for a
    /// state a status READ answered. It is what tells two updates apart, so the
    /// one-shot transcript is delivered once per event and not once per push.
    pub seq: Option<f64>,
}

/// One item of a helper's thread, drawn the way the chat draws its own kind:
/// what the helper said, what it thought, a note it left, or one tool call it
/// ran.
///
/// The thinking and tool variants carry the CHAT's own view structs
/// ([`ThinkingItemView`], [`ToolCallItemView`]) instead of text this side
/// flattened, so a helper's rows are the chat's rows. A tool's arguments and
/// output therefore DO cross the contract as the child's own untyped JSON - the
/// same rule the chat's tool cards follow - and they are bounded by the very
/// limit the chat applies to its payloads
/// ([`gentle_core::chat::ToolPayload`]), which is what the `truncated` and
/// `dropped` marks report. How to draw a command or an output stays the card's
/// decision, never this contract's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind")]
pub enum HelperThreadItemView {
    /// A piece of the helper's own reply, drawn as markdown like the chat
    /// thread's assistant messages.
    Said { text: String },
    /// The helper's reasoning, drawn as the chat's reasoning row. Its id is the
    /// item's own place in the thread (`think-<n>`), which every later push
    /// keeps for the items it still carries. `gentle-agents` publishes no clock,
    /// so `streaming` is false and `duration_ms` is `None` - no duration is
    /// invented.
    Thinking(ThinkingItemView),
    /// A note the helper left, drawn as plain muted text.
    Note { text: String },
    /// One tool call, drawn as the chat's tool card: the id the child gave the
    /// call, its own name, its raw arguments and output (bounded, with the
    /// cut/lost marks), and the two booleans it published. No duration, because
    /// the helper publishes none.
    Tool(ToolCallItemView),
}

/// The open helper's thread: the header both windows draw and the items the
/// thread scrolls through.
///
/// Only the SELECTED helper of the FOREGROUND chat is here, so this slice never
/// carries another task's transcript. It is bounded too: the push carries the
/// last [`THREAD_ITEMS_PUSHED`](crate::helper_thread::THREAD_ITEMS_PUSHED) items
/// and [`dropped`](Self::dropped) counts the ones left out, so the thread's own
/// "earlier items were dropped" line stays true.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct HelperThreadView {
    /// The id [`HelperRowView::id`] carried and [`UiIntent::SelectHelper`] takes
    /// back.
    pub id: String,
    /// The thread's headline, from [`gentle_runtime::helper_text::task_title`].
    pub title: String,
    pub agent: String,
    pub status: HelperStatusView,
    /// The status as text, from
    /// [`gentle_runtime::helper_text::status_label`]: it is the thread's
    /// accessible name for the status mark, so the text, not the colour, carries
    /// the state.
    pub status_label: String,
    /// The task's prompt as the child published it, bounded by the desk's own
    /// [`PROMPT_CHARS`](crate::helper_thread::PROMPT_CHARS) - the longest prompt
    /// the desk itself can send, so this echo is never shorter than what the child
    /// sent (it cuts this field at 200 characters on its own side).
    pub prompt: String,
    /// Whether [`prompt`](Self::prompt) is NOT the whole request: the child cut it
    /// at its own bound, or - for a child that stopped bounding this field - this
    /// push did (status-panel S12). The view says so in a quiet line, so a cut
    /// prompt is never mistaken for the person's whole request.
    pub prompt_cut: bool,
    /// How many earlier items the thread does not show: the ones the helper
    /// state itself dropped, plus the ones this push left out of a long thread.
    pub dropped: u32,
    /// The items the thread draws, oldest first.
    pub items: Vec<HelperThreadItemView>,
}

/// The notes of the version this run follows (what's-new S3b), or the notes of
/// the version it runs as read on demand from the About pane (T5, S9, D6): the
/// version the run runs as and the plain text its release carried. It is pushed
/// through the same `state-changed` step the notices travel on, and cleared when
/// the modal's dismiss stores the version (S5), so the web side draws it for
/// exactly the run that follows an update - or once, for the read the user asked
/// for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WhatsNewView {
    /// The version this run runs as, never the manifest's (S5).
    pub version: String,
    /// The version the last run stored, which this run followed: the modal says
    /// "since <it>". `None` when the config stored nothing, so the modal never
    /// invents a starting point - and `None` for a read on demand (T5), which
    /// follows nothing.
    pub previous_version: Option<String>,
    /// The release notes as plain text: no markup and no locale, so the modal
    /// decides how it lays them out (T2).
    pub notes: String,
}

/// What one read on demand of the running version's notes came to (T5, S9, D6):
/// the answer the About pane draws when the notes are not the modal's to open.
///
/// It is the RESULT of one command and never part of a push: the notes
/// themselves travel as [`ViewState.whats_new`], the one slice the what's-new
/// modal draws, so a read on demand opens exactly the window an update opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", content = "data")]
pub enum WhatsNewRead {
    /// This version's notes reached the slice and the modal is up: the pane draws
    /// nothing of its own.
    Shown,
    /// There was nothing to show, and this is the one quiet line the pane draws.
    /// It arrives worded in the language the app holds (D6, `messages`): the
    /// reason belongs to the shell, which is the side that knows it.
    Unavailable(String),
}

/// View A's data (welcome-screen T1, S1, S3, R3, R4): the workspace the user
/// worked in last, that workspace's recent chats and the other configured
/// workspaces as quiet links. It is the screen the app shows when NO chat is in
/// the foreground.
///
/// Every field is read from what the sidebar already groups and draws - the
/// config's workspaces and the session list - so the welcome names no folder the
/// sidebar does not name, no chat the sidebar does not list, and counts nothing
/// of its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct WelcomeView {
    /// The workspace of the most recent session, `None` only when the config
    /// holds no workspace at all: there is nothing to be last in.
    pub last: Option<WelcomeWorkspace>,
    /// Up to three chats of [`last`](Self::last), newest first. Empty for a
    /// workspace with no chat, which says so instead of drawing an empty list.
    pub recents: Vec<WelcomeChat>,
    /// The other CONFIGURED workspaces, in the order the config lists them,
    /// without [`last`](Self::last): the quiet links at the foot of the screen.
    pub others: Vec<WelcomeLink>,
}

/// The workspace the user worked in last (welcome-screen R3): the configured
/// workspace that owns the most recent session of the list, with what the
/// sidebar already draws for it and nothing more.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct WelcomeWorkspace {
    /// The canonical spelling of the folder, which
    /// [`UiIntent::NewChatInWorkspace`] takes back: the same `path` a sidebar
    /// workspace row carries.
    pub path: String,
    /// The label the sidebar row draws: the folder's name, extended with the
    /// parent segments it takes to tell two workspaces of the same name apart.
    pub label: String,
    /// Whether new chats can start in this folder right now: the very
    /// `available` a sidebar workspace row carries
    /// ([`WorkspaceRowView::available`]), from the same probe. `false` is a
    /// folder that is gone and a path that holds something else instead, so the
    /// primary action is disabled exactly when the sidebar disables it.
    pub available: bool,
    /// Why it cannot, in the shell's own words, exactly as
    /// [`WorkspaceRowView::reason`] carries them for that same folder: the
    /// sidebar's "this folder no longer exists" line for a folder that is gone,
    /// and its other refusal for a path that is not a folder. `None` while the
    /// folder is available, which is when there is nothing to warn about.
    pub reason: Option<String>,
    /// How many sessions the sidebar's tree holds for this workspace, folded
    /// away or not.
    pub chat_count: u32,
    /// The most recent session's timestamp, in epoch milliseconds: what the
    /// screen turns into `hace 21 min`, `None` for a workspace with no chat.
    ///
    /// An `f64` rather than the session's `u64` because the generated bindings
    /// refuse a 64-bit integer on the wire - a `number` could lose precision -
    /// and every real millisecond count is exact in a double (the same rule
    /// [`ThinkingItemView::duration_ms`] follows).
    pub last_activity_ms: Option<f64>,
}

/// One recent chat of the last workspace (welcome-screen R4): a row of the
/// sidebar, with the id that opens it and the age the screen words itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct WelcomeChat {
    /// Exactly the string [`UiIntent::OpenChat`] takes back: the RAW session
    /// file path, never the id `gentle_app::ChatId` builds from it (the intent
    /// prefixes it once).
    pub chat_id: String,
    /// The session's stored title, whole: the name the sidebar row beside it
    /// draws for the same session, uncut here because this column is wider - the
    /// page ellipsizes it for the width it really has, so a long name keeps the
    /// room it is given instead of the truncation a narrow sidebar row makes.
    pub title: String,
    /// When the session was last written, in epoch milliseconds: the same value
    /// a chat row's `modified_ago` is worded from, carried as the number so the
    /// screen can measure it against the clock it holds.
    ///
    /// An `f64` for the same reason [`WelcomeWorkspace::last_activity_ms`] is:
    /// the generated bindings refuse a 64-bit integer on the wire, and a real
    /// millisecond count is exact in a double.
    pub modified_ms: f64,
}

/// One other configured workspace, as the quiet link under the recents
/// (welcome-screen T1): the folder, the label the sidebar draws for it, and
/// whether a new chat can start there right now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WelcomeLink {
    /// The canonical spelling of the folder, as [`UiIntent::NewChatInWorkspace`]
    /// takes it back.
    pub path: String,
    /// The label the sidebar row draws.
    pub label: String,
    /// Whether new chats can start in this folder right now: the very
    /// `available` a sidebar workspace row carries
    /// ([`WorkspaceRowView::available`]), from the same probe. `false` is a
    /// folder that is gone and a path that holds something else instead, and a
    /// link that is not available must not offer a new chat: the intent alone
    /// would not refuse it.
    pub available: bool,
}

/// One message the user sent, as the thread's rail reads it (thread-navigation
/// T1, S2): the id the jump takes back, the first line the rail's tooltip draws,
/// and the row it occupies in the session's own row sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UserIndexEntryView {
    /// The row's own id, exactly the one [`MessageView::id`] carries for the same
    /// message: it is what [`UiIntent::ShowThreadAt`] takes back.
    pub id: String,
    /// The message's first non-empty line, trimmed and cut (never the whole text):
    /// at most `FIRST_LINE_MAX_CHARS` characters, with a final `…` when the line
    /// was longer than that.
    pub first_line: String,
    /// The message's position among the rows the thread draws - messages,
    /// reasoning blocks and tool calls counted the same way - 0-based.
    ///
    /// Pixels are impossible for a row the web side never measured, so this is the
    /// coordinate the rail places a tick in; it shares it with [`UserIndexView::rows`].
    pub row: u32,
}

/// The index of ONE chat's thread: every message the USER sent in that session,
/// oldest first, and the session's total row count (thread-navigation T1, S2).
///
/// It travels only when it CHANGES (stream-perf S3): its [`revision`](Self::revision)
/// is compared by the web side, which keeps the last index it received for the
/// chat on screen, and a push that leaves the index alone omits it (`None`) instead
/// of cloning it. It is complete where the thread is not: [`ViewState::items`]
/// holds the tail, this holds every user message of the session, whatever the tail
/// draws. That is what the rail of
/// `design/thread-navigation/01-thread-navigation.html` (notes L2, L3) is drawn
/// from, and why it carries `row`/`rows` beyond the spec's id and first line.
///
/// A chat whose rows are still being read from its session FILE - the provisional
/// paint while its child starts - carries NO index (`None`): the session's full row
/// sequence is not in memory yet, so the ticks would either be missing or sit at
/// made-up positions. The child's `get_messages` answer brings the session's rows
/// and the index with them, in the same push that replaces the provisional thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UserIndexView {
    /// Every message the user sent, oldest first.
    pub entries: Vec<UserIndexEntryView>,
    /// How many rows the session's transcript holds, of any kind: the scale the
    /// rail places its ticks and its visible band in.
    pub rows: u32,
    /// Bumped whenever anything in this index changes - a user message is added,
    /// removed or edited, or the session's row scale moves - so the web side can
    /// tell a fresh index from the one it already holds. The push omits the index
    /// entirely while the chat and this revision match the last index sent.
    pub revision: u32,
}

/// Where the rows a thread draws come from when they are NOT the tail
/// (thread-navigation T1, S4).
///
/// Thread history is loaded around one message the user sent; the rows that
/// travel in [`ViewState::items`] are then the session's rows
/// `first_row..=last_row`, frozen at the moment the jump was made, and this says
/// so - so the web side knows the drawn rows are history, not the tail, and where
/// they sit in the session's scale. `None` is the tail, which is what every push
/// without a jump carries and what a chat change goes back to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ThreadWindowView {
    /// The message the window was opened at, the one the thread rings.
    pub at: String,
    /// The window's first row, 0-based and inclusive, in the session's rows.
    pub first_row: u32,
    /// The window's last row, 0-based and inclusive.
    pub last_row: u32,
}

/// The state the current views render: the foreground chat (as the app names
/// it, the id the sidebar passes back) with its thread, the notices, the
/// per-chat activity the list rows show, and the session list as a status plus
/// a revision. The rows themselves are not here: the sidebar asks
/// `sessions_window` for the page it draws (S3).
///
/// The push size is the notices, the chats that are not idle, the tail of one
/// thread and the foreground chat's helper cards, never the whole `AppState`
/// and never the whole list (S2).
///
/// A chat's stderr reason lines are not a slice of their own: the app keeps them
/// in a bounded ring but exposes them only as the reason of the death notice, so
/// they reach the web side inside [`NoticeView::text`] and nowhere else.
/// One prompt waiting above the composer (composer-queued-redesign S2): the id
/// the page edits it by, and the exact text it will send when its turn comes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct QueuedPromptView {
    /// The id the edit takes it back by; unique within a run.
    pub id: u32,
    /// The exact prompt text that waits (the file paths it carries included).
    pub text: String,
}

/// The workspace's files as the Cambios explorer lists them
/// (changes-tree-viewer T1): paths relative to the chat's folder, normalized
/// with `/`, sorted, capped, ignore-aware when the folder is a git worktree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorkspaceTreeView {
    /// The workspace folder the list belongs to (display path).
    pub folder: String,
    /// The folder's display name (its last segment).
    pub name: String,
    /// Every file under the folder, relative and normalized with `/`.
    pub files: Vec<String>,
    /// The folder held more files than the contract's cap: the list is cut.
    pub truncated: bool,
}

/// One workspace file read for the preview drawer (changes-tree-viewer T1):
/// bounded, UTF-8 lossy text, with binary and truncation flagged instead of
/// invented content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorkspaceFileView {
    /// The path requested, normalized with `/`.
    pub path: String,
    /// The file's text; empty when the file is binary.
    pub content: String,
    /// The file's real size in bytes, saturated to `u32`.
    pub size: u32,
    /// The file was larger than the preview cap: only the first bytes are read.
    pub truncated: bool,
    /// The file holds NUL bytes in its first probe and is not shown as text.
    pub binary: bool,
}

/// One workspace text file saved from the editor drawer (file-preview-editor
/// T1): the normalized path and the bytes written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorkspaceWriteView {
    /// The path written, normalized with `/`.
    pub path: String,
    /// The bytes written to disk.
    pub size: u32,
}

/// One previewable document (PDF, image) inside a workspace folder, served
/// through the tokenized gentle-media protocol with HTTP Range support.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct WorkspaceMediaView {
    pub path: String,
    pub mime: String,
    /// Opaque `gentle-media` URL served from disk with HTTP Range support.
    pub url: String,
    pub size: u32,
}

/// One literal text match inside a workspace file (workspace-search T1): the
/// path relative to the workspace folder, the 1-based line and character column,
/// and a trimmed snippet of that line bounded in characters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorkspaceSearchMatchView {
    /// Path relative to the workspace folder, normalized with `/`.
    pub path: String,
    /// 1-based line number where the match starts.
    pub line: u32,
    /// 1-based Unicode character column of the match on that line.
    pub column: u32,
    /// Trimmed line snippet around the match, bounded in characters.
    pub snippet: String,
}

/// The bounded `workspace_search` reply (workspace-search T1): literal,
/// case-insensitive matches inside the workspace folder, the count returned and
/// whether the caps cut the result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WorkspaceSearchView {
    /// The workspace folder searched (display path).
    pub folder: String,
    /// Matches found, bounded by the search caps.
    pub matches: Vec<WorkspaceSearchMatchView>,
    /// How many matches `matches` carries.
    pub count: u32,
    /// The search stopped at a cap before finishing: the list is cut.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct ViewState {
    /// The chosen appearance of the whole window, as the app config remembers
    /// it ([`ThemeView`]): the page paints its `data-theme` from it, and the
    /// window's own chrome follows it. `System` until the user chooses.
    pub theme: ThemeView,
    /// The family the whole window is drawn in, as the app config remembers it
    /// ([`FontView`]): the page paints the body's `font-family` from it before
    /// its first frame, so a window opened with a stored family does not reflow.
    /// `System` until the user chooses, and for a payload written before the
    /// field existed.
    #[serde(default)]
    pub font: FontView,
    /// The base text size, as the app config remembers it ([`FontSizeView`]): the
    /// page scales the text that inherits from the body by it, and the explicit
    /// pixel sizes of the stylesheet stay. `S100` until the user chooses, and for
    /// a payload written before the field existed.
    #[serde(default)]
    pub font_size: FontSizeView,
    /// The widths of the resizable side panels, as the app config remembers them
    /// ([`PanelWidthsView`]): the defaults for a payload written before the field
    /// existed.
    #[serde(default)]
    pub panel_widths: PanelWidthsView,
    /// The language the app's own words are written in, as the app config
    /// remembers it ([`LanguageView`]): `null` while no preference is stored,
    /// which is when the web side starts from the system's own locale, and the
    /// `"en"`/`"es"` tag once one is. Like the theme, the change is pushed
    /// through the same re-emit, so switching needs no restart.
    pub language: Option<LanguageView>,
    /// When the app notifies the user about a chat that needs them, as the app
    /// config remembers it ([`NotificationsMode`]): `WhenUnfocused` while no
    /// choice is stored, which is the maintainer's default. The web side reads
    /// it before it decides whether to play a tone or send a toast
    /// (notifications S4, S1).
    pub notifications: NotificationsMode,
    /// The Terminal preferences, as the app config remembers them
    /// (settings-improvements T1): the defaults for a payload written before the
    /// field existed.
    #[serde(default)]
    pub terminal_prefs: TerminalPrefsView,
    /// The Files / Editor preferences, as the app config remembers them
    /// (settings-improvements T1): the defaults for a payload written before the
    /// field existed.
    #[serde(default)]
    pub editor_prefs: EditorPrefsView,
    /// The shell and home this run sees (shell-choice).
    pub shell: ShellView,
    pub foreground_chat: Option<String>,
    /// Whether the foreground chat is still a NEW chat with no row of its own
    /// (new-chat-hero S1, S2): Rust allocated it fresh, carried that mark
    /// through the rekey to its session id, and drops it on the first row the
    /// thread holds. The web side draws view B only while this is true and
    /// `items` is empty, so a stored chat - never fresh - never flashes the hero
    /// while its rows load.
    pub foreground_fresh: bool,
    /// The title the chat header draws for the foreground chat: the stored
    /// session's own title, which is the text a sidebar row draws (and the same
    /// source), untruncated here because the header cuts it for its own width and
    /// keeps the whole name for whoever asks. A chat with no session file yet is
    /// named [`NEW_CHAT_TITLE`](crate::sessions::view::NEW_CHAT_TITLE), and no
    /// foreground chat has no title.
    pub foreground_title: Option<String>,
    /// The folder the foreground chat runs in (design/composer-dock S2, R4): the
    /// last segment of its working directory and the whole path, which the
    /// composer draws as its folder chip. Read from the same session row the
    /// header's title reads, so the two can never name one folder differently.
    /// `None` for a chat whose session is not listed yet: an unknown folder is
    /// absent rather than a placeholder.
    pub foreground_folder: Option<FolderView>,
    /// The branch that folder is on (design/composer-dock S2, R3, R4), read once
    /// per working directory by the shell (`git`) and kept only while it was read
    /// from the very directory `foreground_folder` names. `None` when there is no
    /// branch to draw - no repository, a bare one, git not installed, an answer
    /// that has not landed yet - and the composer then draws no chip at all.
    pub foreground_branch: Option<BranchView>,
    /// How complete the session list is. It starts `Loading`, so the sidebar
    /// never claims there are no chats before the first pass ends.
    pub list_status: ListStatusView,
    /// Bumped every time the folded list or its status changes (wrapping), so
    /// the web side knows the page of rows it holds is stale and re-queries
    /// `sessions_window`. A push that does not touch the list leaves it alone.
    pub sessions_revision: u32,
    /// How many sessions the app holds, whatever the search box says: the
    /// unfiltered count, next to the filtered total each window answers with.
    pub total_sessions: u32,
    /// How many chats the app has OPEN right now, whatever they are doing:
    /// every chat whose child this run started, the foreground one included.
    ///
    /// The Updates pane's gate reads it (0.1.12, S4): an update runs only with
    /// every chat closed, and an idle chat in the background is still a child
    /// the update would land under, so the rule counts them all rather than the
    /// foreground one alone.
    pub open_chats: u32,
    /// The foreground chat's transcript, oldest row first: every row the chat
    /// keeps - the text messages, the reasoning blocks and the tool calls - in
    /// the order the child produced them (chat-transcript T2a, L4).
    ///
    /// It is the tail: the last [`MESSAGES_PUSHED`](crate::view::MESSAGES_PUSHED)
    /// rows of ANY kind, so a chat of hundreds of tool calls pushes a bounded list
    /// and the payloads the core keeps cannot turn one refresh into megabytes. Every
    /// text row the thread draws is here, built by the one `message_view` rule; the
    /// separate `messages` duplicate was dropped by stream-perf S3.
    pub items: Vec<ChatItemView>,
    /// Whether [`items`](Self::items) are the PROVISIONAL rows read from the
    /// chat's own session FILE, painted while its child is still starting
    /// (`chat-open-latency.md` T1, T2).
    ///
    /// True only while the thread draws those rows, and those rows are drawn only
    /// for the foreground chat, only while its child has answered nothing and its
    /// thread holds no row of its own. The child's `get_messages` answer replaces
    /// them and always wins (S4), so this flag turns false in the same push that
    /// carries the real rows - never one frame later.
    ///
    /// While it is true a row may be DRAWN but not ACTED on: the rows are the
    /// file's, not the child's, so the thread gives them no Copy and nothing else
    /// that assumes the chat owns them.
    pub transcript_provisional: bool,
    /// The index of every message the FOREGROUND chat's user sent in its session
    /// (thread-navigation T1, S2), with the session's total row count: what the
    /// thread's rail is drawn from. It is complete even when [`items`](Self::items)
    /// is only the tail, and it carries no message text beyond each first line.
    ///
    /// The chat's own, like every per-chat slice here: a cache built for a chat the
    /// user has left is never drawn on the one they are looking at. `None` when no
    /// chat is foreground, while the drawn rows are the PROVISIONAL ones read from a
    /// session file (`transcript_provisional`), or when the chat and revision still
    /// match the last index pushed (stream-perf S3): the web side keeps the index it
    /// already holds across a push that omits it, and drops it on a chat switch.
    pub user_index: Option<UserIndexView>,
    /// The history window the thread is drawing, `None` while it draws the tail
    /// (thread-navigation T1, S4).
    ///
    /// While it is set, [`items`](Self::items) are the session's rows around
    /// [`ThreadWindowView::at`] - a frozen slice, so a reply that streams meanwhile
    /// is NOT drawn into them - and the web side knows the drawn rows are not the
    /// tail. `ShowThreadLatest` and a chat change clear it, and the thread is the
    /// tail again.
    pub thread_window: Option<ThreadWindowView>,
    pub notices: Vec<NoticeView>,
    /// The foreground chat's first pending blocking dialog, if an extension is
    /// waiting for an answer. `None` when no chat is foreground or nothing is
    /// pending, which is also what lets the composer work.
    pub dialog: Option<DialogView>,
    /// The foreground chat's delegated helpers: the counters line a chat with no
    /// helpers still shows, and one row per task. `None` only when no chat is
    /// foreground (the window draws no Chat | Helpers tabs then).
    pub helpers: Option<HelpersView>,
    /// The helper whose thread is open in the panel, as the reducer remembers
    /// it. It only ever names a card [`helpers`](Self::helpers) lists: the
    /// reducer selects a task of the foreground chat and forgets the selection
    /// when another chat becomes the foreground one. `None` for the list
    /// itself, and always with no foreground chat.
    pub selected_helper: Option<String>,
    /// The open helper's thread, and only that one: the selected task of the
    /// foreground chat, with the header iced draws and its items. `None` when no
    /// helper is selected, when no chat is foreground, or when the selected id
    /// names no task of that chat (a task the next frame no longer reports).
    pub helper_thread: Option<HelperThreadView>,
    pub activity: Vec<ChatActivityView>,
    /// The one failure that ends the whole run instead of one chat: the
    /// `gentle-shell` launcher could not be resolved, so no chat can ever
    /// start. Drawn as the bar above everything
    /// (`crates/ui/src/view/banner.rs`), never as a notice. `None` for every
    /// run whose launcher resolved, which is every run that has not tried yet.
    pub fatal: Option<String>,
    /// What the user should be told about the app config file: a file that
    /// could not be used at startup is kept aside and the app starts with an
    /// empty config, a file that could not be written leaves the change in
    /// memory only, and a run whose settings folder could not be found says so
    /// because nothing will be written at all. `None` when the file was read, or
    /// was not there, and every save worked.
    pub config_notice: Option<String>,
    /// The foreground chat's images, waiting for its send: drawn in the composer
    /// as thumbnails with a remove button, and never sent by themselves (S2).
    /// `None`/empty for a chat with none, and for no chat at all.
    pub images: Vec<ImageView>,
    /// Why the last drop was refused, as one line of plain text: a file that is
    /// not one of the four image types, one that is no longer there, or one that
    /// would pass the eight-image or 64 MB cap (S1). `None` when nothing was
    /// refused. A shell-owned line like [`ViewState::workspace_notice`]: the
    /// shell reads the files, so the shell is what says no.
    pub images_notice: Option<String>,
    /// The prompts of the FOREGROUND chat waiting above the composer, in FIFO
    /// order (composer-queued-redesign S2): up to two, editable, never in the
    /// thread until their turn comes. Empty with no foreground chat.
    pub queued_prompts: Vec<QueuedPromptView>,
    /// What the composer's model chip shows, for the foreground chat's child
    /// (0.1.11). A no-foreground-chat run shows nothing, so the chip is part of
    /// the chat panel, not the window.
    pub model_chip: ModelChipView,
    /// How full the foreground chat's context is (0.1.12, S5), from that chat's
    /// own `get_session_stats` reply. Every field is null when there is no
    /// reading, and null is never drawn as zero.
    pub context_usage: ContextUsageView,
    /// The Profile tab's view of the FOREGROUND chat (profiles-editor T2b-2,
    /// L11): which profile this chat uses, the definitions, their chains and the
    /// pin of its own worktree, as that chat's own child answered it.
    ///
    /// Shell-owned, like [`auth`](Self::auth): the reducer knows nothing
    /// about a session file or a child's config store. A read belongs to the one
    /// chat [`ChatProfileView::chat_id`] names and is carried only while that
    /// chat is the foreground one, so a read that lands after the user moved on
    /// never draws on the wrong chat. `None` until a read answered, for a chat
    /// that is not the foreground one, and for every chat without a view of its
    /// own.
    pub chat_profile: Option<ChatProfileView>,
    /// The SESSION permission mode of the FOREGROUND chat (composer-dock T3b,
    /// L7): the mode that chat's own child reported, in the channel's own string,
    /// with the refusal of the last attempt that wrote nothing and the number of
    /// write attempts answered so far.
    ///
    /// Shell-owned, like [`chat_profile`](Self::chat_profile): the reducer knows
    /// nothing about a permission mode. It is carried only while its mode is
    /// KNOWN and the chat it was read for is the foreground one, so a late answer
    /// never draws on the wrong chat and a chat nothing answered draws no control
    /// at all. `None` until an exchange answers, and for every chat that is not
    /// the foreground one.
    pub session_mode: Option<SessionModeView>,
    /// The status panel beside the chat (status-panel S4-S8): the FOREGROUND
    /// chat's task list, changed files, background jobs and review mode.
    ///
    /// It lives in that chat's own state ([`gentle_core::chat::ChatState::panel`]),
    /// folded from the `gentle-desktop-rpc` widget's answers and events, so it is
    /// the chat on screen's panel and nobody else's, and a chat whose child does
    /// not serve the panel carries every tab absent.
    #[serde(default)]
    pub panel: PanelView,
    /// The child's own voice state for the FOREGROUND chat (voice-dictation S2):
    /// the local model's install state and progress, whether a dictation is
    /// recording or transcribing, the last failure's fixed code, and the
    /// one-shot transcript the composer takes (S5).
    ///
    /// Like [`panel`](Self::panel) it lives in that chat's own state
    /// ([`gentle_core::chat::ChatState::voice`]), folded from the
    /// `gentle-desktop-rpc` widget's answers and `voice_update` events, so it is
    /// the chat on screen's voice and nobody else's. `None` until that chat's
    /// child answered anything about voice.
    pub voice: Option<VoiceView>,
    /// Where the shell's authentication stands (0.1.12, T3): provider names and
    /// their own check, never a key.
    pub auth: AuthView,
    /// The versions this machine runs and the newer ones published (0.1.12,
    /// S2, S7). Checked once when the app opens.
    pub updates: UpdatesView,
    /// The Updates pane's in-app run (gentle-shell-only T3, S3): the running or
    /// last finished update action with its streamed output. Absent until one
    /// starts and again after the pane clears it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[specta(optional)]
    pub update_run: Option<UpdateRunView>,
    /// The subscription usage the shell's own sources report, read when the
    /// Usage section is opened and never from a chat.
    pub usage: UsageView,
    /// The phone's access to this app (phone-access T1b, S2, S3, S7, S8): the
    /// switch, the loopback server that exists only while it is on, the serve
    /// line and address to copy, and what Tailscale reports.
    ///
    /// Additive on the wire: a payload written before the Settings section
    /// existed reads as [`PhoneView::default`] - the switch off, nothing
    /// listening - which is exactly the state such a run is in.
    #[serde(default)]
    pub phone: PhoneView,
    /// Why the last workspace action was refused, as one line of plain text: a
    /// name Windows would not accept, a folder that is not there, a folder that
    /// already holds files (Q6). `None` when nothing was refused, and cleared by
    /// the next workspace action that works. A shell-owned line, never the
    /// config's: the config notice says what became of the file, this one says
    /// what the user asked for that could not be done. It also carries the one
    /// report a delete leaves: the current workspace had its last chat removed,
    /// so its row is gone from the tree (T4, D3(a)).
    pub workspace_notice: Option<String>,
    /// Why the last session action was refused, as one line of plain text: a chat
    /// that is working (its child is appending to the same session file) on a
    /// rename or a delete, a name that is empty or only spaces, or a session file
    /// the disk would not take or no longer holds. `None` when nothing was
    /// refused, and cleared by the next session action that works. A shell-owned
    /// line, like [`workspace_notice`](Self::workspace_notice): no reducer path
    /// records one.
    pub sessions_notice: Option<String>,
    /// The notes of the version this run follows (what's-new S3b), pushed once the
    /// fetch of `latest.json` came back with this version. `None` for every run
    /// that follows no update, for one whose notes could not be read, and once the
    /// modal is dismissed: the dismiss is what stores the version and clears it
    /// (S5), which is what makes the modal show once per version.
    pub whats_new: Option<WhatsNewView>,
    /// The version this run RUNS as, which the bridge names once at startup
    /// (`bridge::whats_new`): what the Settings dialog's About section draws
    /// (settings-dialog S5) and the version the dismiss stores as the last run's,
    /// never the manifest's. `None` for a run that never named one, so the section
    /// says it does not know instead of guessing.
    pub app_version: Option<String>,
    /// View A's data (welcome-screen T1, S1, S3, R3, R4): the workspace the user
    /// worked in last, its recent chats and the other configured workspaces.
    ///
    /// `Some` ONLY while no chat is in the foreground, which is the one state
    /// that draws the welcome at all: with a chat on screen the field costs
    /// nothing and the web side draws none of it. It is never `None` for a
    /// missing workspace or an empty list - those are cases of the view itself
    /// ([`WelcomeView::last`]), not an absent screen.
    pub welcome: Option<WelcomeView>,
}

/// The state slice after each dispatch, emitted to the web side (typed
/// tauri-specta event). The name on the wire is kebab-case by `NAME` below.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct StateChanged(pub ViewState);

// Manual `Event` implementation instead of the derive: the `derive` feature
// is not enabled (it would pull the proc-macro crate in); the trait needs
// only the wire name, every other method has a default.
impl tauri_specta::Event for StateChanged {
    const NAME: &'static str = "state-changed";
}

/// Which of the Settings files changed on disk since the last notice
/// (rpc-settings-sync T3b-1, S2): a group is on when at least one file of it was
/// written, replaced or deleted during one quiet window of the native watcher.
///
/// The payload names GROUPS, never paths: the panes own the files they read, and
/// the app side never tells the web side a location. A batch that touches both
/// files of the Profiles group and the auth store carries both, so one notice
/// covers it.
///
/// The Profiles group is kept although no pane subscribes to it since
/// profiles-editor T2d removed Settings > Profiles: it is the watcher's own
/// description of the config home (the same directories, the same debouncer, one
/// group per file set), and the chat's Profile tab may take it when the pin of a
/// worktree starts to be read live (T6). Dropping it would touch the watcher's
/// tested core for no observable change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SettingsFilesChangedView {
    /// `profiles.json` or its sibling `profile-fallbacks.json` in the config
    /// home: the files gentle-pi and the terminal write. Watched, and with no web
    /// listener since T2d.
    pub profiles: bool,
    /// `auth.json` in the agent directory: the Account pane's file.
    pub account: bool,
}

/// One notice that pi's Settings files changed (typed tauri-specta event, named
/// by [`SETTINGS_FILES_CHANGED`] below). It is emitted on its own rather than on
/// the `state-changed` slice: the files are NOT part of `ViewState`, and the
/// panes are the ones that decide to re-read through their own refresh
/// commands, so the notice carries no state at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SettingsFilesChanged(pub SettingsFilesChangedView);

/// The name of the [`SettingsFilesChanged`] event on the wire.
pub const SETTINGS_FILES_CHANGED: &str = "settings-files-changed";

impl tauri_specta::Event for SettingsFilesChanged {
    const NAME: &'static str = SETTINGS_FILES_CHANGED;
}

/// One chunk of bytes a terminal session wrote, base64-encoded so UTF-8 split
/// across reads and arbitrary binary bytes cross the wire unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalOutputView {
    pub session_id: String,
    pub data: String,
}

/// The name of the [`TerminalOutput`] event on the wire.
pub const TERMINAL_OUTPUT: &str = "terminal-output";

/// One output chunk from a running PTY (typed tauri-specta event).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalOutput(pub TerminalOutputView);

impl tauri_specta::Event for TerminalOutput {
    const NAME: &'static str = TERMINAL_OUTPUT;
}

/// What one terminal session ended with: its exit code, or why it could not be
/// observed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalExitView {
    pub session_id: String,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

/// The name of the [`TerminalExit`] event on the wire.
pub const TERMINAL_EXIT: &str = "terminal-exit";

/// One terminal session ended (typed tauri-specta event).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalExit(pub TerminalExitView);

impl tauri_specta::Event for TerminalExit {
    const NAME: &'static str = TERMINAL_EXIT;
}

/// What starting one terminal session answers: its id and the shell it ran.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TerminalStartView {
    pub session_id: String,
    pub shell: String,
}

/// One Engram project as the viewer lists it, with its three totals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EngramProjectView {
    pub name: String,
    pub observations: u32,
    pub sessions: u32,
    pub prompts: u32,
}

/// One section of a structured Engram memory (`What`, `Why`, `Where`, `Learned`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum EngramSectionKind {
    What,
    Why,
    Where,
    Learned,
}

/// One parsed section of an observation body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EngramSectionView {
    pub kind: EngramSectionKind,
    pub body: String,
}

/// One Engram observation as the viewer lists and details it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct EngramObservationView {
    /// Engram's row id; an `f64` like every other number on this wire, because
    /// the generated bindings refuse a 64-bit integer.
    pub id: f64,
    /// The observation type (`decision`, `bugfix`, `session_summary`, ...).
    pub kind: String,
    pub title: String,
    pub content: String,
    pub project: Option<String>,
    pub scope: String,
    pub topic_key: Option<String>,
    pub revision_count: u32,
    pub created_at: String,
    pub updated_at: String,
    /// Structured sections when the content follows Engram's `What/Why/Where/
    /// Learned` shape; `None` means the whole content is rendered as Markdown.
    pub sections: Option<Vec<EngramSectionView>>,
}

/// The viewer's observation read: recent (page of `limit`) or a search query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EngramObservationQuery {
    /// The selected project; ignored when `all_projects` is true.
    pub project: Option<String>,
    pub all_projects: bool,
    /// A non-blank value switches from recent browsing to `/search`.
    pub query: Option<String>,
    /// Page size for recent browsing; the search path passes the same limit.
    pub limit: u32,
}

/// One page of observations plus whether older rows remain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct EngramObservationsView {
    pub items: Vec<EngramObservationView>,
    pub more: bool,
}

/// What one hard project delete reported back from the CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EngramDeleteResultView {
    pub observations: u32,
    pub prompts: u32,
    pub sessions: u32,
}

/// The closed failure vocabulary of Engram reads and deletes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum EngramErrorKind {
    Unreachable,
    Unauthorized,
    Unsupported,
    NotFound,
    BinaryMissing,
    Refused,
    Failed,
}

/// A failed Engram read or delete, keeping the kind for localized copy and the
/// detail Engram or the CLI reported when there is one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EngramErrorView {
    pub kind: EngramErrorKind,
    pub detail: Option<String>,
}

impl EngramErrorView {
    pub(crate) fn failed(detail: impl Into<String>) -> Self {
        Self {
            kind: EngramErrorKind::Failed,
            detail: Some(detail.into()),
        }
    }
}

/// Where this run installs the desk's own update from: the updater plugin on
/// Windows, macOS and an AppImage, or the Linux package command (rpm/deb) for a
/// package install that the plugin cannot hand to itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum UpdateRouteView {
    Plugin,
    LinuxPackage,
}

/// The closed failure vocabulary of the Linux package update command, so the
/// page can tell a cancelled password prompt from a failed install without
/// parsing prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum LinuxPackageInstallErrorKind {
    UnknownPackageKind,
    DownloadFailed,
    SignatureRejected,
    Cancelled,
    InstallFailed,
}

/// One refused Linux package update: the kind and the message in the app's own
/// language. No temp path or raw installer output travels with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct LinuxPackageInstallErrorView {
    pub kind: LinuxPackageInstallErrorKind,
    pub message: String,
}

/// What a successful Linux package update answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum LinuxPackageInstallResultView {
    Updated,
}

/// Sample contract command. Trivial by design: it exists so the generator
/// proves that command names, camel-cased argument names and return types are
/// typed over the same Rust definition, not re-declared by hand.
#[tauri::command]
#[specta::specta]
pub fn get_badge(chat_id: String) -> ChatBadge {
    ChatBadge {
        chat_id,
        activity: ChatActivityMark::Working,
        unread: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_terminal_events_keep_their_wire_names_and_payloads() {
        assert_eq!(TERMINAL_OUTPUT, "terminal-output");
        assert_eq!(TERMINAL_EXIT, "terminal-exit");
        let output = TerminalOutput(TerminalOutputView {
            session_id: "tab-1".to_owned(),
            data: "aGk=".to_owned(),
        });
        assert_eq!(
            serde_json::to_value(output).expect("the event serializes"),
            serde_json::json!({ "session_id": "tab-1", "data": "aGk=" })
        );
        let exit = TerminalExit(TerminalExitView {
            session_id: "tab-1".to_owned(),
            exit_code: Some(7),
            error: None,
        });
        assert_eq!(
            serde_json::to_value(exit).expect("the event serializes"),
            serde_json::json!({
                "session_id": "tab-1",
                "exit_code": 7,
                "error": null
            })
        );
    }

    /// The event the watcher's batch travels on is pinned by its wire shape: the
    /// name the web side listens on and the two flags it reads, and nothing else
    /// - no path, no file name, no revision.
    #[test]
    fn the_settings_files_changed_event_is_two_group_flags() {
        assert_eq!(SETTINGS_FILES_CHANGED, "settings-files-changed");
        let changed = SettingsFilesChanged(SettingsFilesChangedView {
            profiles: true,
            account: false,
        });
        assert_eq!(
            serde_json::to_value(changed).expect("the event serializes"),
            serde_json::json!({ "profiles": true, "account": false })
        );
        assert_eq!(
            serde_json::from_str::<SettingsFilesChangedView>(
                r#"{"profiles":false,"account":true}"#
            )
            .expect("the payload the web side reads"),
            SettingsFilesChangedView {
                profiles: false,
                account: true,
            }
        );
    }
}
