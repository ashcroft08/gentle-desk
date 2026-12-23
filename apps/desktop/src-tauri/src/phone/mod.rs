//! Phone access (phone-access S2, S3, S4): the loopback server the phone's PWA
//! talks to, the admission every request must pass first, and the live snapshots
//! its streams carry.
//!
//! The app is the server, and only while the Settings switch is on: there is no
//! service and no listening socket until [`Server::start`] is called, and `OFF` is
//! simply the absence of a [`Server`] (S2). It binds `127.0.0.1` and `[::1]` on the
//! one port of [`PORT`] and never a wildcard: the phone reaches it through
//! `tailscale serve`, which is the user's own step, so the only peers this server
//! ever sees are on this machine.
//!
//! Admission is layered, and every layer is a pure function of the parsed head
//! ([`Head`]) and of the facts read from `tailscale status --json`
//! ([`TailnetFacts`]), so each rule is tested without a socket, a CLI or a window
//! (S3). In the order [`Access::check`] applies them:
//!
//! 1. the peer must be loopback — [`peer`];
//! 2. `Host` must name a loopback name or this machine's MagicDNS name —
//!    [`Hosts`], [`host`];
//! 3. `Tailscale-User-Login` must be the tailnet owner — [`login`];
//! 4. the path must carry the 64-hex secret, compared in constant time —
//!    [`prefix_allows`], [`PrefixStore`];
//! 5. anything that is not a page load must carry same-origin evidence —
//!    [`samesite`];
//! 6. a body must be JSON and bounded by its route — [`content_type`],
//!    [`route_body_length`].
//!
//! A refusal is a [`Refusal`]: the status code and the one line of plain text the
//! client is told. No answer carries a CORS header ([`Response`]). A page load is
//! never gated on `Sec-Fetch-Site`, because L6's real top-level navigation arrived
//! as `cross-site` — the rule applies to what can change something, which must name
//! this page in `Sec-Fetch-Site` or `Origin` (L9's F3).
//!
//! Four routes ship, and every one of them is a `GET` that reads:
//!
//! - `GET /<prefix>/api/ping` — the live check the Settings switch and the PWA's
//!   shell make;
//! - `GET /<prefix>/api/inbox` — an event stream of EVERY chat the app has open;
//! - `GET /<prefix>/api/chat?id=<chat>` — an event stream of one of them,
//!   whichever chat the desktop happens to be on;
//! - `GET /<prefix>/api/agent?chat=<chat>&agent=<id>` — one agent's thread.
//!
//! And two more read the STORED sessions the app does not have open
//! (phone-sessions S1, S2, S3), each a `GET` answered in one piece:
//!
//! - `GET /<prefix>/api/saved` — the saved sessions that are not open on the
//!   computer, most recent first, each behind an opaque id; one page of
//!   `MAX_SAVED` rows from the optional `offset`, the optional `workspace`
//!   filter and the optional `q` search text (pwa-parity S3) over every stored
//!   session, with the real `total` so the phone can ask for the next page;
//! - `GET /<prefix>/api/session?id=<opaque>` — the READ-ONLY transcript of one of
//!   them, read off the request thread and never starting a child.
//!
//! Neither of the two ever carries or accepts a filesystem path: the id is
//! resolved through the app's own session index, and an id that index does not
//! hold is the same bare 404 an unknown route is ([`saved`]).
//!
//! The file browser (pwa-parity S10, T10) adds three read-only `GET` routes over
//! an opaque workspace id and relative names only - never an absolute path:
//!
//! - `GET /<prefix>/api/tree?workspace=<id>` — the workspace's bounded relative
//!   file listing through the desktop explorer's own rule;
//! - `GET /<prefix>/api/file?workspace=<id>&path=<relative>` — one bounded,
//!   read-only file (`truncated`/`binary` flagged, never refused for size);
//! - `GET /<prefix>/api/folders[?workspace=<id>&path=<relative>]` — the bounded
//!   child-folder names of the home folder or a known workspace plus a relative
//!   subpath.
//!
//! Phase 2's actions (S6 P2, T4) and the history's own (phone-sessions S4) are the
//! CLOSED allowlist of everything that can change, and each one is a `POST` that
//! maps to one intent the desktop already has ([`Action`], [`Actions`]):
//!
//! - `POST /<prefix>/api/send` — send a prompt to one open chat;
//! - `POST /<prefix>/api/stop` — stop one chat's turn;
//! - `POST /<prefix>/api/answer` — answer one chat's pending question;
//! - `POST /<prefix>/api/continue` — open one saved session as a chat on the
//!   computer, in the background, and answer the chat's id (phone-sessions S4).
//! - `POST /<prefix>/api/upload` — attach one validated PNG, JPEG or WebP image
//!   (S3; T2) or one validated PDF/txt/md/csv/json/docx/xlsx document into the
//!   app-owned folder (S4; T3) to a chat's pending attachments, the one route
//!   with `MAX_UPLOAD_BODY_BYTES`.
//! - `POST /<prefix>/api/upload/remove` — take one pending image or document
//!   back off that chat (S3, S4; T2, T3).
//! - `POST /<prefix>/api/agent/stop` — stop the running agent (helper) `agent`
//!   of the chat `chat` names (pwa-parity S1): one helper of that chat's child,
//!   the desktop helper thread bar's stop square spoken about one chat.
//! - `POST /<prefix>/api/chat/rename` — rename the open chat `chat` names to
//!   `name` (pwa-parity S2), the desktop sidebar's rename: one `session_info`
//!   entry in its session file, its title following on the next refresh;
//! - `POST /<prefix>/api/chat/delete` — delete the open chat `chat` names
//!   (pwa-parity S2), the desktop sidebar's delete: the session file is removed
//!   and the chat is closed, like the desktop's own Close chat.
//! - `POST /<prefix>/api/workspace/create` — make `<parent>/<name>` inside a
//!   known workspace (or the home folder) and add it to the app's workspaces
//!   (pwa-parity S5), answering its opaque id and label, never its path.
//! - `POST /<prefix>/api/workspace/adopt` — add an EXISTING folder, named by an
//!   opaque workspace id (or the home folder) and a relative subpath, to the
//!   app's workspaces (pwa-parity S10, T10), without opening a chat or moving
//!   the foreground; answers its opaque id and label, never a path.
//! - `POST /<prefix>/api/chat/composer` — ask one chat's child for its state,
//!   its models and their thinking levels (pwa-parity S6); the answers arrive
//!   in that chat's snapshot;
//! - `POST /<prefix>/api/chat/model` — make one model that chat's model;
//! - `POST /<prefix>/api/chat/effort` — set that chat's thinking level.
//! - `POST /<prefix>/api/review/mode` — ask one chat's child to change the
//!   receipt-driven-development switch (pwa-parity S9), the desktop Revisión
//!   tab's own action for that chat;
//! - `POST /<prefix>/api/review/confirm` — resend that chat's pending
//!   review-mode change with the token held in its panel (pwa-parity S9).
//! - `POST /<prefix>/api/profile/refresh` — ask one chat's child for its
//!   profile configuration (pwa-parity S11, T13c);
//! - `POST /<prefix>/api/profile/apply` — apply one profile to one chat with
//!   the desktop's own rules and no confirmation token;
//! - `POST /<prefix>/api/profile/confirm` — resend that chat's pending apply
//!   with the token kept Rust-side in that chat's own work.
//! - `POST /<prefix>/api/queue/take` — take one queued prompt out of a chat's
//!   queue and answer its text (pwa-parity S7);
//! - `POST /<prefix>/api/queue/drop` — drop one queued prompt of a chat.
//! - The safe settings surface (pwa-parity S11, T13a): `GET api/settings`,
//!   `GET api/settings/export`, `POST api/settings/import` and the closed
//!   `POST api/settings/...` preference, reset and phone-push actions.
//!
//! Nothing else is reachable: no generic intent, no command name in a body, and no
//! route that EDITS a profile (the closed profile routes only read, apply and
//! confirm with a Rust-held token), a credential, a terminal, the switch or the
//! prefix. The config changes only through the workspace actions (create, adopt)
//! and the safe settings actions (theme/font/language/notifications/terminal/
//! editor, import and phone push enable/remove/test), files are read-only inside
//! a known workspace, each body is bounded, strict JSON, and read inside the
//! connection's own budget; each chat action names the chat it acts on, so the
//! desktop never switches chats because the phone acted; and the answer says what
//! happened, never what was sent.
//!
//! Web Push (web-push S3, T3) adds its own closed pair of writes and one read,
//! admitted by the same pipeline and refused while the `phone_push` flag is OFF
//! (`PushStore` keeps the VAPID PKCS#8 key pair and bounded subscriptions beside
//! the secret prefix):
//!
//! - `GET /<prefix>/api/push/key` — the app's own VAPID public key;
//! - `POST /<prefix>/api/push/subscribe` — store one browser subscription;
//! - `POST /<prefix>/api/push/unsubscribe` — forget it.
//!
//! And `GET /<prefix>/<file>` serves the PWA's own shell (S5): the phone bundle is
//! a build of its own (`apps/desktop/phone`), embedded in the binary by `build.rs`
//! and answered from `assets`. A build that carries no bundle answers the one
//! placeholder page instead of failing, and neither a static file nor an API route
//! is ever reached without the whole admission of S3 passing first.
//!
//! Everything else is a bare 404, outside the secret or inside it, so no path ever
//! says which of the two was wrong — and neither does an unknown chat id.
//!
//! The three streams are S4, and their protocol is one rule set: a full snapshot
//! on connect, a full snapshot whenever the app changes (coalesced to at most four
//! a second by [`COALESCE`]), a keep-alive tick (a comment plus the named `ping`
//! event) while nothing happens ([`KEEP_ALIVE`]), and a close on anything that
//! cannot be served — a stream that
//! fell behind (`STREAM_SLOTS`), a topic that stopped existing (a chat that was
//! closed), a server that is being stopped. **A closed stream is recovered by
//! RECONNECTING, and a reconnect is a fresh snapshot**: nothing is replayed, and
//! nothing is buffered on the phone's behalf. The snapshots themselves are built
//! from the app's FULL state, off its own thread, by [`projection`] — never from
//! `ViewState`, which carries the foreground chat alone.
//!
//! The switch is [`Service`] (T1b): it opens the listeners when the Settings
//! switch goes on, closes them when it goes off, keeps the secret prefix, and
//! holds what the last read of the machine answered. [`serve`] is that read's
//! other half: `tailscale serve status --json`, which is how the section knows
//! the access is already published (L7) and never a command this app runs.

mod access;
mod action;
mod admission;
mod alias;
mod appearance;
mod assets;
mod attachments;
mod composer;
mod diagram;
mod files;
mod head;
mod hub_agent;
mod hub_client;
mod hub_events;
mod hub_proxy;
mod live;
mod prefix;
mod projection;
mod push;
mod refusal;
mod response;
mod saved;
mod search;
mod serve;
mod server;
mod service;
mod settings;
mod tailnet;
mod upload;
pub mod workspace;
mod workspaces;

pub use access::{Access, Route, MAX_QUERY_VALUE_BYTES, RE_READ};
pub use action::{
    Action, Actions, Actor, Budget, Complaint, Kind, NewAttachment, NewModel, Open, Outcome,
    UploadKind, ACTION_BURST, ACTION_REFILL, MAX_TEXT_CHARS,
};
pub use admission::{
    body_length, content_type, host, login, peer, prefix_allows, route_body_length, samesite,
    unique, Hosts,
};
pub use alias::{Aliases, MAX_REKEY_ALIASES};
pub use appearance::{chrome, theme, view_language, view_theme, watch_theme, ThemeSource};
pub use assets::{
    all, built, cache_of, get, is_hashed, mime_of, page, page_of, Embedded, INDEX, PLACEHOLDER,
    SERVICE_WORKER,
};
pub use attachments::{
    AttachmentError, Attachments, StoreOutcome, ATTACHMENTS_DIR, MAX_ATTACHMENT_FILES,
    MAX_ATTACHMENT_TOTAL,
};
pub use composer::{ComposerCatalog, ComposerIndex};
pub use diagram::{
    CliOutcome, Diagram, DiagramTheme, RenderCall, DIAGRAM_DEADLINE,
    MAX_CACHE as MAX_DIAGRAM_CACHE, MAX_IN_FLIGHT as MAX_DIAGRAMS_IN_FLIGHT,
    MAX_SOURCE_CHARS as MAX_DIAGRAM_SOURCE_CHARS, MAX_SVG_BYTES as MAX_DIAGRAM_SVG_BYTES,
};
pub use files::{folders, home, read, relative_path, resolve_in, tree, Resolved, MAX_PATH_BYTES};
pub use head::{parse_head, Head};
pub use hub_agent::{
    clear_agent_token, generate_agent_token, is_hub_path, read_agent_token, save_agent_token,
    HubAuth, HUB_AGENT_TOKEN_FILE, HUB_PATH_PREFIX,
};
pub use hub_client::{
    clear_hub_client, connect_hub_client, read_hub_client, save_hub_client, HttpHubMomentTransport,
    HubClient, HubClientError, HubMomentPost, HubMomentReporter, HubMomentTransport,
    HUB_CLIENT_FILE, HUB_CLIENT_REPORT_TIMEOUT, HUB_CLIENT_VERSION, MAX_HUB_CLIENT_FILE_BYTES,
};
pub use hub_events::{
    is_hub_events_path, HUB_EVENTS_MOMENT_PATH, HUB_EVENTS_PATH_PREFIX, HUB_MOMENT_MAX_BODY_BYTES,
    MAX_HUB_MOMENT_CHAT_TITLE_CHARS,
};
pub use hub_proxy::{
    probe_machine, validate_machine_input, verify_machine, FileHubDirectory, ForwardError,
    ForwardRequest, ForwardResponse, HubDirectory, HubForwarder, HubLookupError, HubMachineSummary,
    HubMachinesError, HubProxy, HubTarget, ReqwestForwarder, FORWARD_TIMEOUT, HUB_MACHINES_FILE,
    HUB_MACHINES_VERSION, MACHINE_RESPONSE_TOO_LARGE_BODY, MACHINE_RESPONSE_TOO_LARGE_STATUS,
    MACHINE_TIMEOUT_BODY, MACHINE_TIMEOUT_STATUS, MACHINE_UNAVAILABLE_BODY,
    MACHINE_UNAVAILABLE_STATUS, MAX_FORWARD_RESPONSE_BYTES, MAX_HUB_MACHINES,
    MAX_HUB_MACHINES_FILE_BYTES,
};
pub use live::{Build, Live, Next, Published, Stream, Topic, COALESCE, STREAM_SLOTS};
pub use prefix::{
    constant_time_eq, fresh_prefix, random_bytes, state_dir, PrefixStore, PREFIX_BYTES,
    PREFIX_FILE, PREFIX_LEN,
};
pub use projection::{snapshot, PREVIEW_CHARS, PREVIEW_SCAN, THREAD_ITEMS};
pub use push::{
    device_label, encrypt_aes128gcm, HttpTransport, Moment, MomentKind, NetworkErrorKind,
    PushAttempt, PushError, PushOutcome, PushPost, PushSender, PushStore, PushTransport,
    Subscription, SubscriptionKeys, AES128GCM_RECORD_SIZE, MAX_ENDPOINT_BYTES,
    MAX_PUSH_MESSAGE_CHARS, MAX_PUSH_TITLE_CHARS, MAX_PUSH_WORKSPACE_CHARS, MAX_SUBSCRIPTIONS,
    PUSH_CONTENT_ENCODING, PUSH_CONTENT_TYPE, PUSH_STORE_VERSION, PUSH_SUBSCRIPTIONS_FILE,
    PUSH_TTL_SECS, PUSH_URGENCY_HIGH, PUSH_URGENCY_NORMAL, PUSH_WRITE_BURST, PUSH_WRITE_REFILL,
    RATE_LIMIT_BACKOFF, VAPID_EXPIRY_SECS, VAPID_KEY_FILE, VAPID_SUBJECT,
};
pub(crate) use push::{
    dialog_kind, dialog_kinds, dialog_message, event_signal, EventMoment, FoldMoments,
};
pub use refusal::Refusal;
pub use response::{Response, API_POLICY, PLACEHOLDER_POLICY, SHELL_POLICY};
pub use saved::{
    confined, id_shaped, Files, Saved, SavedFiles, SavedIndex, SavedIndexView, SavedSession,
    ID_HEX_LEN, MAX_CACHED, MAX_IN_FLIGHT, MAX_ITEM_CHARS, READ_DEADLINE,
};
pub use search::{Search, MAX_IN_FLIGHT as MAX_SEARCHES_IN_FLIGHT, SEARCH_DEADLINE};
pub use serve::{parse_serve_status, CliServe, ServeEntry, ServeRead, ServeStatus};
pub use server::{
    Config, Limits, Server, BODY_DEADLINE, HEAD_DEADLINE, KEEP_ALIVE, MAX_BODY_BYTES,
    MAX_CONNECTIONS, MAX_HEADERS, MAX_HEAD_BYTES, MAX_NEW_BODY_BYTES, MAX_UPLOAD_BODY_BYTES, PORT,
    STREAM_POLL,
};
pub use service::{PruneSink, Service};
pub use settings::{
    accounts_of, parse_push_device_id, push_device_id, Settings, SettingsExport, SettingsRead,
};
pub use tailnet::{parse_status, CliTailnet, Tailnet, TailnetFacts, TIMEOUT};
pub use upload::MAX_ATTACHMENT_BYTES;
pub use workspace::{SEGMENT_JOIN, WORKSPACE_ID_BYTES, WORKSPACE_ID_HEX};
pub use workspaces::{KnownWorkspace, WorkspaceIndex, Workspaces};
