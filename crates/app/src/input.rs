//! What goes into `update` and what comes out of it.

use gentle_core::rpc::{RpcCommand, RpcEvent, UiAnswer};

use crate::chats::ChatId;
use crate::session_prepare::PreparedSessions;
use crate::state::SessionItem;

/// What the user asked for; the UI only ever emits these.
#[derive(Debug, Clone, PartialEq)]
pub enum Intent {
    SendPrompt(String),
    Abort,
    NewChat,
    /// Copy the raw markdown of one message.
    CopyMessage(String),
    AnswerDialog {
        id: String,
        answer: UiAnswer,
    },
    DismissNotice(u64),
    /// Reload the session list.
    RefreshSessions,
    /// Switch to a saved session and show its history.
    OpenSession(String),
    /// The user typed in the sidebar's search box.
    SetSessionQuery(String),
    /// Open the thread of the helper with this id.
    SelectHelper(String),
    /// Read one background job's bounded output tail for the foreground chat.
    ReadJobOutput(String),
    /// Stop the RUNNING helper of the foreground chat, named by the id the
    /// helpers panel drew (helper-stop S2). One helper, never the chat: its child
    /// keeps running, its other helpers are untouched, and no turn is aborted.
    /// A helper that is not running cannot be stopped and an id that names no
    /// task changes nothing - the rule `SelectHelper` already follows - so the
    /// intent answers one command for the chat's own child or nothing at all.
    StopHelper(String),
    /// Stop the RUNNING helper of ONE NAMED chat, the rule `StopHelper` follows
    /// with the chat carried in the intent instead of read from the foreground
    /// (pwa-parity S1): the phone stops an agent of the chat it is looking at,
    /// and the window never moves to that chat. One helper of that chat's child
    /// and nothing of another chat.
    StopHelperOf {
        chat: ChatId,
        helper_id: String,
    },
    /// Ask one NAMED chat's child for the composer's data (pwa-parity S6): its
    /// state, the models it offers and the thinking levels they support. The
    /// chat travels in the intent, so the window never moves to it.
    RequestComposerOf {
        chat: ChatId,
    },
    /// Make a model the NAMED chat's model (pwa-parity S6): the desktop's
    /// `SelectModel`, with the chat carried instead of read from the foreground.
    SelectModelOf {
        chat: ChatId,
        provider: String,
        model_id: String,
    },
    /// Set a NAMED chat's thinking level (pwa-parity S6): the desktop's
    /// `SelectThinkingLevel`, with the chat carried instead of read from the
    /// foreground; the level is recorded on that chat before the child answers.
    SelectThinkingLevelOf {
        chat: ChatId,
        level: String,
    },
    /// Back from a helper's thread to the helpers list.
    CloseHelper,
    /// Ask the child for the models it offers (the chip's dropdown).
    RequestModels,
    /// Make a model the session's model.
    SelectModel {
        provider: String,
        model_id: String,
    },
    /// Set the session's thinking level.
    SelectThinkingLevel {
        level: String,
    },
    /// Make a chat the foreground one. Its child is started if it has none, and
    /// no other chat is stopped.
    OpenChat(ChatId),
    /// Open a chat's child WITHOUT making it the foreground one (phone-sessions
    /// S4, L3: «Se abre en segundo plano»).
    ///
    /// This is [`Intent::OpenChat`] with the one thing the phone may not cause
    /// taken out. The child is asked for and the chat is [`ChatActivity::Opening`]
    /// until it is up, exactly as the desktop's own open does it - and the window
    /// keeps the chat it was on, with its mark, its finished-unread state and the
    /// chip's data that belongs to the child the user is looking at.
    ///
    /// It is IDEMPOTENT, and by the state rather than by the caller: a chat this
    /// app already holds with a live child answers NO command at all, so a session
    /// that is already open (on the desktop, or because a second tap arrived while
    /// the first one's child was coming up) is never started twice. A chat whose
    /// child is gone is reopened, like the desktop's own open: the session travels
    /// on the command line.
    ///
    /// [`ChatActivity::Opening`]: crate::ChatActivity::Opening
    OpenChatInBackground(ChatId),
    /// A chat that did not exist before, with an id of its own.
    OpenNewChat,
    /// Start that chat's child, if this chat never had one started (welcome-screen
    /// T4, R2): a new chat is ALLOCATED when it opens and its process starts on
    /// this ask, which the composer sends the first time its box is focused for
    /// that chat or the first key lands in it. Every later ask for a chat that was
    /// started already - Opening, working, queued, idle or ended - changes
    /// nothing: the start of one chat is one start.
    EnsureStarted(ChatId),
    /// Take one waiting prompt back into the composer (composer-queued-redesign
    /// S2): the item leaves that chat's queue, and the shell restores its
    /// attached images and references into the draft. The prompt was never in
    /// the thread, so nothing is removed from it.
    TakeQueuedPrompt {
        chat: ChatId,
        id: u32,
    },
    /// Start that chat's child again and reopen the chat, after its child died
    /// (S3). This is the action of the death notice; it works on any chat, not
    /// only the foreground one.
    RestartChat(ChatId),
    /// Close that chat: stop its child and take the chat off the open set, which
    /// is the set the Updates pane's chats-closed gate counts (0.1.14). The chat
    /// is NOT deleted: nothing on disk changes and the session list keeps its
    /// row, so the row opens the chat again (through `OpenChat`, which starts a
    /// fresh child through `--session`). A chat that is running a turn is
    /// refused with the delete flow's own rule and words: the child is mid-turn
    /// and stopping it is the user's (S4).
    CloseChat(ChatId),
    /// Send a prompt to the chat the caller NAMES, not to the foreground one
    /// (phone-access T4, S6 P2). This is the intent the phone's composer uses,
    /// and the reason it exists: the desktop's own [`Intent::SendPrompt`] acts on
    /// whatever chat is on screen, and the phone may never move that (T4). The
    /// behaviour is the same one, through the same code - one turn at a time, the
    /// `S7` queue over the working cap, the user message in that chat's thread -
    /// so a prompt from the phone is a prompt from the desktop, spoken about
    /// another chat.
    ///
    /// A chat the app does not hold, whose child is gone, or that already holds
    /// a queued prompt takes nothing: the reducer answers no command and
    /// changes nothing. A chat that is running a turn queues the prompt for its
    /// own turn end (S3), exactly as the desktop composer does.
    SendPromptTo {
        chat: ChatId,
        text: String,
    },
    /// Stop the turn of the chat the caller NAMES (phone-access T4, S6 P2): the
    /// phone's Stop, and the reason it is not [`Intent::Abort`].
    ///
    /// What it does is the desktop's Stop, for that chat: a queued prompt is
    /// cancelled (and a chat that only waited for a slot sends nothing), a chat
    /// that is running a turn is sent the `Abort` (S3: cancelling any queued
    /// follow-up too), and a chat that is doing neither answers no command at
    /// all - a stop with nothing to stop is a no-op and never an error.
    AbortChat(ChatId),
    /// Answer the pending dialog of the chat the caller NAMES (phone-access T4,
    /// S6 P2), by the id the app gave that dialog.
    ///
    /// [`Intent::AnswerDialog`] answers the FOREGROUND chat's dialog, which is
    /// what the window draws; the phone answers a question of whichever chat it
    /// named, so the same reducer rule is spoken about that chat: only a dialog
    /// that chat is really waiting on is answered and dropped, and an id it never
    /// raised - or one already answered - reaches nothing. Which of the dialogs
    /// and which answer shape a dialog takes is the caller's own check, because
    /// the reducer's rule is the id's.
    AnswerDialogOf {
        chat: ChatId,
        id: String,
        answer: UiAnswer,
    },
    /// Close EVERY open chat at once (close-chats T1, S2, S3): each one goes
    /// through exactly what [`Intent::CloseChat`] does for that chat - the stop
    /// command, the removal from the open set, the closed set that keeps it
    /// closed and the foreground fallback. A chat that is working is SKIPPED
    /// silently: `CloseChat` refuses it (stopping a turn is the user's), and
    /// this action keeps that guard instead of bypassing it, with no per-chat
    /// notice. Nothing on disk changes, exactly as for one close.
    CloseAllChats,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Intent(Intent),
    Rpc(RpcEvent),
    /// An RPC event with the wall-clock time (epoch ms) it arrived at. The shell
    /// supplies it so `update` stays pure; only helper bookkeeping uses it.
    RpcAt(RpcEvent, u64),
    /// The shell finished listing sessions. Same behaviour as
    /// `SessionsPrepared(prepare_sessions(items))`, folding included.
    SessionsLoaded(Vec<SessionItem>),
    /// The shell listed the sessions and built their search data off the UI
    /// thread, so `update` does not fold anything.
    SessionsPrepared(PreparedSessions),
    /// The first full pass is still running: the same prepared list as
    /// `SessionsPrepared`, read so far, plus how far the pass got. Ignored once
    /// the final list has arrived.
    SessionsProgress {
        prepared: PreparedSessions,
        done: usize,
        total: usize,
    },
    /// One decoded event of one chat's child, tagged with the chat it came from.
    /// A chat the app has not heard of yet is created empty. The same event of
    /// another chat is another input, and the two never touch each other.
    ChatEvent {
        chat: ChatId,
        event: RpcEvent,
    },
    /// [`Input::ChatEvent`] with the wall-clock time (epoch ms) the event
    /// arrived at, so a helper that stops being reported in a background chat is
    /// stamped with when it ended. Otherwise identical.
    ChatEventAt {
        chat: ChatId,
        event: RpcEvent,
        now_ms: u64,
    },
    /// A command for one chat's child did not reach it (it could not be started,
    /// or its stdin was gone). A notice for that chat, never fatal for the whole
    /// window: the other chats keep their children.
    ChatFailed {
        chat: ChatId,
        message: String,
    },
    /// A new chat's child reported the session file it opened: the chat is the
    /// stored chat from now on.
    ChatRekeyed {
        from: ChatId,
        to: ChatId,
    },
    /// The window's working cap (S7), passed at boot from the host's
    /// `Limits::max_working`. The app enforces it: a prompt over the cap is
    /// queued, not refused. `0` means no cap is enforced.
    SetWorkingCap(usize),
    /// One chat's child is gone. `expected` is true when the host stopped it on
    /// purpose (idle reap, cap victim, close, shutdown): the chat is just idle
    /// and reopens silently. An unexpected close of any chat, foreground or
    /// background, ends that chat and leaves one notice naming it (S3).
    ChatClosed {
        chat: ChatId,
        expected: bool,
    },
    /// One non-empty line the chat's child printed on stderr. The app keeps the
    /// last few per chat in a bounded ring, so a death notice (S3) can say why
    /// the child died instead of only saying it died. Never a notice by itself,
    /// and never unbounded: at most three lines, each cut at 200 characters.
    ChatStderr {
        chat: ChatId,
        line: String,
    },
    /// The chat's child is up, freshly started or already live. The UI confirms
    /// an already-live chat (`Existing`) or a discarded start the moment the
    /// host answers; for a fresh child (`Started`) the host's answer only says
    /// the process was created — milliseconds —, not that the chat is
    /// answerable (that takes ~seconds), so it sends this input instead only as
    /// a 20 s safety net for a child that started but never speaks. Otherwise
    /// [`ChatActivity::Opening`] ends with the chat's own first event. A start
    /// that fails goes through [`Input::ChatFailed`], which ends the phase the
    /// same way.
    ChatOpened {
        chat: ChatId,
    },
    /// One helper of that chat was STOPPED at the user's ask: its child accepted
    /// the desktop channel's `cancel_subagent` (helper-stop S2). That helper reads
    /// `Cancelled` - the `Ended` mark both windows draw - from now on, while the
    /// chat keeps running and its other helpers are untouched. A stop that did
    /// not happen sends nothing at all: no child, an inactive channel, a timeout
    /// or a refusal is silent degradation, never a notice (S7).
    HelperStopped {
        chat: ChatId,
        helper_id: String,
    },
}

/// A side effect for the shell to run.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Send(RpcCommand),
    CopyToClipboard(String),
    /// Refresh the session index and report back with `Input::SessionsLoaded`.
    RefreshSessions,
}

/// Everything one [`Input`] asks the shell to do.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Effects {
    /// The effects of the single chat the one-child shell ran.
    pub commands: Vec<Command>,
    /// The effects on one chat's child, for a shell that runs one per chat.
    pub chat_commands: Vec<ChatCommand>,
}

/// A side effect on one chat's child.
///
/// Separate from [`Command`] because that one belongs to the single child the
/// one-child shell ran. A shell that owns one child per chat runs these through
/// [`update_chats`](crate::update_chats); the single child keeps taking
/// [`Command::Send`], so nothing of the old shell changes.
#[derive(Debug, Clone, PartialEq)]
pub enum ChatCommand {
    /// Start that chat's child, or focus it when it is already up.
    OpenProcess { chat: ChatId },
    /// Start that chat's child, or leave it running, WITHOUT making it the chat
    /// the user is on (phone-sessions S4, L3): the phone's `continue`, and the
    /// reason it is not [`ChatCommand::OpenProcess`].
    ///
    /// Everything the open itself does is the desktop's - the child is started
    /// through its session, a dead one is reopened, and the chat says it is
    /// `Opening` - but the host's foreground mark does not move, so the chat the
    /// window is on keeps the protection the reap rules read. The chat opened
    /// this way is a chat nobody is watching: the next open may reap it once it
    /// is idle, exactly as it reaps any other background child.
    OpenProcessBackground { chat: ChatId },
    /// Route one RPC command to that chat's child and no other.
    Send { chat: ChatId, rpc: RpcCommand },
    /// Stop that chat's child and forget it in the host (0.1.14). The chat's
    /// session file is untouched: this is the child going away, not the chat. A
    /// chat with no child (never opened, already gone) is simply closed, so the
    /// command is safe to run twice.
    CloseProcess { chat: ChatId },
    /// Ask that chat's OWN child to cancel one delegated helper (helper-stop
    /// S2, S6): the request travels the desktop channel as `cancel_subagent`, so
    /// it can only ever reach the chat that named the helper, and the chat itself
    /// keeps running. A stop that cannot be made is silent: the helper keeps the
    /// mark it had and nothing is said (S7).
    StopHelper { chat: ChatId, helper_id: String },
    /// Read that chat's OWN profile configuration (profiles-editor T2b, S9):
    /// the profiles, their fallback chains and the pin, over the desktop channel
    /// into this chat's child and no other. The editor lives inside the chat and
    /// the pin belongs to the chat's worktree, so the child that answers is the
    /// chat's own; nothing here is global. A read that cannot be made changes
    /// nothing: the pane keeps what it drew (S6).
    ReadChatProfile { chat: ChatId },
    /// Save the orchestration mode of ONE profile, over that chat's own child
    /// (profiles-editor T3-mode, S2, S3): `profiles.json`'s
    /// `workflow.<profile>.orchestratorMode`, which every chat using that
    /// profile reads. The write is the WHOLE profiles document as this chat's
    /// child read it, with only that one entry changed, preconditioned on the
    /// read's own `writeRevision` (`set_config`), and it is followed by the same
    /// read `ReadChatProfile` makes so the tab draws the store's truth.
    ///
    /// The profile name is the store's own key, and the mode is the value the
    /// store spells (`organic`, `full-delegation`): nothing here interprets
    /// either.
    SetChatProfileMode {
        chat: ChatId,
        profile: String,
        mode: gentle_core::rpc::config_store::OrchestratorMode,
    },
    /// Save the controlled-engineering switch of ONE profile, over that chat's
    /// own child (profile-controlled T1, S1):
    /// `profiles.json`'s `workflow.<profile>.controlledEngineering`. The write is
    /// the WHOLE profiles document as this chat's child read it, preserving the
    /// sibling `orchestratorMode`, preconditioned on the read's own
    /// `writeRevision` (`set_config`), and followed by the same read
    /// `ReadChatProfile` makes so the tab draws the store's truth.
    SetChatProfileControlledEngineering {
        chat: ChatId,
        profile: String,
        controlled_engineering: bool,
    },
    /// Apply one saved profile over that chat's own child (profiles-editor T3b,
    /// S4, S8, S9): the terminal's other two outcomes, which a save alone never
    /// reaches.
    ///
    /// `mode: session` is **Use in this chat**: the profile binds to this chat's
    /// own child and to no other, so the other open chats keep the routing they
    /// started with. `mode: default` is **Make default**: the channel's own apply
    /// writes the store's `active` and claims the global routing for new
    /// sessions, and it is the only mode that answers `confirmation_required` -
    /// the screen's own dialog, which the human must see before anything is
    /// written (L30 ruling 1 and 2).
    ///
    /// `confirmation` is the token of the dialog that was SHOWN, and it is only
    /// ever the one this app received: a first apply carries none, and the answer
    /// is what asks. A token is bound to what it was issued for, so anything else
    /// the child answers with re-asks and never writes.
    ApplyChatProfile {
        chat: ChatId,
        profile: String,
        mode: gentle_core::rpc::profile_apply::ApplyMode,
        confirmation: Option<gentle_core::rpc::profile_apply::ConfirmationToken>,
    },
    /// Save ONE fallback chain of ONE profile, over that chat's own child
    /// (profiles-editor T5, S2, S3, L30-3): `profile-fallbacks.json`'s
    /// `profiles.<profile>.<agent>`, where the agent key is an agent's name or the
    /// profile-wide `*`, edited the way the terminal edits it.
    ///
    /// The write is the WHOLE `profile_fallbacks` document as this chat's child
    /// read it, with only that one chain replaced, preconditioned on that store's
    /// own `writeRevision` (`set_config`), and it is followed by the same read
    /// `ReadChatProfile` makes so the tab draws the store's truth. The chain is
    /// checked here against the owner's own rules (at most eight steps, a model
    /// per step, no model twice, never empty) before anything is sent.
    SetChatProfileChain {
        chat: ChatId,
        profile: String,
        /// The store's own chain key: an agent's name, or `*`.
        agent: String,
        /// The chain as the user built it, in order.
        steps: Vec<gentle_core::rpc::config_store::FallbackStep>,
    },
    /// Save ONE agent row of ONE profile's `profiles` entry, over that chat's own
    /// child (profiles-editor T4, S2, S3, S4): the row's model and its effort,
    /// which is what the terminal edits in a profile's agent table.
    ///
    /// The write is the WHOLE `profiles` document as this chat's child read it,
    /// with only `profiles.<profile>.<agent>`'s `model` and `thinking` set,
    /// preconditioned on that store's own `writeRevision` (`set_config`), and it
    /// is followed by the same read `ReadChatProfile` makes so the tab draws the
    /// store's truth. `None` in either cell CLEARS that member, and the pair is
    /// the row's WHOLE route: `tier` and every member this editor does not name
    /// survive untouched.
    ///
    /// It STORES the definition and applies nothing (S4): no chat's routing moves
    /// and no `apply_profile` is ever built from it.
    SetChatProfileAgent {
        chat: ChatId,
        profile: String,
        /// The store's own agent key, which must already have a row.
        agent: String,
        model: Option<String>,
        thinking: Option<String>,
    },
    /// CREATE one profile in the `profiles` store, over that chat's own child
    /// (profile-management T1, S1, S4, L5(a)): a new key under `profiles`,
    /// holding one empty routing object per agent key of the profile this chat
    /// uses, with the rest of the document byte-identical.
    ///
    /// The write is the WHOLE `profiles` document as this chat's child read it,
    /// preconditioned on that store's own `writeRevision` (`set_config`), and it is
    /// followed by the same read `ReadChatProfile` makes so the tab draws the
    /// store's truth. The name is checked here against the store's own rule - the
    /// pattern, the three reserved names, and a name the document already records -
    /// before anything is sent.
    ///
    /// It STORES the definition and applies nothing (S1, S8): no chat's routing
    /// moves and no agent key is invented (S2).
    SetChatProfileNew {
        chat: ChatId,
        /// The name the user typed, as they typed it.
        name: String,
        /// The profile this chat USES, whose agent keys the new profile is born
        /// with, or `None` when it uses none. Only the NAME travels: the keys are
        /// read from the `profiles` document the write already asks, so a page can
        /// never hand the store an agent key it does not record, and no model,
        /// thinking or tier is copied of them.
        source: Option<String>,
    },
    /// ADD one fallback chain to one profile's `profile_fallbacks` entry, over
    /// that chat's own child (profile-management T2, S3, S4): `*` or an agent key
    /// the profile RECORDS, and the chain's steps.
    ///
    /// The write is the WHOLE `profile_fallbacks` document as this chat's child
    /// read it, with only `profiles.<profile>.<key>` added, preconditioned on that
    /// store's own `writeRevision` (`set_config`), and it is followed by the same
    /// read `ReadChatProfile` makes so the tab draws the store's truth. The key is
    /// `*` or an agent the `profiles` store records (read here, so a chain never
    /// follows an agent that does not exist), it holds no chain yet, and the steps
    /// are the owner's own rules: 1..=8 steps, each naming a model, no model twice.
    ///
    /// It STORES the definition and applies nothing (S8): no chat's routing moves
    /// and no `apply_profile` is ever built from it. A chain that already exists is
    /// the editor's ([`Self::SetChatProfileChain`]), never a create's.
    SetChatProfileNewChain {
        chat: ChatId,
        profile: String,
        /// `*` (the profile-wide chain) or an agent key the profile records.
        key: String,
        steps: Vec<gentle_core::rpc::config_store::FallbackStep>,
    },
    /// RENAME one profile in the `profiles` store, over that chat's own child
    /// (profile-management T3, S5): the profile under the new name, the old key
    /// removed, its `workflow` entry moved and an `active` that named it
    /// rewritten - then its chains in `profile_fallbacks`, then the pin layer that
    /// named it.
    ///
    /// The three writes go in that order because `set_config` maintains none of
    /// those neighbours (L2): an `active` left naming a removed profile is
    /// `invalid_data` for the whole document, and the chains and the pin live in
    /// other stores. Each carries its own store's `writeRevision`, and a failure
    /// stops the action there with the reason, followed by the same read
    /// `ReadChatProfile` makes. The name is checked here against the store's own
    /// rule - the old name is not "taken" by itself - before anything is sent.
    ///
    /// It STORES the definition and applies nothing (S8): no chat's routing moves.
    SetChatProfileRename {
        chat: ChatId,
        /// The name the store records now.
        from: String,
        /// The name it should record instead.
        to: String,
    },
    /// DUPLICATE one profile under a new name, over that chat's own child
    /// (profile-management T3, S5): ONE `profiles` write adding a copy of the
    /// source's routing object, verbatim.
    ///
    /// No chain and no `workflow` entry is copied - they are other members and
    /// another store - and nothing is applied (S8). The new name is checked with
    /// the same rule a create uses, so a duplicate can neither fail with
    /// `invalid_data` nor replace a profile that exists.
    SetChatProfileDuplicate {
        chat: ChatId,
        /// The profile whose routing object is copied.
        source: String,
        /// The name the copy is written under.
        name: String,
    },
    /// DELETE one profile, over that chat's own child (profile-management T3, S5,
    /// L11 b): the profile and its `workflow` entry removed from the `profiles`
    /// document, with `active` set to `default` in that SAME write when the
    /// deleted profile was the default - the store refuses a document whose
    /// default names a profile it does not have; then its chains removed from
    /// `profile_fallbacks`; then the pin layer that named it cleared.
    ///
    /// A delete of the ONLY profile, and of the default without a chosen
    /// replacement, is refused here before a request exists. It applies nothing
    /// (S8).
    SetChatProfileDelete {
        chat: ChatId,
        /// The profile to remove.
        profile: String,
        /// The profile that becomes the default when the removed one WAS the
        /// default, and `None` otherwise.
        default: Option<String>,
    },
    /// Write ONE pin layer of that chat's WORKTREE, over that chat's own child
    /// (profiles-editor T6, S2, S3): `{source, profile}` for the `pins` store,
    /// where `profile: None` clears that layer and the other layer's file is
    /// untouched by construction.
    ///
    /// The pin belongs to a folder, not to a profile: the layer is `local`
    /// (clone-wide, Git common dir) or `repo` (per worktree), and the write is
    /// preconditioned on THAT layer's own `writeRevision` - `pins` has one file
    /// per layer, so the other layer's token would conflict for ever. A chat
    /// with no resolvable worktree offers no layer to write and nothing is sent.
    /// It is followed by the same read `ReadChatProfile` makes, so the tab draws
    /// the store's truth.
    SetChatProfilePin {
        chat: ChatId,
        source: gentle_core::rpc::config_store::PinSource,
        /// A profile name the store defines, or `None` to clear the layer.
        profile: Option<String>,
    },
    /// Read, or ask to change, the SESSION permission mode of that chat, over
    /// that chat's own child (composer-dock T3b, L7): `get_permission_mode`
    /// reads it and `set_permission_mode { mode }` asks for a change.
    ///
    /// `change: None` is a READ, which writes nothing; `Some(mode)` is a WRITE
    /// of this session's mode only - the saved default travels as no request at
    /// all, because `persist` is never sent (L7). The mode is the session's and
    /// never a chat's alone: it is the mode of the child that answers, so it
    /// goes to that chat's own child and no other.
    SessionMode {
        chat: ChatId,
        change: Option<gentle_core::rpc::permission::SessionMode>,
    },
    /// Tell the host whether that chat is running a turn. The reducer owns the
    /// mark (it is the one that reads `agent_start` / `agent_end`), so this is
    /// how the host's protection rules learn it: a working chat is never the
    /// victim chosen to make room at the live cap and is never reaped as idle.
    SetWorking { chat: ChatId, working: bool },
}

impl ChatCommand {
    /// The chat this command is for.
    pub fn chat(&self) -> &ChatId {
        match self {
            Self::OpenProcess { chat }
            | Self::OpenProcessBackground { chat }
            | Self::Send { chat, .. }
            | Self::CloseProcess { chat } => chat,
            Self::StopHelper { chat, .. } => chat,
            Self::ReadChatProfile { chat } => chat,
            Self::SetChatProfileMode { chat, .. } => chat,
            Self::SetChatProfileControlledEngineering { chat, .. } => chat,
            Self::ApplyChatProfile { chat, .. } => chat,
            Self::SetChatProfileChain { chat, .. } => chat,
            Self::SetChatProfileAgent { chat, .. } => chat,
            Self::SetChatProfileNew { chat, .. } => chat,
            Self::SetChatProfileNewChain { chat, .. } => chat,
            Self::SetChatProfileRename { chat, .. } => chat,
            Self::SetChatProfileDuplicate { chat, .. } => chat,
            Self::SetChatProfileDelete { chat, .. } => chat,
            Self::SetChatProfilePin { chat, .. } => chat,
            Self::SessionMode { chat, .. } => chat,
            Self::SetWorking { chat, .. } => chat,
        }
    }
}
