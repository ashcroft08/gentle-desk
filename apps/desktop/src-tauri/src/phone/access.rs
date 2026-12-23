//! The whole admission pipeline, in the order S3 lists it, and the routes this
//! slice ships (phone-access S2, S3, S4, S6 P2).
//!
//! [`check`](Access::check) is the single place the layers are applied, and it
//! answers a typed [`Route`] or the [`Refusal`] that stopped the request, so a
//! test pins which layer refused what without a socket. [`answer`](Access::answer)
//! is the same decision as the bytes a client receives, and
//! [`act`](Access::act) is the same for the actions of S6's phase 2 and the
//! history's own `continue` (phone-sessions S4).
//!
//! The reading routes, every one of them a `GET`:
//!
//! - `GET /<prefix>/api/ping` - the live check the Settings switch and the PWA's
//!   shell both make;
//! - `GET /<prefix>/api/inbox` - an event stream of every chat the app has open
//!   (S4);
//! - `GET /<prefix>/api/chat?id=<chat>` - an event stream of ONE chat, whichever
//!   chat the desktop is on (S4);
//! - `GET /<prefix>/api/agent?chat=<chat>&agent=<agent>` - an event stream of one
//!   agent's thread (S4);
//! - `GET /<prefix>/api/saved` - the STORED sessions the app does not hold open
//!   (phone-sessions S1), one JSON body;
//! - `GET /<prefix>/api/session?id=<opaque>` - the READ-ONLY transcript of one of
//!   them (phone-sessions S2), one JSON body;
//! - `GET /<prefix>/api/tree?workspace=<opaque>` - one known workspace's bounded
//!   relative file listing (pwa-parity S10, T10);
//! - `GET /<prefix>/api/file?workspace=<opaque>&path=<relative>` - one bounded,
//!   read-only file of that workspace (pwa-parity S10, T10);
//! - `GET /<prefix>/api/folders[?workspace=<opaque>&path=<relative>]` - the
//!   bounded child-folder names of the home folder or one workspace plus a
//!   relative subpath (pwa-parity S10, T10).
//! - `GET /<prefix>/api/search?workspace=<opaque>&q=<text>` - the desktop
//!   workspace-search rule over one known workspace's text files (pwa-parity
//!   S10, T11), run off the request thread and answered without an absolute path.
//!
//! The last two are admitted by the very same layers as the first four - they
//! are reached only after [`Access::check`] has passed in full - and neither of
//! them takes or answers a path: the id is one this app issued for a session in
//! its own index, and ANY other value is the bare 404 an unknown route is
//! ([`super::saved`]).
//!
//! The actions, and the CLOSED allowlist of S6 P2 - each one a `POST`, the
//! whole of what a request may change:
//!
//! - `POST /<prefix>/api/send` with `{"chat":"…","text":"…"}`;
//! - `POST /<prefix>/api/stop` with `{"chat":"…"}`;
//! - `POST /<prefix>/api/answer` with `{"chat":"…","dialog":"…","answer":{…}}`;
//! - `POST /<prefix>/api/continue` with `{"id":"…"}`, the opaque id of a saved
//!   row (phone-sessions S4): it opens that stored session as a chat on the
//!   computer in the background, answers its chat id, and is the one action that
//!   starts a child.
//!
//! The panel actions (pwa-parity S9) join that same closed allowlist, POST only
//! and charged to the same action budget, each naming the chat it acts on:
//!
//! - `POST /<prefix>/api/review/mode` with
//!   `{"chat":"…","enabled":true|false,"scope":"clone"|"global"}` - the
//!   desktop Revisión tab's review-mode switch for that chat's child;
//! - `POST /<prefix>/api/review/confirm` with `{"chat":"…"}` - resends that
//!   chat's pending review-mode change with the confirmation token held in Rust.
//!
//! The per-chat profile routes (pwa-parity S11, T13c) join the same allowlist:
//!
//! - `POST /<prefix>/api/profile/refresh` with `{"chat":"…"}` - asks that chat's
//!   own child for its profile configuration;
//! - `POST /<prefix>/api/profile/apply` with
//!   `{"chat":"…","profile":"…","mode":"session"|"default"}` - the desktop's
//!   own apply with no confirmation token;
//! - `POST /<prefix>/api/profile/confirm` with `{"chat":"…"}` - resends that
//!   chat's pending apply with the token kept Rust-side. No editing route exists.
//!
//! Phone attachments (phone-attachments S3, S5; T2) add their closed pair of
//! `POST` routes through the same admission and action budget:
//!
//! - `POST /<prefix>/api/upload` with `{"chat":"…","kind":"image","name":"…","data":"<base64>"}`:
//!   the ONE route whose body bound is [`MAX_UPLOAD_BODY_BYTES`];
//! - `POST /<prefix>/api/upload/remove` with `{"chat":"…","id":"…"}`, which
//!   keeps the small [`MAX_BODY_BYTES`](super::server::MAX_BODY_BYTES) bound.
//!
//! The workspace adoption (pwa-parity S10, T10) is one more `POST` through the
//! same admission and action budget:
//!
//! - `POST /<prefix>/api/workspace/adopt` with
//!   `{"workspace"?: "…" | null, "path"?: "…"}`: add an existing folder under a
//!   known workspace (or the home folder) to the app's workspaces, answering its
//!   opaque id and label and opening no chat.
//!
//! The D2 diagram renderer (pwa-parity S12, T14) is one more `POST` through the
//! same admission, strict body and action budget, rendered off the request thread
//! by the computer's installed D2 CLI:
//!
//! - `POST /<prefix>/api/diagram` with `{"source":"<d2>","theme":"light"|"dark"}`:
//!   answer the SVG as `{"ok":true,"svg":"<svg>"}` or a fixed 424/422/503 refusal.
//!
//! Web Push's own routes (web-push S3, T3) go through the very same admission
//! and the very same closed method/path allowlist, and refuse while the
//! `phone_push` config flag is OFF:
//!
//! - `GET /<prefix>/api/push/key` - the app's own VAPID public key (65-byte
//!   uncompressed P-256 point, base64url without padding); the private key never
//!   leaves the folder;
//! - `POST /<prefix>/api/push/subscribe` with
//!   `{"endpoint":"…","keys":{"p256dh":"…","auth":"…"}}` - remember one
//!   browser subscription beside the secret prefix;
//! - `POST /<prefix>/api/push/unsubscribe` with `{"endpoint":"…"}` - forget it.
//!
//! Nothing of push is stored while the flag is OFF: the routes answer 403 and
//! never touch the key or subscription file.
//!
//! The safe settings surface (pwa-parity S11, T13a) adds two reads and the closed
//! set of settings actions, all behind the same admission and with the same
//! strict bodies and action budget:
//!
//! - `GET /<prefix>/api/settings` - the safe preferences, account names/statuses
//!   only and phone push state/devices, never a path, prefix or secret;
//! - `GET /<prefix>/api/settings/export` - the desktop's safe schema-1 settings
//!   document;
//! - `POST /<prefix>/api/settings/import` - validate and apply that document
//!   through the desktop's own strict rule;
//! - `POST /<prefix>/api/settings/{theme,font,language,notifications,terminal,editor}`
//!   and `.../{terminal,editor}/reset` - the desktop's own preference edits;
//! - `POST /<prefix>/api/settings/push`, `.../push/remove`, `.../push/test` -
//!   enable/disable push, remove one device by its stable id and send a test.
//!
//! Phone access on/off, prefix rotation, rechecking, account login, pickers,
//! updates/packages, Engram and every absolute path or secret stay deliberately
//! unreachable.
//!
//! Nothing else changes anything. A path that names a `GET` route answers `405` to
//! a `POST`, and `GET` on an action path answers `405` to the reading side; a path
//! that names no route at all is the same bare `404` whatever the method. There is
//! no generic intent route, no command name in any body, and no route that reads a
//! body except the actions and Web Push's two writes: the mapping from a path
//! to an intent is the closed match in [`route`], never a lookup a client can
//! reach.
//!
//! And `GET /<prefix>/<file>` serves the PWA's own shell (S5): the phone bundle is
//! a build of its own (`apps/desktop/phone`), embedded in the binary by `build.rs`
//! and answered from `assets`. A build that carries no bundle answers the one
//! placeholder page instead of failing, and neither a static file nor an API route
//! is ever reached without the whole admission of S3 passing first.
//!
//! A query value is percent-decoded (`encodeURIComponent`, the encoding the PWA
//! uses) and bounded; an id this side cannot read is an unknown topic, which is
//! the same 404 an unknown route is answered with - so a scanner learns nothing
//! about which of the two was wrong.
//!
//! The tailnet facts are read through the seam and cached for
//! [`re_read`](Access::re_read_every): `tailscale status --json` is a process
//! spawn, and a request every few hundred milliseconds must not start one. The
//! cache holds a failed read too, so a machine with no Tailscale installed is not
//! asked about once per request either; the interval is what a user who just
//! installed it waits for.
//!
//! The read happens OUTSIDE the cache's lock. The CLI is time-boxed by its own
//! deadline, and no request may wait behind another request's child: two requests
//! that arrive together may both spawn one, which is cheaper than a queue and
//! still bounded by the deadline.

use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use super::action::{Action, Actions, Budget, Kind, Outcome};
use super::admission::{self, Hosts};
use super::assets::page;
use super::composer::ComposerCatalog;
use super::diagram::Diagram;
use super::files;
use super::head::Head;
use super::hub_agent::{is_hub_path, HubAuth, HUB_PATH_PREFIX};
use super::hub_events::{self, is_hub_events_path, HUB_MOMENT_MAX_BODY_BYTES};
use super::hub_proxy::{HubDirectory, HubForwarder, HubProxy};
use super::live::{Live, Topic};
use super::prefix::PrefixStore;
use super::push::{HttpTransport, Moment, MomentKind, PushError, PushSender, PushStore};
use super::refusal::Refusal;
use super::response::Response;
use super::saved::{self, Saved};
use super::search::Search;
use super::server::{Limits, MAX_NEW_BODY_BYTES, MAX_UPLOAD_BODY_BYTES};
use super::tailnet::{Tailnet, TailnetFacts};
use super::workspace;
use super::workspaces::Workspaces;

/// How long the CLI's answer is reused before the next request reads it again:
/// long enough that a page's few requests cost one spawn, short enough that a
/// machine that joins a tailnet is usable a minute later without a restart.
pub const RE_READ: Duration = Duration::from_secs(60);

/// How long one id in a query string may be, in bytes. A session path is the
/// longest id this bridge takes, and no path is a kilobyte.
pub const MAX_QUERY_VALUE_BYTES: usize = 1024;

/// How many characters a saved-list search may carry (pwa-parity S3). It is a
/// title's worth of words, not a document: the bound keeps one request from
/// being a scan written by hand.
pub const MAX_SEARCH_CHARS: usize = 200;

/// The furthest page of the saved list a client may ask for (pwa-parity S3):
/// ten thousand pages of 50, an offset no list this app holds reaches.
pub const MAX_SAVED_OFFSET: usize = 500_000;

/// What one admitted request is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// `GET /<prefix>/api/ping`: the live check the Settings switch and the PWA's
    /// shell both make.
    Ping,
    /// `GET /<prefix>/api/inbox`: the event stream of every open chat (S4).
    Inbox,
    /// `GET /<prefix>/api/chat?id=<chat>`: the event stream of one chat (S4).
    Chat(String),
    /// `GET /<prefix>/api/agent?chat=<chat>&agent=<agent>`: one agent's thread
    /// (S4).
    Agent { chat: String, agent: String },
    /// `GET /<prefix>/api/machines`: the paired machines' public view model
    /// (ADR 0006, T3), never a path, URL, prefix or token.
    Machines,
    /// `api/m/<machine-id>/<rest>`: one paired machine's agent surface, proxied
    /// with that machine's pairing token and a bounded deadline (ADR 0006, T3).
    MachineProxy { method: String, target: String },
    /// `POST /hub-events/v1/moment`: one paired agent's finished-reply report
    /// (ADR 0006, T4), carrying the display name the hub registry vouches for.
    HubMoment { machine: String },
    /// `GET /<prefix>/api/saved`: the stored sessions the app does not hold open
    /// (phone-sessions S1), optionally filtered to one workspace by `workspace`
    /// (S8), searched by `q` over every stored session and paged by `offset`
    /// (pwa-parity S3).
    Saved {
        workspace: Option<String>,
        offset: usize,
        query: Option<String>,
    },
    /// `GET /<prefix>/api/session?id=<opaque>&before=<n>`: the READ-ONLY
    /// transcript of one saved session (phone-sessions S2), one page at a time
    /// (pwa-parity S4): the opaque id the list carries, and `before` = how many
    /// of the newest messages the page skips (absent = 0, the newest page).
    Session { id: String, before: u32 },
    /// `GET /<prefix>/api/composer`: the app's composer catalog for a NEW chat
    /// (pwa-parity S6): the foreground chip's model list, thinking levels and
    /// current values, so the new-chat sheet can offer them.
    Composer,
    /// `GET /<prefix>/api/settings`: the safe settings view (pwa-parity S11,
    /// T13a): preferences, account names/status only and phone push state/devices
    /// with no path, secret, prefix or phone-access switch.
    Settings,
    /// `GET /<prefix>/api/settings/export`: the safe schema-1 settings document
    /// the desktop's export command writes (pwa-parity S11, T13a).
    SettingsExport,
    /// `POST /<prefix>/api/settings/...`: the closed settings actions (pwa-parity
    /// S11, T13a), each one a desktop intent or shared rule behind the action
    /// budget.
    SettingsAction(Kind),
    /// `GET /<prefix>/api/workspaces`: every workspace the app knows
    /// (phone-new-chat S2, T2), each behind the opaque id the sidebar's grouping
    /// already names, with no path in the answer.
    Workspaces,
    /// `GET /<prefix>/api/tree?workspace=<opaque>`: the bounded, relative file
    /// listing of one known workspace (pwa-parity S10, T10), never its absolute
    /// path.
    Tree { workspace: String },
    /// `GET /<prefix>/api/file?workspace=<opaque>&path=<relative>`: one bounded,
    /// read-only file inside that workspace (pwa-parity S10, T10).
    File { workspace: String, path: String },
    /// `GET /<prefix>/api/folders?workspace=<opaque>&path=<relative>`: the
    /// bounded child-folder listing of a base folder (the home folder when no
    /// workspace id is named) plus a relative subpath (pwa-parity S10, T10).
    Folders {
        workspace: Option<String>,
        path: String,
    },
    /// `GET /<prefix>/api/search?workspace=<opaque>&q=<text>`: literal,
    /// case-insensitive code search of one known workspace (pwa-parity S10,
    /// T11), the desktop rule's matches without the display folder.
    Search { workspace: String, query: String },
    /// `POST /<prefix>/api/send`: send a prompt to one open chat (S6 P2, T4).
    Send,
    /// `POST /<prefix>/api/stop`: stop one chat's turn (S6 P2, T4).
    Stop,
    /// `POST /<prefix>/api/answer`: answer one chat's pending question (S6 P2,
    /// T4).
    Answer,
    /// `POST /<prefix>/api/continue`: open one STORED session as a chat on the
    /// computer, in the background (phone-sessions S4). The body names the opaque
    /// id a saved row carried, never a path.
    Continue,
    /// `POST /<prefix>/api/new`: start a NEW chat in a known workspace
    /// (phone-new-chat S2, T2), carrying its first message and optional
    /// validated attachments (phone-polish S7).
    New,
    /// `POST /<prefix>/api/close`: close one open chat (phone-new-chat S5,
    /// T2b), with `force` refusing to close a busy one.
    Close,
    /// `POST /<prefix>/api/agent/stop`: stop the RUNNING agent (helper) `agent`
    /// of the chat `chat` names (pwa-parity S1). One helper of that chat's
    /// child and nothing of another chat: the chat keeps running.
    AgentStop,
    /// `POST /<prefix>/api/chat/rename`: rename the open chat `chat` names to
    /// `name` (pwa-parity S2) - the desktop sidebar's rename: one `session_info`
    /// entry in the chat's session file, its title following on the next refresh.
    ChatRename,
    /// `POST /<prefix>/api/chat/delete`: delete the open chat `chat` names
    /// (pwa-parity S2) - the desktop sidebar's delete: its session file is
    /// removed, the chat leaves the open set and the session list is refreshed.
    ChatDelete,
    /// `POST /<prefix>/api/chat/composer`: ask one open chat's child for its
    /// composer data (pwa-parity S6) - its state, the models it offers and the
    /// thinking levels they support. The answers arrive in the chat snapshot.
    ChatComposer,
    /// `POST /<prefix>/api/chat/model`: make one model the open chat's model
    /// (pwa-parity S6).
    ChatModel,
    /// `POST /<prefix>/api/chat/effort`: set the open chat's thinking level
    /// (pwa-parity S6).
    ChatEffort,
    /// `POST /<prefix>/api/review/mode`: ask the open chat `chat` names to
    /// change its receipt-driven-development switch (pwa-parity S9), the
    /// desktop Revisión tab's own action for that chat.
    ReviewMode,
    /// `POST /<prefix>/api/review/confirm`: resend the pending review-mode
    /// change of the open chat `chat` names (pwa-parity S9), with the token
    /// that stays in that chat's panel.
    ReviewConfirm,
    /// `POST /<prefix>/api/profile/refresh`: ask one open chat's child for its
    /// profile configuration (pwa-parity S11, T13c).
    ProfileRefresh,
    /// `POST /<prefix>/api/profile/apply`: apply one profile to one open chat
    /// with the desktop's own apply rules (pwa-parity S11, T13c).
    ProfileApply,
    /// `POST /<prefix>/api/profile/confirm`: resend one open chat's pending
    /// profile apply with the token kept Rust-side (pwa-parity S11, T13c).
    ProfileConfirm,
    /// `POST /<prefix>/api/queue/take`: take one queued prompt out of an open
    /// chat's queue and answer its text (pwa-parity S7) - the desktop's own
    /// `TakeQueuedPrompt`, for a phone that wants to edit it.
    QueueTake,
    /// `POST /<prefix>/api/queue/drop`: drop one queued prompt of an open chat
    /// (pwa-parity S7): the same take, its text discarded.
    QueueDrop,
    /// `POST /<prefix>/api/diagram`: render one D2 diagram on the computer
    /// through the installed D2 CLI (pwa-parity S12, T14), off the request
    /// thread. Answers the SVG or a typed refusal; never installs D2 and keeps
    /// the phone's CSP unchanged.
    Diagram,
    /// `POST /<prefix>/api/workspace/create`: make `<parent>/<name>` inside a
    /// known workspace (or the home folder when none is named) and add it to the
    /// app's workspaces (pwa-parity S5) - the desktop's "Create a new folder"
    /// without its dialog, for the phone. Answers the new workspace's opaque id
    /// and label, never its path.
    WorkspaceCreate,
    /// `POST /<prefix>/api/workspace/adopt`: add an EXISTING folder, named by an
    /// opaque workspace id (or the home folder) and a relative subpath, to the
    /// app's workspaces (pwa-parity S10, T10). Answers its opaque id and label,
    /// never a path, and opens no chat or moves the foreground.
    WorkspaceAdopt,
    /// `POST /<prefix>/api/upload`: attach one image to a chat's pending images
    /// (phone-attachments S3, S5; T2). A route with a larger body bound.
    Upload,
    /// `POST /<prefix>/api/upload/remove`: take one pending image back off that
    /// chat (phone-attachments S3, S5; T2). Keeps the small body bound.
    UploadRemove,
    /// `GET /<prefix>/api/push/key`: the app's own VAPID public key for the
    /// browser's `applicationServerKey` (web-push S3, T3).
    PushKey,
    /// `POST /<prefix>/api/push/subscribe`: store one browser push
    /// subscription (web-push S3, T3).
    PushSubscribe,
    /// `POST /<prefix>/api/push/unsubscribe`: forget one browser push
    /// subscription (web-push S3, T3).
    PushUnsubscribe,
    /// A path this server knows, asked with a method it does not take: a `POST`
    /// of a reading route, a `GET` of an action (S3, T4). Answered 405.
    Method,
    /// `GET /<prefix>/<path>`: one file of the PWA's shell (S5), `path` being the
    /// part after the prefix (empty for the prefix itself, which is the shell's
    /// entry point). It is looked up in the embedded table and never resolved:
    /// a name the build does not carry answers a 404.
    Asset(String),
    /// Any other path: answered as a bare 404, inside the secret or outside it.
    NotFound,
}

impl Route {
    /// Whether this route answers with an event stream: the three GET routes of
    /// S4, and nothing else.
    pub fn is_stream(&self) -> bool {
        matches!(self, Self::Inbox | Self::Chat(_) | Self::Agent { .. })
    }

    /// What this route streams, `None` for the routes that are not streams.
    pub fn topic(&self) -> Option<Topic> {
        match self {
            Self::Inbox => Some(Topic::Inbox),
            Self::Chat(id) => Some(Topic::Chat(id.clone())),
            Self::Agent { chat, agent } => Some(Topic::Agent {
                chat: chat.clone(),
                agent: agent.clone(),
            }),
            Self::Ping
            | Self::Saved { .. }
            | Self::Session { .. }
            | Self::Workspaces
            | Self::Tree { .. }
            | Self::File { .. }
            | Self::Folders { .. }
            | Self::Search { .. }
            | Self::Composer
            | Self::Settings
            | Self::SettingsExport
            | Self::SettingsAction(_)
            | Self::Machines
            | Self::MachineProxy { .. }
            | Self::HubMoment { .. }
            | Self::Asset(_)
            | Self::NotFound
            | Self::Method
            | Self::Send
            | Self::Stop
            | Self::Answer
            | Self::Continue
            | Self::New
            | Self::Close
            | Self::AgentStop
            | Self::ChatRename
            | Self::ChatDelete
            | Self::WorkspaceCreate
            | Self::WorkspaceAdopt
            | Self::ChatComposer
            | Self::ChatModel
            | Self::ChatEffort
            | Self::ReviewMode
            | Self::ReviewConfirm
            | Self::ProfileRefresh
            | Self::ProfileApply
            | Self::ProfileConfirm
            | Self::QueueTake
            | Self::QueueDrop
            | Self::Diagram
            | Self::Upload
            | Self::UploadRemove
            | Self::PushKey
            | Self::PushSubscribe
            | Self::PushUnsubscribe => None,
        }
    }

    /// Whether this route is one of the actions: the only routes that read a body,
    /// and the only ones that can change anything.
    pub fn is_action(&self) -> bool {
        match self {
            // A machine proxy that carries a body is read through the action
            // path; its GET/HEAD stays with the one-write answers.
            Self::MachineProxy { method, .. } => !matches!(method.as_str(), "GET" | "HEAD"),
            _ => self.action().is_some(),
        }
    }

    /// Whether this route is one of Web Push's two writes: it reads a bounded
    /// JSON body just like an action, but its effect is the subscription store,
    /// never an app intent (web-push S3, T3).
    pub fn is_push_write(&self) -> bool {
        matches!(self, Self::PushSubscribe | Self::PushUnsubscribe)
    }

    /// Whether this route is the agent-to-hub moment report (phone-hub T4): a
    /// bounded JSON write of its own, independent of the phone actions' budget
    /// and of the phone's secret prefix.
    pub fn is_hub_moment(&self) -> bool {
        matches!(self, Self::HubMoment { .. })
    }

    /// Which action this route is, `None` for every reading route.
    pub fn action(&self) -> Option<Kind> {
        match self {
            Self::Send => Some(Kind::Send),
            Self::Stop => Some(Kind::Stop),
            Self::Answer => Some(Kind::Answer),
            Self::Continue => Some(Kind::Continue),
            Self::New => Some(Kind::New),
            Self::Close => Some(Kind::Close),
            Self::AgentStop => Some(Kind::AgentStop),
            Self::ChatRename => Some(Kind::ChatRename),
            Self::ChatDelete => Some(Kind::ChatDelete),
            Self::WorkspaceCreate => Some(Kind::WorkspaceCreate),
            Self::WorkspaceAdopt => Some(Kind::WorkspaceAdopt),
            Self::ChatComposer => Some(Kind::ChatComposer),
            Self::ChatModel => Some(Kind::ChatModel),
            Self::ChatEffort => Some(Kind::ChatEffort),
            Self::ReviewMode => Some(Kind::ReviewMode),
            Self::ReviewConfirm => Some(Kind::ReviewConfirm),
            Self::ProfileRefresh => Some(Kind::ProfileRefresh),
            Self::ProfileApply => Some(Kind::ProfileApply),
            Self::ProfileConfirm => Some(Kind::ProfileConfirm),
            Self::QueueTake => Some(Kind::QueueTake),
            Self::QueueDrop => Some(Kind::QueueDrop),
            Self::Diagram => Some(Kind::Diagram),
            Self::Upload => Some(Kind::Upload),
            Self::UploadRemove => Some(Kind::UploadRemove),
            Self::SettingsAction(kind) => Some(*kind),
            _ => None,
        }
    }

    /// How large a declared body this route may carry (phone-attachments S5,
    /// T2; phone-polish S7): `POST api/upload` gets [`MAX_UPLOAD_BODY_BYTES`],
    /// `POST api/new` gets [`MAX_NEW_BODY_BYTES`] for a new chat's attachments,
    /// and every other route keeps [`Limits::max_body_bytes`].
    pub fn body_limit(&self, limits: &Limits) -> usize {
        match self {
            Self::Upload => MAX_UPLOAD_BODY_BYTES,
            Self::New => MAX_NEW_BODY_BYTES,
            Self::MachineProxy { target, .. } => proxy_body_limit(target, limits),
            Self::HubMoment { .. } => HUB_MOMENT_MAX_BODY_BYTES,
            _ => limits.max_body_bytes,
        }
    }
}

/// Everything one request is judged against: the tailnet seam, the secret prefix,
/// the bounds, the cached facts, the live hub its stream routes subscribe to, and
/// what runs the actions (S6 P2).
pub struct Access {
    tailnet: Arc<dyn Tailnet>,
    prefix: Arc<PrefixStore>,
    limits: Limits,
    re_read: Duration,
    cached: Mutex<Option<(Instant, Result<TailnetFacts, String>)>>,
    live: Arc<Live>,
    /// What runs an action: the bridge's own fold of the intent the desktop uses
    /// (T4). Empty until the app arms it, and every action answers 503 until then.
    actions: Arc<Actions>,
    /// What lists and reads the STORED sessions (phone-sessions S1, S2): the
    /// app's own index, the opaque names it issued, the reads in flight and their
    /// cache. Empty until the bridge arms it, and both routes of it answer 503
    /// until then.
    saved: Arc<Saved>,
    /// What lists EVERY known workspace (phone-new-chat S2, T2): the app's own
    /// sidebar grouping behind one closure, armed by the bridge, empty until it
    /// answers 503. The same source gives the new-chat action its path.
    workspaces: Arc<Workspaces>,
    /// The app's composer catalog for a new chat (pwa-parity S6).
    composer: Arc<ComposerCatalog>,
    /// The workspace code search cell (pwa-parity S10, T11): the bound on
    /// searches in flight, the deadline and the off-thread worker.
    search: Arc<Search>,
    /// The D2 diagram cell (pwa-parity S12, T14): the bound on renders in
    /// flight, the deadline, the CLI seam and the small SVG cache.
    diagram: Arc<Diagram>,
    /// How many actions this server has left to spend (T4's rate bound). One
    /// budget for the server, because the phone is one client.
    budget: Mutex<Budget>,
    /// How many Web Push writes (subscribe/unsubscribe) this server has left to
    /// spend (web-push S3, T3): a token bucket of its own, so push traffic can
    /// never spend - or be stopped by - the four app actions' burst.
    push_budget: Mutex<Budget>,
    /// The Web Push key/subscription store (web-push S3, T3), `None` for an
    /// admission state built without one (every unit test that is not about
    /// push).
    push: Option<Arc<PushStore>>,
    /// The hub's one push sender (phone-hub T4), shared with the service so the
    /// hub-events endpoint uses the same transport seam and 429 backoff as the
    /// agent's own moments.
    push_sender: Arc<Mutex<Arc<PushSender>>>,
    /// Whether the `phone_push` config flag is ON. Shared with the service so a
    /// later toggle answers on the same running server without a restart.
    push_enabled: Arc<AtomicBool>,
    /// Where the hub entry point's pairing token comes from (ADR 0006, T2).
    hub_agent: HubAuth,
    /// The hub's phone-facing machine directory and transport (ADR 0006, T3).
    hub: Arc<HubProxy>,
}

impl Access {
    /// The admission state of one server: where the facts come from, the secret it
    /// compares, and the bounds it enforces. The hub is the server's own, since
    /// nothing else can be serving a phone without one.
    pub fn new(tailnet: Arc<dyn Tailnet>, prefix: Arc<PrefixStore>, limits: Limits) -> Self {
        Self::with_live(Arc::new(Live::new()), tailnet, prefix, limits)
    }

    /// The same, over the hub a run shares with the bridge that feeds it (S4):
    /// the switch's service keeps ONE [`Live`] for the whole run, so a stream
    /// survives a server that is stopped and started again only as a topic -
    /// which is exactly what the client's reconnect rule assumes.
    pub fn with_live(
        live: Arc<Live>,
        tailnet: Arc<dyn Tailnet>,
        prefix: Arc<PrefixStore>,
        limits: Limits,
    ) -> Self {
        let hub_agent = HubAuth::from_prefix(&prefix);
        let hub = Arc::new(HubProxy::production(prefix.path().parent()));
        Self {
            tailnet,
            prefix,
            limits,
            re_read: RE_READ,
            cached: Mutex::new(None),
            live,
            actions: Arc::new(Actions::new()),
            saved: Arc::new(Saved::new()),
            workspaces: Arc::new(Workspaces::new()),
            composer: Arc::new(ComposerCatalog::new()),
            search: Arc::new(Search::new()),
            diagram: Arc::new(Diagram::new()),
            budget: Mutex::new(Budget::new(limits.action_burst)),
            push_budget: Mutex::new(Budget::new(limits.push_burst)),
            push: None,
            push_sender: Arc::new(Mutex::new(Arc::new(PushSender::new(Arc::new(
                HttpTransport::new(),
            ))))),
            push_enabled: Arc::new(AtomicBool::new(false)),
            hub_agent,
            hub,
        }
    }

    /// The same admission over an injected hub directory and transport (ADR
    /// 0006, T3), so tests name machines and answers without a real network.
    pub fn with_hub_proxy(mut self, hub: HubProxy) -> Self {
        self.hub = Arc::new(hub);
        self
    }

    /// The same admission over injected hub seams (ADR 0006, T3).
    pub fn with_hub_seams(
        mut self,
        directory: Arc<dyn HubDirectory>,
        forwarder: Arc<dyn HubForwarder>,
    ) -> Self {
        self.hub = Arc::new(HubProxy::new(directory, forwarder));
        self
    }

    /// The same admission over an injected hub machine directory (ADR 0006, T3).
    pub fn with_hub_directory(mut self, directory: Arc<dyn HubDirectory>) -> Self {
        self.hub = Arc::new(self.hub.with_directory(directory));
        self
    }

    /// The same admission over an injected hub transport (ADR 0006, T3).
    pub fn with_hub_forwarder(mut self, forwarder: Arc<dyn HubForwarder>) -> Self {
        self.hub = Arc::new(self.hub.with_forwarder(forwarder));
        self
    }

    /// The same admission over an injected hub pairing token source (ADR 0006,
    /// T2), so tests name the token without touching the real phone folder.
    pub fn with_hub_agent(mut self, hub_agent: HubAuth) -> Self {
        self.hub_agent = hub_agent;
        self
    }

    /// The same admission over the phone's Web Push store (web-push S3, T3).
    /// `enabled` is the shared `phone_push` flag: while it is OFF every push
    /// route refuses before touching the store.
    pub fn with_push(mut self, push: Arc<PushStore>, enabled: Arc<AtomicBool>) -> Self {
        self.push = Some(push);
        self.push_enabled = enabled;
        self
    }

    /// Share the service's push sender with this admission (phone-hub T4), so
    /// the hub-events endpoint sends through the same transport seam.
    pub fn with_push_sender(mut self, sender: Arc<Mutex<Arc<PushSender>>>) -> Self {
        self.push_sender = sender;
        self
    }

    /// Whether the Web Push flag is ON right now.
    pub fn push_enabled(&self) -> bool {
        self.push_enabled.load(Ordering::SeqCst)
    }

    /// The push store only while the flag is ON; `None` means the routes refuse
    /// with [`Refusal::PushOff`] and store nothing.
    fn push_store(&self) -> Option<&Arc<PushStore>> {
        if self.push_enabled() {
            self.push.as_ref()
        } else {
            None
        }
    }

    /// The same admission over the cell that lists and reads the stored sessions
    /// (phone-sessions S1, S2): one cell per run, so the app arms it once and
    /// every server it starts shares it.
    pub fn with_saved(mut self, saved: Arc<Saved>) -> Self {
        self.saved = saved;
        self
    }

    /// The same admission over the cell that lists every known workspace
    /// (phone-new-chat S2, T2): one cell per run, shared across starts/stops.
    pub fn with_workspaces(mut self, workspaces: Arc<Workspaces>) -> Self {
        self.workspaces = workspaces;
        self
    }

    /// The same admission over the app's composer catalog (pwa-parity S6).
    pub fn with_composer(mut self, composer: Arc<ComposerCatalog>) -> Self {
        self.composer = composer;
        self
    }

    /// The same admission over the cell that runs the actions (T4): one cell
    /// per run, so the app arms it once and every server it starts shares it.
    pub fn with_actions(mut self, actions: Arc<Actions>) -> Self {
        self.actions = actions;
        self
    }

    /// How long the tailnet facts are reused. Nothing ships with anything but
    /// [`RE_READ`]; the setter exists so a test can watch the re-read happen
    /// without waiting a minute.
    pub fn re_read_every(mut self, interval: Duration) -> Self {
        self.re_read = interval;
        self
    }

    /// The bounds this server enforces.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// The secret prefix the running server compares against, so the caller can
    /// show it in the address the phone opens and rotate it from Settings.
    pub fn prefix(&self) -> &PrefixStore {
        &self.prefix
    }

    /// The live hub the streams subscribe to.
    pub fn live(&self) -> &Arc<Live> {
        &self.live
    }

    /// The cell that runs the actions, so the app can arm it once.
    pub fn actions(&self) -> &Arc<Actions> {
        &self.actions
    }

    /// The cell that lists and reads the saved sessions (phone-sessions S1, S2),
    /// so the app can arm it once and every server it starts shares it.
    pub fn saved(&self) -> &Arc<Saved> {
        &self.saved
    }

    /// The cell that lists the known workspaces, so the app can arm it once.
    pub fn workspaces(&self) -> &Arc<Workspaces> {
        &self.workspaces
    }

    /// The cell that runs workspace code searches, shared across the servers
    /// this admission serves.
    pub fn search(&self) -> &Arc<Search> {
        &self.search
    }

    /// The cell that renders D2 diagrams on the computer (pwa-parity S12, T14).
    pub fn diagram(&self) -> &Arc<Diagram> {
        &self.diagram
    }

    /// The whole admission pipeline, in S3's order: peer, then the tailnet facts
    /// (which the `Host` allowlist and the owner check both come from), then
    /// `Host`, then the owner, then the secret, then the same-site rule, then the
    /// body's type and its route's length bound. What survives all of them
    /// reaches a route.
    pub fn check(&self, peer: IpAddr, head: &Head) -> Result<Route, Refusal> {
        if is_hub_events_path(head.path()) {
            self.check_hub_events(peer, head)
        } else if is_hub_path(head.path()) {
            self.check_hub(peer, head)
        } else {
            self.check_phone(peer, head)
        }
    }

    /// The phone's admission layers: peer, tailnet facts, `Host`, owner, secret
    /// prefix, same-site, content type and the body bound.
    fn check_phone(&self, peer: IpAddr, head: &Head) -> Result<Route, Refusal> {
        admission::peer(peer)?;

        let facts = self.facts()?;
        let hosts = Hosts::new(&facts.dns_name);

        admission::host(head, &hosts)?;
        admission::login(head, &facts.login)?;

        let prefix = self.prefix.current();
        admission::prefix_allows(head, &prefix)?;

        admission::samesite(head, &hosts)?;
        admission::content_type(head)?;
        // The route is known before the body's bound is applied, so only the
        // upload route gets the larger one (phone-attachments S5, T2).
        let route = route(head.method(), head.path(), query_of(head), &prefix);
        admission::route_body_length(head, &route, &self.limits)?;

        Ok(route)
    }

    /// The agent-to-hub moment admission (ADR 0006, T4). The Bearer token is
    /// authenticated against the hub's paired machine registry before any
    /// tailnet read or host check, so a missing, malformed or unknown token is
    /// always the phone's bare 404 and touches nothing. After authenticating,
    /// the request passes the same loopback, Host, owner, content type and
    /// route-bound layers as the phone.
    pub fn check_hub_events(&self, peer: IpAddr, head: &Head) -> Result<Route, Refusal> {
        let Some(token) = hub_events::bearer_token(head) else {
            return Err(Refusal::Prefix);
        };
        let Some(machine) = self.hub.machine_for_token(token) else {
            return Err(Refusal::Prefix);
        };
        admission::peer(peer)?;

        let facts = self.facts()?;
        let hosts = Hosts::new(&facts.dns_name);

        admission::host(head, &hosts)?;
        admission::login(head, &facts.login)?;

        admission::content_type(head)?;
        let route = hub_events::route(head.method(), head.path(), query_of(head), machine)?;
        admission::route_body_length(head, &route, &self.limits)?;

        Ok(route)
    }

    /// The agent's machine-to-machine admission (ADR 0006, T2): the pairing
    /// token replaces the phone's secret prefix, and after authenticating the
    /// request the very same closed dispatch and admission layers as the phone
    /// run against the path with [`HUB_PATH_PREFIX`] stripped.
    ///
    /// The token is checked before any tailnet read or host check, so a missing,
    /// malformed or unknown token is always the phone's bare 404 and touches
    /// nothing.
    pub fn check_hub(&self, peer: IpAddr, head: &Head) -> Result<Route, Refusal> {
        if !self.hub_agent.authorized(head) {
            return Err(Refusal::Prefix);
        }
        admission::peer(peer)?;

        let facts = self.facts()?;
        let hosts = Hosts::new(&facts.dns_name);

        admission::host(head, &hosts)?;
        admission::login(head, &facts.login)?;

        admission::samesite(head, &hosts)?;
        admission::content_type(head)?;
        let route = route_under(head.method(), head.path(), query_of(head), HUB_PATH_PREFIX);
        admission::route_body_length(head, &route, &self.limits)?;

        Ok(route)
    }

    /// The bytes a client receives for `head` from `peer`, for the routes that are
    /// answered in one write.
    ///
    /// A stream route answers its HEAD alone here: the events are written by the
    /// server for as long as the stream lives (see `server::stream_live`).
    pub fn answer(&self, peer: IpAddr, head: &Head) -> Response {
        let response = match self.check(peer, head) {
            Ok(Route::Ping) => Response::ping(),
            Ok(Route::Machines) => self.hub.machines_response(),
            Ok(route @ Route::MachineProxy { .. }) => match route {
                Route::MachineProxy { method, .. }
                    if !matches!(method.as_str(), "GET" | "HEAD") =>
                {
                    Response::refusal(&Refusal::Method)
                }
                Route::MachineProxy { method, target } => {
                    self.hub.forward_answer(&method, &target, head, &[])
                }
                _ => Response::not_found(),
            },
            Ok(Route::Saved {
                workspace,
                offset,
                query,
            }) => json(
                self.saved
                    .list(workspace.as_deref(), query.as_deref(), offset),
            ),
            Ok(Route::Session { id, before }) => json(self.saved.transcript(&id, before)),
            Ok(Route::Workspaces) => json(self.workspaces.list()),
            Ok(Route::Tree { workspace }) => self.tree_answer(&workspace),
            Ok(Route::File { workspace, path }) => self.file_answer(&workspace, &path),
            Ok(Route::Folders { workspace, path }) => {
                self.folders_answer(workspace.as_deref(), &path)
            }
            Ok(Route::Search { workspace, query }) => self.search_answer(&workspace, &query),
            Ok(Route::Composer) => json(self.composer.read()),
            Ok(Route::Settings) => json(self.actions.settings().read()),
            Ok(Route::SettingsExport) => json(self.actions.settings().export()),
            Ok(Route::Asset(path)) => page(&path),
            Ok(route) if route.is_stream() => Response::event_stream(),
            Ok(Route::PushKey) => self.push_key_answer(),
            // A push write answered here is one whose body was never read:
            // while the flag is OFF it refuses as OFF; while ON the method is
            // the only truthful answer without a body.
            Ok(Route::PushSubscribe) | Ok(Route::PushUnsubscribe) => {
                if self.push_enabled() {
                    Response::refusal(&Refusal::Method)
                } else {
                    Response::refusal(&Refusal::PushOff)
                }
            }
            // An action answered here is an action whose body was never read, which
            // the server never does: the route's own method is what it is told.
            Ok(Route::Method)
            | Ok(Route::HubMoment { .. })
            | Ok(Route::Send)
            | Ok(Route::Stop)
            | Ok(Route::Answer)
            | Ok(Route::Continue)
            | Ok(Route::New)
            | Ok(Route::Close)
            | Ok(Route::AgentStop)
            | Ok(Route::ChatRename)
            | Ok(Route::ChatDelete)
            | Ok(Route::WorkspaceCreate)
            | Ok(Route::WorkspaceAdopt)
            | Ok(Route::ChatComposer)
            | Ok(Route::ChatModel)
            | Ok(Route::ChatEffort)
            | Ok(Route::ReviewMode)
            | Ok(Route::ReviewConfirm)
            | Ok(Route::ProfileRefresh)
            | Ok(Route::ProfileApply)
            | Ok(Route::ProfileConfirm)
            | Ok(Route::QueueTake)
            | Ok(Route::QueueDrop)
            | Ok(Route::Diagram)
            | Ok(Route::Upload)
            | Ok(Route::UploadRemove)
            | Ok(Route::SettingsAction(_)) => Response::refusal(&Refusal::Method),
            Ok(_) => Response::not_found(),
            Err(refusal) => Response::refusal(&refusal),
        };
        if head.method() == "HEAD" {
            response.without_body()
        } else {
            response
        }
    }

    /// What one action answers (S6 P2, T4; phone-sessions S4), from the body the
    /// server read.
    ///
    /// The whole admission runs again, on the same head: this is one function of
    /// the request, so no path reaches the actor without every layer of S3 passing
    /// first. Only an action route reaches the actor at all - anything else is told
    /// the method it used is not this path's - and only one whose body parsed into
    /// one of the four shapes.
    pub fn act(&self, peer: IpAddr, head: &Head, body: &str) -> Response {
        let route = match self.check(peer, head) {
            Ok(route) => route,
            Err(refusal) => return Response::refusal(&refusal),
        };
        if let Route::MachineProxy { method, target } = &route {
            if !matches!(method.as_str(), "GET" | "HEAD") {
                return self
                    .hub
                    .forward_answer(method, target, head, body.as_bytes());
            }
        }
        match route {
            Route::HubMoment { machine } => return self.hub_moment(&machine, body),
            Route::PushSubscribe => return self.push_subscribe(head, body),
            Route::PushUnsubscribe => return self.push_unsubscribe(body),
            _ => {}
        }
        let Some(kind) = route.action() else {
            return Response::refusal(&Refusal::Method);
        };
        let action = match kind.parse(body) {
            Ok(action) => action,
            Err(refusal) => return Response::refusal(&refusal),
        };
        // The D2 diagram action does not touch the app's state: the render cell
        // does the bounded CLI work and answers the SVG or its fixed refusal.
        let action = match action {
            Action::Diagram { source, theme } => {
                return match self.diagram.render(&source, theme) {
                    Ok(svg) => Response::action(Outcome::Diagram { svg }.json()),
                    Err(refusal) => Response::refusal(&refusal),
                };
            }
            other => other,
        };
        match self.actions.run(action) {
            Ok(outcome) => Response::action(outcome.json()),
            Err(complaint) => Response::refusal(&complaint.refusal()),
        }
    }

    /// `GET api/tree`: the workspace's bounded relative file listing, or the bare
    /// 404 for an unknown workspace or a folder that disappeared.
    fn tree_answer(&self, workspace: &str) -> Response {
        let Some(path) = self.workspaces.path(workspace) else {
            return Response::not_found();
        };
        match files::tree(&path) {
            Some(body) => Response::json(body),
            None => Response::not_found(),
        }
    }

    /// `GET api/file`: one bounded file inside the workspace, or the bare 404
    /// for an unknown workspace or a target the desktop reader refuses.
    fn file_answer(&self, workspace: &str, relative: &str) -> Response {
        let Some(path) = self.workspaces.path(workspace) else {
            return Response::not_found();
        };
        match files::read(&path, relative) {
            Some(body) => Response::json(body),
            None => Response::not_found(),
        }
    }

    /// `GET api/folders`: the bounded child-folder listing of the home folder or
    /// one known workspace, plus a relative subpath. An unknown workspace or a
    /// target outside/missing from the base is the same bare 404.
    fn folders_answer(&self, workspace: Option<&str>, relative: &str) -> Response {
        let base = match workspace {
            Some(id) => match self.workspaces.path(id) {
                Some(path) => path,
                None => return Response::not_found(),
            },
            None => match files::home() {
                Some(path) => path,
                None => return Response::not_found(),
            },
        };
        match files::folders(&base, relative) {
            Some(body) => Response::json(body),
            None => Response::not_found(),
        }
    }

    /// `GET api/search`: the desktop search rule over one known workspace's
    /// canonical folder, on a bounded worker, answered without any absolute path.
    /// An unknown workspace is the bare 404; a busy or over-deadline search is
    /// the typed 503 refusal.
    fn search_answer(&self, workspace: &str, query: &str) -> Response {
        let Some(path) = self.workspaces.path(workspace) else {
            return Response::not_found();
        };
        json(self.search.search(&path, query))
    }

    /// `POST /hub-events/v1/moment` (phone-hub T4): parse the strict bounded
    /// body, and while this hub's phone push is on send ONE `done` moment to the
    /// hub's own push subscriptions with the title naming the machine and the
    /// chat. While push is off the answer is 200 and nothing is sent.
    fn hub_moment(&self, machine: &str, body: &str) -> Response {
        let chat_title = match hub_events::parse_moment(body) {
            Ok(title) => title,
            Err(refusal) => return Response::refusal(&refusal),
        };
        if !self.push_enabled() {
            return Response::action(r#"{"ok":true}"#.to_owned());
        }
        let Some(store) = self.push.as_ref() else {
            return Response::refusal(&Refusal::PushUnavailable);
        };
        let sender = lock(&self.push_sender).clone();
        let moment = Moment {
            kind: MomentKind::Done,
            chat_id: String::new(),
            title: format!("{machine}: {chat_title}"),
            workspace: None,
            message: None,
        };
        match sender.send_moment(store, &moment) {
            Ok(()) => Response::action(r#"{"ok":true}"#.to_owned()),
            Err(PushError::Invalid) => Response::refusal(&Refusal::Body),
            Err(PushError::Storage(_)) => Response::refusal(&Refusal::PushUnavailable),
        }
    }

    /// `GET api/push/key`: the VAPID public key as JSON, or the OFF/unavailable
    /// refusal. The private PKCS#8 document never leaves the store.
    fn push_key_answer(&self) -> Response {
        let Some(store) = self.push_store() else {
            return Response::refusal(&Refusal::PushOff);
        };
        match store.public_key() {
            Ok(key) => Response::json(serde_json::json!({ "publicKey": key }).to_string()),
            Err(_error) => Response::refusal(&Refusal::PushUnavailable),
        }
    }

    /// `POST api/push/subscribe`: strict JSON, then validated keys/endpoint and
    /// a fixed-vocabulary label from the User-Agent. Refused while OFF before
    /// any parsing or storage.
    fn push_subscribe(&self, head: &Head, body: &str) -> Response {
        let Some(store) = self.push_store() else {
            return Response::refusal(&Refusal::PushOff);
        };
        let input = match parse_subscribe(body) {
            Ok(input) => input,
            Err(refusal) => return Response::refusal(&refusal),
        };
        // The raw User-Agent is handed to the fixed-vocabulary mapper only; it
        // is never stored, echoed or logged.
        let user_agent = head.header("user-agent");
        match store.subscribe(&input.endpoint, &input.p256dh, &input.auth, user_agent) {
            Ok(_entry) => Response::action(r#"{"ok":true}"#.to_owned()),
            Err(error) => Response::refusal(&push_refusal(error)),
        }
    }

    /// `POST api/push/unsubscribe`: strict JSON with one endpoint; removing a
    /// gone endpoint is a successful no-op.
    fn push_unsubscribe(&self, body: &str) -> Response {
        let Some(store) = self.push_store() else {
            return Response::refusal(&Refusal::PushOff);
        };
        let endpoint = match parse_unsubscribe(body) {
            Ok(endpoint) => endpoint,
            Err(refusal) => return Response::refusal(&refusal),
        };
        match store.unsubscribe(&endpoint) {
            Ok(()) => Response::action(r#"{"ok":true}"#.to_owned()),
            Err(error) => Response::refusal(&push_refusal(error)),
        }
    }

    /// Spend one action of this server's budget, answering whether it was there.
    ///
    /// It is taken AFTER the whole admission passed, so a stranger who cannot get
    /// past the secret cannot spend the phone's own allowance, and BEFORE the body
    /// is read, so a flood of half-sent bodies is bounded too.
    pub fn spend_action(&self) -> bool {
        let limits = self.limits;
        let now = Instant::now();
        let mut budget = lock(&self.budget);
        budget.take(limits.action_burst, limits.action_refill, now)
    }

    /// Spend one push write of this server's dedicated token bucket, answering
    /// whether it was there (web-push S3, T3). Taken AFTER the whole admission
    /// passed and BEFORE the body is read, for the same reasons as
    /// [`spend_action`](Self::spend_action), from a bucket separate from the
    /// four app actions' burst.
    pub fn spend_push_write(&self) -> bool {
        let limits = self.limits;
        let now = Instant::now();
        let mut budget = lock(&self.push_budget);
        budget.take(limits.push_burst, limits.push_refill, now)
    }

    /// The facts of this machine, or the cached answer while it is still fresh.
    ///
    /// The lock is taken to read the cache and again to store the new answer, never
    /// across the read itself: `tailscale status --json` may take its whole
    /// deadline, and a request must not be held open by another request's child.
    fn facts(&self) -> Result<TailnetFacts, Refusal> {
        let now = Instant::now();
        if let Some(answer) = self.within_re_read(now) {
            return answer.map_err(Refusal::Tailnet);
        }
        let answer = self.tailnet.facts();
        *lock(&self.cached) = Some((now, answer.clone()));
        answer.map_err(Refusal::Tailnet)
    }

    /// The cached answer while it is younger than the re-read interval.
    fn within_re_read(&self, now: Instant) -> Option<Result<TailnetFacts, String>> {
        let cached = lock(&self.cached);
        let (read_at, answer) = cached.as_ref()?;
        if now.duration_since(*read_at) < self.re_read {
            Some(answer.clone())
        } else {
            None
        }
    }
}

/// What the routes of this slice answer with, from an admitted request.
///
/// The path is compared as it arrived, never percent-decoded: `/<secret>/api/...`
/// is the only target, and an encoding trick can only fail to match it. The
/// QUERY is decoded, because it carries the ids the phone asks about.
///
/// The METHOD is the router's other half. The actions are `POST` and
/// nothing else, so `GET` on one of their paths is `405`; the reading routes are
/// `GET`/`HEAD` and nothing else, so a `POST` of one is `405` too. A path that
/// names no route is the same bare `404` under either method: the allowlist is
/// the closed match below, and there is no other way in.
///
/// Beyond the API the prefix names the PWA's own files (S5). The prefix is the
/// only door: a path that does not start with it is a 404 whatever it names, and
/// what it names after the prefix is a LOOKUP in the embedded table (`assets`),
/// so `..` and an absolute path resolve to nothing rather than to a file.
fn route(method: &str, path: &str, query: &str, prefix: &str) -> Route {
    route_under(method, path, query, &format!("/{prefix}"))
}

/// The same closed routing table under any base path: the phone's `/<prefix>`
/// or the agent's [`HUB_PATH_PREFIX`]. One dispatcher serves both entry points.
fn route_under(method: &str, path: &str, query: &str, under: &str) -> Route {
    // The whole `api` subtree belongs to the API, and never to a file the bundle
    // could be built with: a name under it that is no route is the same bare 404,
    // whatever the bundle holds.
    if path == format!("{under}/api") {
        return Route::NotFound;
    }
    if let Some(rest) = path.strip_prefix(&format!("{under}/api/")) {
        return api(rest, query, method);
    }
    // The shell's own files are a page load, and only a page load: nothing can be
    // changed by fetching one.
    if !matches!(method, "GET" | "HEAD") {
        return Route::NotFound;
    }
    // The prefix itself is the shell's entry point, spelled either way a client
    // arrives at it: `/prefix` (what a copied address may be) and `/prefix/`.
    if path == under {
        return Route::Asset(String::new());
    }
    match path.strip_prefix(&format!("{under}/")) {
        Some(file) => Route::Asset(file.to_owned()),
        None => Route::NotFound,
    }
}

/// One API route, by its name under `/<prefix>/api/`, and the method it takes.
fn api(rest: &str, query: &str, method: &str) -> Route {
    // The hub's phone-facing machine routes (ADR 0006, T3). `api/machines` is a
    // reading route; `api/m/...` takes the phone's normal methods and is
    // resolved against the injected directory when it is answered.
    if rest == "machines" {
        return if matches!(method, "GET" | "HEAD") {
            Route::Machines
        } else {
            Route::Method
        };
    }
    if rest == "m" || rest.starts_with("m/") {
        return if matches!(method, "GET" | "HEAD" | "POST") {
            let mut target = format!("api/{rest}");
            if !query.is_empty() {
                target.push('?');
                target.push_str(query);
            }
            Route::MachineProxy {
                method: method.to_owned(),
                target,
            }
        } else {
            Route::NotFound
        };
    }
    // The actions of S6 P2 and `continue`, and the closed set of what can change
    // anything.
    if let Some(route) = action_route(rest) {
        return if method == "POST" {
            route
        } else {
            Route::Method
        };
    }
    // Web Push's two writes are their own closed pair (web-push S3, T3): POST
    // only, and never an app intent.
    if let Some(route) = push_write_route(rest) {
        return if method == "POST" {
            route
        } else {
            Route::Method
        };
    }
    // Every other API route READS, and a reading route is a `GET` (or its `HEAD`).
    if !matches!(method, "GET" | "HEAD") {
        return match rest {
            "ping" | "inbox" | "chat" | "agent" | "saved" | "session" | "workspaces" | "tree"
            | "file" | "folders" | "search" | "composer" | "push/key" | "settings"
            | "settings/export" => Route::Method,
            _ => Route::NotFound,
        };
    }
    match rest {
        "ping" => Route::Ping,
        "inbox" => Route::Inbox,
        "chat" => query_value(query, "id").map_or(Route::NotFound, Route::Chat),
        "agent" => match (query_value(query, "chat"), query_value(query, "agent")) {
            (Some(chat), Some(agent)) => Route::Agent { chat, agent },
            _ => Route::NotFound,
        },
        // The list of the stored sessions (phone-sessions S1), optionally filtered
        // by one workspace's opaque id (S8).
        "saved" => saved_route(query),
        // One of them, by an id shaped like the names this app issues (S2, S3): a
        // raw path, a `..`, or any other shape never reaches the app's index.
        "session" => match query_value(query, "id") {
            Some(id) if saved::id_shaped(&id) => match raw_param(query, "before") {
                Param::Absent => Route::Session { id, before: 0 },
                Param::Value(raw) => match parse_offset(&raw) {
                    Some(before) => Route::Session {
                        id,
                        before: before as u32,
                    },
                    None => Route::NotFound,
                },
                Param::Malformed => Route::NotFound,
            },
            _ => Route::NotFound,
        },
        // Every workspace the app knows (phone-new-chat S2, T2): bounded and
        // path-free, the opaque id is what the new-chat action takes back.
        "workspaces" => Route::Workspaces,
        // Read-only files and folders (pwa-parity S10, T10): opaque workspace ids
        // and relative names only, never an absolute path.
        "tree" => tree_route(query),
        "file" => file_route(query),
        "folders" => folders_route(query),
        "search" => search_route(query),
        "composer" => Route::Composer,
        // The safe settings view and its safe document export (pwa-parity S11,
        // T13a).
        "settings" => Route::Settings,
        "settings/export" => Route::SettingsExport,
        // The app's own VAPID public key (web-push S3, T3).
        "push/key" => Route::PushKey,
        _ => Route::NotFound,
    }
}

/// The phone's own body bound for a proxied machine route (ADR 0006, T3): the
/// upload and new-chat routes keep the larger caps every other phone route
/// already gives them, and every other machine route keeps the small one.
fn proxy_body_limit(target: &str, limits: &Limits) -> usize {
    let path = target.split('?').next().unwrap_or(target);
    let rest = path
        .strip_prefix("api/m/")
        .and_then(|rest| rest.split_once('/'))
        .map(|(_id, tail)| tail)
        .unwrap_or_default();
    match rest {
        "api/upload" => MAX_UPLOAD_BODY_BYTES,
        "api/new" => MAX_NEW_BODY_BYTES,
        _ => limits.max_body_bytes,
    }
}

/// Web Push's two write paths, the closed pair of `POST api/push/...` routes
/// (web-push S3, T3).
fn push_write_route(rest: &str) -> Option<Route> {
    match rest {
        "push/subscribe" => Some(Route::PushSubscribe),
        "push/unsubscribe" => Some(Route::PushUnsubscribe),
        _ => None,
    }
}

/// The saved list's route: the optional workspace filter (phone-sessions S8),
/// the search text and the page offset (pwa-parity S3).
///
/// No filter lists everything. Every value that IS present must be understood
/// whole: the workspace filter shaped like an id this app issues
/// ([`workspace::id_shaped`] - a raw path, a `..` or another shape and an empty
/// `workspace=` are all the same bare 404 an unknown route is), an `offset` of
/// digits only and at most [`MAX_SAVED_OFFSET`], a `q` of at most
/// [`MAX_SEARCH_CHARS`] characters with no control byte. A value that is present
/// and empty, repeated or of another shape is never read as "no filter": a
/// client that sent something is told it was not understood rather than shown
/// the wrong list.
///
/// `offset` and `q` are read from the RAW decoded value, never the trimmed one
/// (`raw_param`): a tab or a newline at the edge of a value is a control byte
/// this route refuses, and trimming first would have swallowed it and accepted
/// the request.
/// The closed query parser of the T10 file routes: only the named parameters,
/// each at most once, percent-decoded and NEVER trimmed, and at most
/// [`MAX_QUERY_VALUE_BYTES`]. An unknown key, a repeated key, a valueless pair,
/// a malformed escape or an overlong value is refused whole.
fn closed_query(query: &str, allowed: &[&str]) -> Option<Vec<(String, String)>> {
    let mut out: Vec<(String, String)> = Vec::new();
    if query.is_empty() {
        return Some(out);
    }
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=')?;
        if !allowed.contains(&key) || out.iter().any(|(known, _)| known == key) {
            return None;
        }
        let decoded = percent_decode(value)?;
        if decoded.len() > MAX_QUERY_VALUE_BYTES {
            return None;
        }
        out.push((key.to_owned(), decoded));
    }
    Some(out)
}

fn query_param<'a>(params: &'a [(String, String)], name: &str) -> Option<&'a str> {
    params
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

/// `GET api/tree?workspace=<32-hex>`: the workspace id is required and must be
/// shaped like one this app issues; nothing else is accepted.
fn tree_route(query: &str) -> Route {
    let Some(params) = closed_query(query, &["workspace"]) else {
        return Route::NotFound;
    };
    let Some(workspace) = query_param(&params, "workspace") else {
        return Route::NotFound;
    };
    if !workspace::id_shaped(workspace) {
        return Route::NotFound;
    }
    Route::Tree {
        workspace: workspace.to_owned(),
    }
}

/// `GET api/file?workspace=<32-hex>&path=<relative>`: both required, the path a
/// strict relative path ([`files::relative_path`]).
fn file_route(query: &str) -> Route {
    let Some(params) = closed_query(query, &["workspace", "path"]) else {
        return Route::NotFound;
    };
    let Some(workspace) = query_param(&params, "workspace") else {
        return Route::NotFound;
    };
    if !workspace::id_shaped(workspace) {
        return Route::NotFound;
    }
    let Some(raw) = query_param(&params, "path") else {
        return Route::NotFound;
    };
    let Some(path) = files::relative_path(raw, false) else {
        return Route::NotFound;
    };
    Route::File {
        workspace: workspace.to_owned(),
        path,
    }
}

/// `GET api/folders[?workspace=<32-hex>&path=<relative>]`: the workspace id is
/// optional (absent = the user's home folder) and the relative path is optional
/// (absent or empty = the base folder).
fn folders_route(query: &str) -> Route {
    let Some(params) = closed_query(query, &["workspace", "path"]) else {
        return Route::NotFound;
    };
    let workspace = match query_param(&params, "workspace") {
        None => None,
        Some(id) => {
            if !workspace::id_shaped(id) {
                return Route::NotFound;
            }
            Some(id.to_owned())
        }
    };
    let path = match query_param(&params, "path") {
        None => String::new(),
        Some(raw) => match files::relative_path(raw, true) {
            Some(normalized) => normalized,
            None => return Route::NotFound,
        },
    };
    Route::Folders { workspace, path }
}

/// `GET api/search?workspace=<32-hex>&q=<text>`: both parameters required and
/// closed to any other, the workspace shaped like an id this app issues and the
/// query the same bounded search text the history's search takes (control bytes
/// anywhere refused, at most [`MAX_SEARCH_CHARS`] characters, trimmed non-empty).
fn search_route(query: &str) -> Route {
    let Some(params) = closed_query(query, &["workspace", "q"]) else {
        return Route::NotFound;
    };
    let Some(workspace) = query_param(&params, "workspace") else {
        return Route::NotFound;
    };
    if !workspace::id_shaped(workspace) {
        return Route::NotFound;
    }
    let Some(raw) = query_param(&params, "q") else {
        return Route::NotFound;
    };
    let Some(query) = search_text(raw) else {
        return Route::NotFound;
    };
    Route::Search {
        workspace: workspace.to_owned(),
        query,
    }
}

fn saved_route(query: &str) -> Route {
    let workspace = match raw_param(query, "workspace") {
        Param::Absent => None,
        Param::Value(raw) => {
            let id = raw.trim().to_owned();
            if !workspace::id_shaped(&id) {
                return Route::NotFound;
            }
            Some(id)
        }
        Param::Malformed => return Route::NotFound,
    };
    let offset = match raw_param(query, "offset") {
        Param::Absent => 0,
        Param::Value(raw) => match parse_offset(&raw) {
            Some(offset) => offset,
            None => return Route::NotFound,
        },
        Param::Malformed => return Route::NotFound,
    };
    let search = match raw_param(query, "q") {
        Param::Absent => None,
        Param::Value(raw) => match search_text(&raw) {
            Some(text) => Some(text),
            None => return Route::NotFound,
        },
        Param::Malformed => return Route::NotFound,
    };
    Route::Saved {
        workspace,
        offset,
        query: search,
    }
}

/// One named query parameter as the router reads it: absent from the target,
/// one decoded value (untrimmed), or the name present in a form this router
/// refuses (repeated, over the value bound, undecodable).
enum Param {
    Absent,
    Value(String),
    Malformed,
}

/// Reads `name` from `query`, telling "the name is not there" apart from "the
/// name is there and its value was refused": only the first is "no filter". The
/// value is decoded and NEVER trimmed: what the client sent is what the shape
/// rules judge.
fn raw_param(query: &str, name: &str) -> Param {
    let mut found: Option<&str> = None;
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        if key != name {
            continue;
        }
        if found.is_some() {
            return Param::Malformed;
        }
        found = Some(value);
    }
    let Some(raw) = found else {
        return Param::Absent;
    };
    let Some(decoded) = percent_decode(raw) else {
        return Param::Malformed;
    };
    if decoded.len() > MAX_QUERY_VALUE_BYTES {
        return Param::Malformed;
    }
    Param::Value(decoded)
}

/// The page offset, or `None` for anything that is not a plain number of digits
/// inside [`MAX_SAVED_OFFSET`]: `+1`, `-1`, `1e3`, a space, a tab and an empty
/// value are all refused, never read as zero. The value arrives untrimmed, so
/// `%2050` and `%0950` are refused like the spaces they carry.
fn parse_offset(raw: &str) -> Option<usize> {
    if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let value: usize = raw.parse().ok()?;
    (value <= MAX_SAVED_OFFSET).then_some(value)
}

/// The search text this route serves, trimmed, or `None` when the raw value is
/// not one: a control byte ANYWHERE (a tab or a newline at an edge included),
/// more than [`MAX_SEARCH_CHARS`] characters, or nothing but spaces. The value
/// arrives untrimmed for the same reason the offset does: trimming first would
/// hide the control byte.
fn search_text(raw: &str) -> Option<String> {
    if raw.chars().count() > MAX_SEARCH_CHARS || raw.chars().any(char::is_control) {
        return None;
    }
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// The four action paths, spelled once: this is the whole allowlist of what a
/// request may change (S6 P2, T4; `continue` is phone-sessions S4).
fn action_route(rest: &str) -> Option<Route> {
    match rest {
        "send" => Some(Route::Send),
        "stop" => Some(Route::Stop),
        "answer" => Some(Route::Answer),
        "continue" => Some(Route::Continue),
        "new" => Some(Route::New),
        "close" => Some(Route::Close),
        "agent/stop" => Some(Route::AgentStop),
        "chat/rename" => Some(Route::ChatRename),
        "chat/delete" => Some(Route::ChatDelete),
        "workspace/create" => Some(Route::WorkspaceCreate),
        "workspace/adopt" => Some(Route::WorkspaceAdopt),
        "chat/composer" => Some(Route::ChatComposer),
        "chat/model" => Some(Route::ChatModel),
        "chat/effort" => Some(Route::ChatEffort),
        "review/mode" => Some(Route::ReviewMode),
        "review/confirm" => Some(Route::ReviewConfirm),
        "profile/refresh" => Some(Route::ProfileRefresh),
        "profile/apply" => Some(Route::ProfileApply),
        "profile/confirm" => Some(Route::ProfileConfirm),
        "queue/take" => Some(Route::QueueTake),
        "queue/drop" => Some(Route::QueueDrop),
        "diagram" => Some(Route::Diagram),
        "upload" => Some(Route::Upload),
        "upload/remove" => Some(Route::UploadRemove),
        // The safe settings actions (pwa-parity S11, T13a).
        "settings/import" => Some(Route::SettingsAction(Kind::SettingsImport)),
        "settings/theme" => Some(Route::SettingsAction(Kind::SettingsTheme)),
        "settings/font" => Some(Route::SettingsAction(Kind::SettingsFont)),
        "settings/language" => Some(Route::SettingsAction(Kind::SettingsLanguage)),
        "settings/notifications" => Some(Route::SettingsAction(Kind::SettingsNotifications)),
        "settings/terminal" => Some(Route::SettingsAction(Kind::SettingsTerminal)),
        "settings/terminal/reset" => Some(Route::SettingsAction(Kind::SettingsTerminalReset)),
        "settings/editor" => Some(Route::SettingsAction(Kind::SettingsEditor)),
        "settings/editor/reset" => Some(Route::SettingsAction(Kind::SettingsEditorReset)),
        "settings/push" => Some(Route::SettingsAction(Kind::SettingsPush)),
        "settings/push/remove" => Some(Route::SettingsAction(Kind::SettingsPushRemove)),
        "settings/push/test" => Some(Route::SettingsAction(Kind::SettingsPushTest)),
        _ => None,
    }
}

/// The query string of a request, without its `?`: the one thing the router takes
/// from the target besides the path.
fn query_of(head: &Head) -> &str {
    head.target()
        .split_once('?')
        .map(|(_path, query)| query)
        .unwrap_or_default()
}

/// The value of `name` in `query`, percent-decoded, or `None` when it is absent,
/// repeated, empty, or longer than [`MAX_QUERY_VALUE_BYTES`].
///
/// A repeated name is refused rather than picked from, for the reason
/// [`admission::unique`] refuses a repeated header: which of two ids a request
/// means is not a guess the router makes.
fn query_value(query: &str, name: &str) -> Option<String> {
    let mut found: Option<&str> = None;
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        if key != name {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(value);
    }
    let decoded = percent_decode(found?)?;
    let decoded = decoded.trim().to_owned();
    (!decoded.is_empty() && decoded.len() <= MAX_QUERY_VALUE_BYTES).then_some(decoded)
}

/// Percent-decode one query value: the encoding `encodeURIComponent` produces,
/// which is what the PWA writes. `+` stays a literal plus, because that is what
/// the same encoder leaves it as.
///
/// A malformed escape, or bytes that are not UTF-8, answer `None`: an id this side
/// cannot read is a topic that does not exist.
fn percent_decode(raw: &str) -> Option<String> {
    if !raw.contains('%') {
        return Some(raw.to_owned());
    }
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = bytes.get(index + 1..index + 3)?;
            let hex = std::str::from_utf8(hex).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// A lock that survives a poisoned mutex: a thread that died must not stop the
/// bridge from answering.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// The answer of a saved-session route: its JSON body, or the refusal that
/// stopped it (the bare 404 of an id the index does not hold, the 503 of a read
/// bound or an unarmed cell).
fn json(answer: Result<String, Refusal>) -> Response {
    match answer {
        Ok(body) => Response::json(body),
        Err(refusal) => Response::refusal(&refusal),
    }
}

/// How a subscription store error is answered: invalid input is the same 400 a
/// malformed action body is, and a failed file is a generic 503 that never
/// echoes key material or the request body.
/// The parsed input of `POST api/push/subscribe`, before validation.
struct SubscriptionInput {
    endpoint: String,
    p256dh: String,
    auth: String,
}

/// Parse one `api/push/subscribe` body strictly: unknown, missing, repeated or
/// wrongly typed fields are a 400 before any value is looked at.
fn parse_subscribe(body: &str) -> Result<SubscriptionInput, Refusal> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct KeysBody {
        p256dh: String,
        auth: String,
    }

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Body {
        endpoint: String,
        keys: KeysBody,
    }

    let parsed: Body = serde_json::from_str(body).map_err(|_error| Refusal::Body)?;
    Ok(SubscriptionInput {
        endpoint: parsed.endpoint,
        p256dh: parsed.keys.p256dh,
        auth: parsed.keys.auth,
    })
}

/// Parse one `api/push/unsubscribe` body strictly.
fn parse_unsubscribe(body: &str) -> Result<String, Refusal> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Body {
        endpoint: String,
    }

    let parsed: Body = serde_json::from_str(body).map_err(|_error| Refusal::Body)?;
    Ok(parsed.endpoint)
}

fn push_refusal(error: PushError) -> Refusal {
    match error {
        PushError::Invalid => Refusal::Body,
        PushError::Storage(_reason) => Refusal::PushUnavailable,
    }
}
