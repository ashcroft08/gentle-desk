//! The Profile tab's view of ONE chat (profiles-editor T2b-2, L8, L9, L11).
//!
//! Two halves, and neither is the reducer's:
//!
//! - what the chat's OWN child answered, through the three reads a helper stop
//!   already makes over that chat's client ([`ChatConfigRead`]): the profiles,
//!   their fallback chains, and the pin of this chat's own worktree;
//! - which profile this chat BOUND, which no channel read exposes (L8). It comes
//!   from the chat's own session file, read through the [`FileRead`] seam, and the
//!   view says so ([`ChatProfileView::bound_from_session_file`]) because it is the
//!   approximation the maintainer accepted in L9: gentle-pi's branch replay and
//!   corroboration are not reimplemented here.
//!
//! The view is SHELL-owned, next to the auth and usage slices: `crates/app`
//! depends only on gentle-core while `gentle-runtime` depends on `gentle-app`, so
//! the reducer could not name the session-file reader even if typed profile data
//! belonged in `Input` (L11-1). It is the ONLY profile view the shell holds now
//! that Settings > Profiles is gone (profiles-editor T2d).
//!
//! A read that reached NO store changes nothing: the previous view stays and no
//! slice is pushed (L11-4). That is helper-stop's rule (`NotStopped` folds
//! nothing) and the one `get_session_stats` already follows, so a chat whose
//! child stopped answering leaves the tab exactly as it was drawn.
//!
//! Two guards keep the session-file half honest (T2b-3): the file is only read
//! when the chat's own id names a path inside this run's sessions store, by the
//! path's SPELLING (the seam is fake-able, so the filesystem is never asked);
//! and a read whose chat closed while it was in flight installs nothing, so a
//! late answer cannot bring back the view the close dropped.

use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

use gentle_app::{ChatCommand, ChatId};
use gentle_core::i18n::Language;
use gentle_core::rpc::config_store::{
    FallbacksDocument, OrchestratorMode, PinLayer, PinSource, PinsValue, ProfileWorkflow,
    ProfilesDocument, SetConfigOutcome,
};
use gentle_core::rpc::profile_apply::ApplyProfileOutcome;
use gentle_core::rpc::NoAnswer;
use gentle_runtime::chat_runtime::{
    AgentWriteResult, ChainWriteResult, ChatConfigRead, ChatProfileApply, ManageStep,
    ManageWriteResult, ModeWriteResult, NewChainWriteResult, NewProfileWriteResult, PinSlot,
    PinWriteResult, PinsRead, StoreRead,
};
use gentle_runtime::session_profile::last_session_profile;

use super::{lock, AppStateHolder};
use crate::contract::{
    ApplyModeView, ChatProfileAgentView, ChatProfileApplyAnswerView,
    ChatProfileApplyConfirmationView, ChatProfileApplyNoticeView, ChatProfileAvailabilityView,
    ChatProfileChainView, ChatProfileDefinitionView, ChatProfileManageActionView,
    ChatProfileManageNoticeView, ChatProfileManageStepView, ChatProfilePinLayerView,
    ChatProfilePinMarkView, ChatProfilePinStatusView, ChatProfilePinsView, ChatProfileStepView,
    ChatProfileStoresView, ChatProfileView, OrchestratorModeView, ViewState,
};
use crate::settings::FileRead;

/// [`ChatProfileView`] for `chat`, from what its child answered and from the text
/// of its own session file.
///
/// `session` is the session file's text: `None` for a chat that has no file (a
/// fresh `new-N` chat) and for one whose file could not be read, which both mean
/// the chat uses the default - never an error, and never a guess.
pub fn compose(chat: &ChatId, read: &ChatConfigRead, session: Option<&str>) -> ChatProfileView {
    // The last entry of the profile family is what the chat bound (L9): the
    // reader already reads an absent, cleared or unusable one as no binding.
    let bound = session.and_then(last_session_profile);
    let profiles = content(&read.profiles);
    let fallbacks = content(&read.fallbacks);
    let pins = content(&read.pins);
    ChatProfileView {
        chat_id: chat.as_str().to_owned(),
        bound: bound.as_ref().map(|bind| bind.name.clone()),
        bound_from_session_file: bound.is_some(),
        bound_origin: bound.as_ref().map(|bind| bind.origin.as_str().to_owned()),
        default_profile: profiles.and_then(|document| document.active.clone()),
        profiles: definitions(profiles, fallbacks),
        pins: pins.map(pins_view),
        stores: ChatProfileStoresView {
            profiles: availability(&read.profiles),
            fallbacks: availability(&read.fallbacks),
            pins: availability(&read.pins),
        },
        // The save, apply and chain states are the SHELL's, not the read's:
        // `chat_profile` overlays them from `profile_work` every time the slice
        // is built (T3-mode, T3b, T5).
        saving: false,
        save_failed: false,
        controlled_failed: false,
        applying: false,
        apply_notice: None,
        apply_answer: None,
        apply_confirmation: None,
        chain_failed: false,
        agents_failed: false,
        new_profile_failed: false,
        new_chain_failed: false,
        pin_failed: false,
        // The manage line is the shell's, overlaid from `profile_work` like the
        // other save states.
        manage_notice: None,
    }
}

/// One chat's profile work state (profiles-editor T3-mode, T5, L18): whether a
/// READ of that chat's configuration is in flight, whether a SAVE is (the mode
/// switch and the chain editor are drawn disabled while it is), and whether the
/// last save failed and wrote nothing - one notice for the mode and one for the
/// chains, because they are different controls that say different things.
///
/// At most one of each is in flight per chat, and a second ask while one is in
/// flight is DROPPED rather than queued ([`AppStateHolder::begin_chat_command`]):
/// a web bug that asked in a loop must never again queue thousands of
/// `chat-command` threads against one child (L18: 4,570 asks in 25 s, ~4,300 OS
/// threads alive, 22 s per read). Shell-owned, and dropped with the chat.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct ProfileWork {
    pub(super) reading: bool,
    pub(super) saving: bool,
    pub(super) failed: bool,
    /// The controlled-engineering switch's own failed notice: parallel to
    /// `failed` so one control's failure never lights the other's line.
    pub(super) controlled_failed: bool,
    /// An APPLY of one of this chat's profiles is in flight (profiles-editor
    /// T3b): both buttons are drawn disabled while it is, and a second ask is
    /// dropped rather than queued - the same rule the read and the save keep.
    pub(super) applying: bool,
    /// The one short line the last apply that wrote nothing left, `None` when it
    /// worked and when nothing failed.
    pub(super) notice: Option<ChatProfileApplyNoticeView>,
    /// The child's own answer to the last apply that RAN (`applied` or
    /// `not_applied`), verbatim: a profile whose routing already matched answers
    /// `applied` with no dialog at all, so this is the only thing that tells the
    /// user the click happened (T3b, L32).
    pub(super) answer: Option<ChatProfileApplyAnswerView>,
    /// The child's own dialog while it is waiting for the human, verbatim: the
    /// shell keeps it so every later slice carries the same text and the same
    /// token (L30 ruling 2).
    pub(super) confirmation: Option<ChatProfileApplyConfirmationView>,
    /// The chain editor's own notice: the parallel slot to `failed`, so a chain
    /// write that did not happen never lights the mode switch's line (T5).
    pub(super) chain_failed: bool,
    /// The agent editor's own notice: the parallel slot for a row that could not
    /// be saved, so it never lights the mode switch's or a chain's line (T4).
    pub(super) agents_failed: bool,
    /// The CREATE's own notice: the parallel slot for a profile that could not be
    /// created, so it never lights the mode switch's, a chain's, a row's or the
    /// pin's line (profile-management T1).
    pub(super) new_profile_failed: bool,
    /// The new-chain dialog's own notice: a second parallel slot, so a chain that
    /// could not be ADDED never lights the editor's line for a chain that could
    /// not be saved (profile-management T2).
    pub(super) new_chain_failed: bool,
    /// The pin editor's own notice: the third parallel slot, so a pin write that
    /// did not happen never lights the mode switch's or a chain's line (T6).
    pub(super) pin_failed: bool,
    /// The one line a RENAME, a DUPLICATE or a DELETE that did not finish leaves
    /// (profile-management T3, S9): the action and the first of its writes that
    /// did not happen. The parallel slot of the ones above, so a failed delete
    /// never lights a line about a chain or a pin.
    pub(super) manage_notice: Option<ChatProfileManageNoticeView>,
    /// A session-mode read or change of this chat is in flight (composer-dock
    /// T3b, L7): one at a time per chat, and a second ask is dropped rather than
    /// queued. Independent of the profile slots, because the mode is another
    /// child's other answer.
    pub(super) session_mode: bool,
}

/// Which per-chat work a command does, and so which of its chat's slots it takes
/// (profiles-editor L18).
///
/// The Profile tab's commands hold theirs, and so does the session permission
/// mode (composer-dock T3b): every other per-chat command runs as often as it is
/// asked for. The mode switch and the chain editor SHARE the save slot
/// (profiles-editor T5): one write per chat in flight, whichever control started
/// it, so a mode save can never race a chain save of the same profile. The
/// session mode has its own slot, because it is a different child's answer and
/// the two never wait for each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatWork {
    Read,
    Save,
    Apply,
    SessionMode,
}

impl ChatWork {
    /// The slot `command` takes, `None` for a command that takes none.
    pub(crate) fn of(command: &ChatCommand) -> Option<Self> {
        match command {
            ChatCommand::ReadChatProfile { .. } => Some(Self::Read),
            ChatCommand::SetChatProfileMode { .. }
            | ChatCommand::SetChatProfileControlledEngineering { .. }
            | ChatCommand::SetChatProfileChain { .. }
            | ChatCommand::SetChatProfileAgent { .. }
            | ChatCommand::SetChatProfileNew { .. }
            | ChatCommand::SetChatProfileNewChain { .. }
            | ChatCommand::SetChatProfileRename { .. }
            | ChatCommand::SetChatProfileDuplicate { .. }
            | ChatCommand::SetChatProfileDelete { .. }
            | ChatCommand::SetChatProfilePin { .. } => Some(Self::Save),
            ChatCommand::ApplyChatProfile { .. } => Some(Self::Apply),
            // One session-mode command per chat, read or write: a read and a
            // change of one chat's mode never overlap.
            ChatCommand::SessionMode { .. } => Some(Self::SessionMode),
            _ => None,
        }
    }
}

/// The session-file seam of this run: the reader the Settings panes share and
/// the sessions store a chat's own path must stay inside (T2b-3).
#[derive(Clone)]
pub(super) struct SessionFiles {
    pub(super) files: FileRead,
    pub(super) store: PathBuf,
}

/// [`compose`], with the chat's own session file read through `files` - the seam
/// the Settings panes read through - from the sessions store this run owns:
/// `session` is that reader and that store together, `None` for a run that
/// resolved no store (nothing can be proven a session file, so nothing is read).
///
/// A chat with no session file yet asks nothing: no file could have bound a
/// profile. A file that cannot be read is no session file, so the chat uses the
/// default.
pub fn view(
    chat: &ChatId,
    read: &ChatConfigRead,
    session: Option<(&FileRead, &Path)>,
    language: Language,
) -> ChatProfileView {
    let session = session_text(chat, session, language);
    compose(chat, read, session.as_deref())
}

/// The text of `chat`'s own session file, or `None` for a chat that has none,
/// one whose id names no path or a path outside this run's sessions store, and
/// one this run cannot read.
fn session_text(
    chat: &ChatId,
    session: Option<(&FileRead, &Path)>,
    language: Language,
) -> Option<String> {
    let path = chat.session_path()?;
    let (files, store) = session?;
    let path = Path::new(path);
    // The id may be any string the web sent (`chat_for`'s own fallback turns
    // one into a session path), so the read is confined to the store before the
    // seam is reached (review R1-chat-for-path-fallback).
    if !session_file(store, path) {
        return None;
    }
    match files(path, language) {
        Ok(text) => text,
        // A file that is there and could not be read is the default, never an
        // error (L9); the line is for an operator, not for the pane (review
        // R4-unreadable-session-silent).
        Err(error) => {
            eprintln!(
                "chat profile: session file could not be read: {}: {error}",
                path.display()
            );
            None
        }
    }
}

/// Whether `path` may be a session file of `store`, by SPELLING alone: inside
/// the store, ending in `.jsonl` (the extension the session list itself matches
/// exactly), and with no `..` component anywhere in it.
///
/// The filesystem is never asked: the reader is a seam a test fakes, and a
/// lexical check is the rule the session index already applies to what it
/// enumerates (`gentle_backend::session_index::paths`).
fn session_file(store: &Path, path: &Path) -> bool {
    // Before anything else: `<store>/../elsewhere.jsonl` still STARTS with the
    // store, so the climb has to be refused on its own.
    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return false;
    }
    if path.extension() != Some(OsStr::new("jsonl")) {
        return false;
    }
    path.starts_with(store)
}

/// One store's content, or `None` when it was not read.
fn content<T>(store: &StoreRead<T>) -> Option<&T> {
    match store {
        StoreRead::Read(value) => Some(value),
        StoreRead::Unread(_) | StoreRead::Skipped => None,
    }
}

/// How one store answered, as the page draws it.
fn availability<T>(store: &StoreRead<T>) -> ChatProfileAvailabilityView {
    match store {
        StoreRead::Read(_) => ChatProfileAvailabilityView::Read,
        StoreRead::Unread(_) => ChatProfileAvailabilityView::Unavailable,
        StoreRead::Skipped => ChatProfileAvailabilityView::Skipped,
    }
}

/// Whether the read reached even one store: the rule that decides whether it may
/// replace what the tab drew (L11-4).
fn reached_a_store(read: &ChatConfigRead) -> bool {
    content(&read.profiles).is_some()
        || content(&read.fallbacks).is_some()
        || content(&read.pins).is_some()
}

/// Every profile the store defines, each with the chains the fallbacks store
/// records for it.
fn definitions(
    profiles: Option<&ProfilesDocument>,
    fallbacks: Option<&FallbacksDocument>,
) -> Vec<ChatProfileDefinitionView> {
    let Some(profiles) = profiles else {
        return Vec::new();
    };
    profiles
        .profiles
        .iter()
        .map(|(name, agents)| ChatProfileDefinitionView {
            name: name.clone(),
            agents: agents
                .iter()
                .map(|(agent, route)| ChatProfileAgentView {
                    agent: agent.clone(),
                    model: route.model.clone(),
                    thinking: route.thinking.clone(),
                    tier: route.tier.clone(),
                })
                .collect(),
            chains: chains(fallbacks, name),
            mode: mode(profiles.workflow.get(name)),
            controlled_engineering: profiles
                .workflow
                .get(name)
                .is_some_and(|workflow| workflow.controlled_engineering),
        })
        .collect()
}

/// One profile's orchestration mode: the `workflow` entry the profiles store holds
/// for it, or gentle-pi's own default when it names none (L22: absent = organic).
///
/// The entry is stored PER PROFILE, which is why a change in the terminal reaches
/// every chat that uses the profile (L20): the mode is the profile's, never one
/// chat's.
fn mode(recorded: Option<&ProfileWorkflow>) -> OrchestratorModeView {
    match recorded.map(|workflow| workflow.mode) {
        Some(OrchestratorMode::FullDelegation) => OrchestratorModeView::FullDelegation,
        Some(OrchestratorMode::Organic) | None => OrchestratorModeView::Organic,
    }
}

/// The chains one profile has, `*` included, in the store's own order. A chain
/// the store records with no steps is not drawn: an empty list is what it says.
fn chains(fallbacks: Option<&FallbacksDocument>, profile: &str) -> Vec<ChatProfileChainView> {
    let Some(chains) = fallbacks.and_then(|document| document.profiles.get(profile)) else {
        return Vec::new();
    };
    chains
        .iter()
        .filter(|(_, steps)| !steps.is_empty())
        .map(|(agent, steps)| ChatProfileChainView {
            agent: agent.clone(),
            steps: steps
                .iter()
                .map(|step| ChatProfileStepView {
                    model: step.model.clone(),
                    thinking: step.thinking.clone(),
                })
                .collect(),
        })
        .collect()
}

/// The pins answer as the page draws it: one row per pin FILE this worktree has,
/// with the mark the value gives it, the state of its file, and whether a write
/// may replace it (profiles-editor T6).
///
/// The rows come from the store's own `layers[]`, so a layer whose valid pin
/// another one OUTRANKS is drawn too - unmarked, and [`outranked`] - even though
/// the value does not name it: that is the row an editor needs, and claiming to
/// know its pin would be a guess. The winner first, then the stale ones, then the
/// ones that are not a pin at all, then the unreported ones, so the read-only
/// drawing keeps the order it always had.
fn pins_view(pins: &PinsRead) -> ChatProfilePinsView {
    let mut rows: Vec<ChatProfilePinLayerView> = Vec::new();
    let marked = |mark: ChatProfilePinMarkView| -> Vec<ChatProfilePinLayerView> {
        named_layers(&pins.value, mark)
            .into_iter()
            .map(|(source, profile)| row(pins, source, Some(mark), profile))
            .collect()
    };
    rows.extend(marked(ChatProfilePinMarkView::Winner));
    rows.extend(marked(ChatProfilePinMarkView::Stale));
    rows.extend(marked(ChatProfilePinMarkView::Invalid));
    for layer in &pins.layers {
        if rows.iter().any(|row| row.source == layer.source.as_str()) {
            continue;
        }
        rows.push(row(pins, layer.source, None, None));
    }
    ChatProfilePinsView {
        resolved: pins.value.resolved,
        winner: pins.value.winner.as_ref().map(|winner| {
            row(
                pins,
                winner.source,
                Some(ChatProfilePinMarkView::Winner),
                winner.profile.clone(),
            )
        }),
        layers: rows,
        reason: pins.value.reason.clone(),
        worktree_unresolved: pins.value.worktree_unresolved(),
    }
}

/// The layers the `pins` VALUE names under one mark - the winner, the stale ones,
/// the ones that are not a pin at all - as the layer and the profile it holds.
fn named_layers(
    pins: &PinsValue,
    mark: ChatProfilePinMarkView,
) -> Vec<(PinSource, Option<String>)> {
    let of = |pin: &PinLayer| (pin.source, pin.profile.clone());
    match mark {
        ChatProfilePinMarkView::Winner => pins.winner.iter().map(of).collect(),
        ChatProfilePinMarkView::Stale => pins.stale.iter().map(of).collect(),
        ChatProfilePinMarkView::Invalid => pins.invalid.iter().map(of).collect(),
    }
}

/// One row of the pins drawing: the layer, the mark the value gives it (`None`
/// for a layer it does not name), and the profile it holds as far as the value
/// says.
fn row(
    pins: &PinsRead,
    source: PinSource,
    mark: Option<ChatProfilePinMarkView>,
    profile: Option<String>,
) -> ChatProfilePinLayerView {
    let status = match pins.layer(source).map(|layer| layer.status) {
        Some(gentle_core::rpc::LayerStatus::Missing) => ChatProfilePinStatusView::Missing,
        Some(gentle_core::rpc::LayerStatus::Invalid) => ChatProfilePinStatusView::Invalid,
        // A layer the store did not report has no file to speak of, and one that
        // read `ok` holds a readable pin.
        Some(gentle_core::rpc::LayerStatus::Ok) => ChatProfilePinStatusView::Ok,
        None => ChatProfilePinStatusView::Missing,
    };
    ChatProfilePinLayerView {
        source: source.as_str().to_owned(),
        status,
        profile,
        mark,
        outranked: mark.is_none() && pins.slot(source) == PinSlot::Unreported,
        writable: pins.writable(source),
    }
}

/// The apply mode the contract names, for a dialog the child answered with.
fn apply_mode_view(mode: gentle_core::rpc::profile_apply::ApplyMode) -> ApplyModeView {
    match mode {
        gentle_core::rpc::profile_apply::ApplyMode::Session => ApplyModeView::Session,
        gentle_core::rpc::profile_apply::ApplyMode::Default => ApplyModeView::Default,
    }
}

/// The one short line an answer that wrote nothing leaves, `None` for an attempt
/// that ran (its answer is the re-read) and for the child's own question.
///
/// The channel's own codes are the cases this slice models; every other refusal
/// is `Refused`, so the page always has something short to say and nothing is
/// invented.
fn notice_of(result: &ApplyProfileOutcome) -> Option<ChatProfileApplyNoticeView> {
    match result {
        // The attempt ran: the re-read is what the page draws.
        ApplyProfileOutcome::Applied(_) => None,
        ApplyProfileOutcome::NotApplied(_) => Some(ChatProfileApplyNoticeView::NotApplied),
        ApplyProfileOutcome::UnknownProfile(_) => Some(ChatProfileApplyNoticeView::UnknownProfile),
        ApplyProfileOutcome::Busy(_) => Some(ChatProfileApplyNoticeView::Busy),
        ApplyProfileOutcome::ProfilesUnavailable(_) | ApplyProfileOutcome::NoAnswer(_) => {
            Some(ChatProfileApplyNoticeView::NoAnswer)
        }
        ApplyProfileOutcome::Unsupported => Some(ChatProfileApplyNoticeView::Unsupported),
        ApplyProfileOutcome::Rejected(error) => Some(match error.code.as_str() {
            "revision_conflict" => ChatProfileApplyNoticeView::RevisionConflict,
            "invalid_data" => ChatProfileApplyNoticeView::InvalidData,
            _ => ChatProfileApplyNoticeView::Refused,
        }),
        // A request this app could not build, one the channel refused, and an
        // `ok` answer that is not this contract's: all of them wrote nothing.
        ApplyProfileOutcome::InvalidParams(_)
        | ApplyProfileOutcome::InvalidRequest(_)
        | ApplyProfileOutcome::UnexpectedAnswer(_) => Some(ChatProfileApplyNoticeView::Refused),
        // The child is asking, and `note_chat_apply` carries its dialog: being
        // asked is not a failure.
        ApplyProfileOutcome::ConfirmationRequired(_) => None,
    }
}

/// The runtime's step as the view names it, one to one.
fn step_view(step: ManageStep) -> ChatProfileManageStepView {
    match step {
        ManageStep::Profiles => ChatProfileManageStepView::Profiles,
        ManageStep::Chains => ChatProfileManageStepView::Chains,
        ManageStep::Pin => ChatProfileManageStepView::Pin,
    }
}

/// The result of a manage action that never ran: no child answered, so nothing
/// was written.
fn unstarted_manage() -> ManageWriteResult {
    ManageWriteResult::failed(SetConfigOutcome::NoAnswer(NoAnswer::NotConnected))
}

/// The child's own answer to an attempt that RAN, `None` for one that wrote
/// nothing and for one the child is asking about.
///
/// `applied` and `not_applied` both ran, and both carry the screen's notes: its
/// own words, in its own language, several lines each - never a sentence this
/// shell composes, which is why the texts travel as they arrived (L30 ruling 2).
/// An answer with no note has nothing to say and is not one.
fn answer_of(result: &ApplyProfileOutcome) -> Option<ChatProfileApplyAnswerView> {
    let ran = match result {
        ApplyProfileOutcome::Applied(ran) | ApplyProfileOutcome::NotApplied(ran) => ran,
        _ => return None,
    };
    let notes: Vec<String> = ran.notes.iter().map(|note| note.text.clone()).collect();
    (!notes.is_empty()).then_some(ChatProfileApplyAnswerView { notes })
}

/// Overlays the shell's per-chat work state onto one chat's profile view
/// (`bridge::chat_profile`): the one rule the desktop slice and the phone
/// projection share.
fn overlay_work(view: &mut ChatProfileView, state: &ProfileWork) {
    view.saving = state.saving;
    view.save_failed = state.failed;
    view.controlled_failed = state.controlled_failed;
    view.applying = state.applying;
    view.apply_notice = state.notice;
    view.apply_answer = state.answer.clone();
    view.apply_confirmation = state.confirmation.clone();
    view.chain_failed = state.chain_failed;
    view.agents_failed = state.agents_failed;
    view.new_profile_failed = state.new_profile_failed;
    view.new_chain_failed = state.new_chain_failed;
    view.pin_failed = state.pin_failed;
    view.manage_notice = state.manage_notice;
}

/// Whether one chat's work state carries anything a profile view draws: a
/// write in flight, a failure line, an apply notice or answer, or a pending
/// confirmation. A read in flight alone is the shell's business (L18).
fn work_visible(state: &ProfileWork) -> bool {
    state.saving
        || state.failed
        || state.controlled_failed
        || state.applying
        || state.notice.is_some()
        || state.answer.is_some()
        || state.confirmation.is_some()
        || state.chain_failed
        || state.agents_failed
        || state.new_profile_failed
        || state.new_chain_failed
        || state.pin_failed
        || state.manage_notice.is_some()
}

impl AppStateHolder {
    /// Installs the session-file seam of this run, once, at startup: the reader
    /// and the sessions store it may read from. The same kind of step as the
    /// command sink's, and it is armed only when a store resolves, so a run
    /// without a home reads no chat's file and every chat says it uses the
    /// default.
    pub fn arm_session_files(&self, files: FileRead, store: PathBuf) {
        *lock(&self.session_files) = Some(SessionFiles { files, store });
    }

    /// Records what one chat's own child answered, and answers the slice to push.
    ///
    /// `None` - and no push at all - when the chat is no longer open: a read
    /// that answers after its chat closed may not re-install the view the close
    /// dropped (review R4-late-read-reinstalls-view, R1-closed-chat-view-restored).
    /// `None` too when the read reached no store: the tab then keeps exactly what
    /// it drew (L11-4).
    ///
    /// Either way the read's slot comes free here: this is the command's answer,
    /// so the chat may be asked again (L18).
    pub fn note_chat_profile(&self, chat: &ChatId, read: &ChatConfigRead) -> Option<ViewState> {
        // The app state is the authority on the open set, and it is read before
        // any shell lock is taken, as the shell's other reads are.
        if !self.is_open(chat) {
            // A closed chat drops its work state with its view, so an unanswered
            // read's slot goes with it rather than waiting for ever (L18).
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        let reached = reached_a_store(read);
        {
            let mut held = lock(&self.profile_work);
            if let Some(state) = held.get_mut(chat.as_str()) {
                // Nothing of this read is in flight any more, whatever it
                // reached: a read that answered nothing still answered (L18).
                state.reading = false;
                // A read that answered IS the truth the tab draws: it clears the
                // A read that answered IS the truth the tab draws: it clears the
                // notices of a failed save - the mode's and the chains' - and the
                // ones a failed apply left (T3-mode, T3b, T5: the next successful
                // read, no timer). A write still in flight is NOT touched, and
                // neither is the child's pending dialog: the write lives until its
                // own answer, so a mid-write read may not re-enable a control
                // (review R3-001, correction of ab09880), and a dialog is answered
                // by a human.
                if reached {
                    state.failed = false;
                    state.controlled_failed = false;
                    state.chain_failed = false;
                    state.agents_failed = false;
                    state.new_profile_failed = false;
                    state.new_chain_failed = false;
                    state.pin_failed = false;
                    state.manage_notice = None;
                    state.notice = None;
                    // The child's own answer to an apply that RAN goes with the
                    // notice: the next successful read is the truth the tab
                    // draws, and it is the same one lifecycle (T3b).
                    state.answer = None;
                }
            }
        }
        if !reached {
            return None;
        }
        let view = self.compose_view(chat, read);
        self.install_chat_profile(view);
        Some(self.push_view())
    }

    /// Records that a read of `chat`'s profile could not even START, and answers
    /// the slice to push (profiles-editor L17(a), the liveness hole of L18).
    ///
    /// The read never reached that chat's child - the worker thread its command
    /// runs on could not be created - so no store will ever answer: without this
    /// the tab waits in its reading state for ever and every click of the user's
    /// is another read that never runs. The view installed is the one a chat whose
    /// child is not answering already draws (every store `Unread`, which the page
    /// turns into its unavailable state and its Try again); the next read that
    /// answers replaces it, so the retry the page then offers works. A chat that
    /// closed in the meantime is dropped with its state, as its view is
    /// (L11-4 - which is about a read that ANSWERED nothing, while this one did
    /// not answer at all).
    pub fn note_chat_profile_unread(&self, chat: &ChatId) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        // The read never ran, so the slot its command took (the one-in-flight
        // cap, L18) is already given back by run_chat_commands's branch; the
        // view here is the answer the web draws.
        let view = self.compose_view(chat, &ChatConfigRead::unasked());
        self.install_chat_profile(view);
        Some(self.push_view())
    }

    /// Records that an attempt to save `chat`'s profile mode could not even
    /// START: the worker thread its command runs on could not be created, so the
    /// write never ran and will never answer (profiles-editor L17(a)).
    ///
    /// It is [`Self::note_chat_mode`] with the failure a child that did not answer
    /// leaves, which is the honest answer here too: nothing was written. The
    /// switch is usable again and one short line says the mode could not be
    /// saved, and a chat that closed meanwhile is dropped with its state.
    pub fn note_chat_mode_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_mode(
            chat,
            &ModeWriteResult::failed(SetConfigOutcome::NoAnswer(NoAnswer::NotConnected)),
            &ChatConfigRead::unasked(),
        )
    }

    /// Records that an attempt to save `chat`'s controlled-engineering switch
    /// could not even START: the worker thread its command runs on could not be
    /// created, so nothing was written and one short line says so.
    pub fn note_chat_controlled_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_controlled(
            chat,
            &ModeWriteResult::failed(SetConfigOutcome::NoAnswer(NoAnswer::NotConnected)),
            &ChatConfigRead::unasked(),
        )
    }

    /// Records that an attempt to save one of `chat`'s fallback chains could not
    /// even START (profiles-editor T5, the same liveness hole of L17(a)): the
    /// worker thread its command runs on could not be created, so the write never
    /// ran and will never answer.
    ///
    /// It is [`Self::note_chat_chain`] with the failure a child that did not
    /// answer leaves: nothing was written, the editor is usable again, and one
    /// short line says the chain could not be saved. A chat that closed meanwhile
    /// is dropped with its state.
    pub fn note_chat_chain_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_chain(
            chat,
            &ChainWriteResult::failed(SetConfigOutcome::NoAnswer(NoAnswer::NotConnected)),
            &ChatConfigRead::unasked(),
        )
    }

    /// Records what one attempt to save a fallback chain came to, with the
    /// configuration the attempt re-read, and answers the slice to push
    /// (profiles-editor T5, S2, S3, L30-3).
    ///
    /// The same lifecycle as [`Self::note_chat_mode`]: the re-read is installed
    /// exactly as a plain read installs it (a read that reached no store leaves
    /// what the tab drew standing, L11-4), the save slot comes free either way,
    /// and the attempt's own answer - whether the chain could not be saved -
    /// travels in the chain editor's own notice, never in the mode switch's. A
    /// chat that closed while the write ran is dropped with its state.
    pub fn note_chat_chain(
        &self,
        chat: &ChatId,
        result: &ChainWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        // One lock, one entry: the save's own answer, and nothing about a read
        // that may be in flight at the same time (L18). `failed` is the mode
        // switch's notice and is not touched: this write was not that one.
        {
            let mut held = lock(&self.profile_work);
            let state = held.entry(chat.as_str().to_owned()).or_default();
            state.saving = false;
            state.chain_failed = !result.saved();
        }
        if reached_a_store(read) {
            let view = self.compose_view(chat, read);
            self.install_chat_profile(view);
        }
        Some(self.push_view())
    }

    /// Records that an attempt to save ONE agent row of `chat`'s profile could not
    /// even START (profiles-editor T4, the same liveness hole of L17(a)): the
    /// worker thread its command runs on could not be created, so the write never
    /// ran and will never answer.
    ///
    /// It is [`Self::note_chat_agent`] with the failure a child that did not
    /// answer leaves: nothing was written, the editor is usable again, and one
    /// short line says the row could not be saved. A chat that closed meanwhile is
    /// dropped with its state.
    pub fn note_chat_agent_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_agent(
            chat,
            &AgentWriteResult::failed(SetConfigOutcome::NoAnswer(NoAnswer::NotConnected)),
            &ChatConfigRead::unasked(),
        )
    }

    /// Records what one attempt to save ONE agent row came to, with the
    /// configuration the attempt re-read, and answers the slice to push
    /// (profiles-editor T4, S2, S3, S4).
    ///
    /// The same lifecycle as [`Self::note_chat_chain`]: the re-read is installed
    /// exactly as a plain read installs it (a read that reached no store leaves
    /// what the tab drew standing, L11-4), the save slot comes free either way,
    /// and the attempt's own answer - whether the row could not be saved -
    /// travels in the agent editor's own notice, never in the mode switch's, a
    /// chain's or the pin's. A chat that closed while the write ran is dropped
    /// with its state.
    pub fn note_chat_agent(
        &self,
        chat: &ChatId,
        result: &AgentWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        // One lock, one entry: the save's own answer, and nothing about a read
        // that may be in flight at the same time (L18).
        {
            let mut held = lock(&self.profile_work);
            let state = held.entry(chat.as_str().to_owned()).or_default();
            state.saving = false;
            state.agents_failed = !result.saved();
        }
        if reached_a_store(read) {
            let view = self.compose_view(chat, read);
            self.install_chat_profile(view);
        }
        Some(self.push_view())
    }

    /// Records that an attempt to CREATE a profile over `chat` could not even
    /// START (profile-management T1, the same liveness hole of L17(a)): the worker
    /// thread its command runs on could not be created, so the write never ran and
    /// will never answer.
    ///
    /// It is [`Self::note_chat_new_profile`] with the failure a child that did not
    /// answer leaves: nothing was written, the action is usable again, and one
    /// short line says the profile could not be created. A chat that closed
    /// meanwhile is dropped with its state.
    pub fn note_chat_new_profile_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_new_profile(
            chat,
            &NewProfileWriteResult::failed(SetConfigOutcome::NoAnswer(NoAnswer::NotConnected)),
            &ChatConfigRead::unasked(),
        )
    }

    /// Records what one attempt to CREATE a profile came to, with the
    /// configuration the attempt re-read, and answers the slice to push
    /// (profile-management T1, S1, S4).
    ///
    /// The same lifecycle as [`Self::note_chat_agent`]: the re-read is installed
    /// exactly as a plain read installs it, so the ledger keeps showing the truth
    /// the store holds (a name the owner refused wrote nothing, and the list it
    /// draws is the re-read one); the save slot comes free either way; and the
    /// attempt's own answer - whether the profile could not be created - travels in
    /// the create's own notice, never in the switch's, a chain's, a row's or the
    /// pin's. A chat that closed while the write ran is dropped with its state.
    pub fn note_chat_new_profile(
        &self,
        chat: &ChatId,
        result: &NewProfileWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        // One lock, one entry: the save's own answer, and nothing about a read
        // that may be in flight at the same time (L18).
        {
            let mut held = lock(&self.profile_work);
            let state = held.entry(chat.as_str().to_owned()).or_default();
            state.saving = false;
            state.new_profile_failed = !result.saved();
        }
        if reached_a_store(read) {
            let view = self.compose_view(chat, read);
            self.install_chat_profile(view);
        }
        Some(self.push_view())
    }

    /// Records that an attempt to ADD a fallback chain over `chat` could not even
    /// START (profile-management T2, the same liveness hole of L17(a)): the worker
    /// thread its command runs on could not be created, so the write never ran and
    /// will never answer.
    ///
    /// It is [`Self::note_chat_new_chain`] with the failure a child that did not
    /// answer leaves: nothing was written, the action is usable again, and one
    /// short line says the chain could not be added. A chat that closed meanwhile
    /// is dropped with its state.
    pub fn note_chat_new_chain_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_new_chain(
            chat,
            &NewChainWriteResult::failed(SetConfigOutcome::NoAnswer(NoAnswer::NotConnected)),
            &ChatConfigRead::unasked(),
        )
    }

    /// Records what one attempt to ADD a fallback chain came to, with the
    /// configuration the attempt re-read, and answers the slice to push
    /// (profile-management T2, S3, S4).
    ///
    /// The same lifecycle as [`Self::note_chat_new_profile`]: the re-read is
    /// installed exactly as a plain read installs it, so the chains the tab draws
    /// are the store's truth (a key or steps the owner refused wrote nothing, and
    /// the list it draws is the re-read one); the save slot comes free either way;
    /// and the attempt's own answer - whether the chain could not be added -
    /// travels in the dialog's own notice, never in the editor's, the switch's, a
    /// row's, the create's or the pin's. A chat that closed while the write ran is
    /// dropped with its state.
    pub fn note_chat_new_chain(
        &self,
        chat: &ChatId,
        result: &NewChainWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        // One lock, one entry: the save's own answer, and nothing about a read
        // that may be in flight at the same time (L18).
        {
            let mut held = lock(&self.profile_work);
            let state = held.entry(chat.as_str().to_owned()).or_default();
            state.saving = false;
            state.new_chain_failed = !result.saved();
        }
        if reached_a_store(read) {
            let view = self.compose_view(chat, read);
            self.install_chat_profile(view);
        }
        Some(self.push_view())
    }

    /// Records that a RENAME, a DUPLICATE or a DELETE of one of `chat`'s profiles
    /// could not even START (profile-management T3, the same liveness hole of
    /// L17(a)): the worker thread its command runs on could not be created, so no
    /// write ran and none will answer.
    ///
    /// It is the note method with the failure a child that did not answer leaves:
    /// nothing was written, the action is usable again, and one short line says
    /// the first write did not happen.
    pub fn note_chat_rename_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_rename(chat, &unstarted_manage(), &ChatConfigRead::unasked())
    }

    /// [`Self::note_chat_rename_unstarted`] for the duplicate.
    pub fn note_chat_duplicate_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_duplicate(chat, &unstarted_manage(), &ChatConfigRead::unasked())
    }

    /// [`Self::note_chat_rename_unstarted`] for the delete.
    pub fn note_chat_delete_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_delete(chat, &unstarted_manage(), &ChatConfigRead::unasked())
    }

    /// Records what one attempt to RENAME a profile came to, with the
    /// configuration the attempt re-read, and answers the slice to push
    /// (profile-management T3, S5, S9).
    pub fn note_chat_rename(
        &self,
        chat: &ChatId,
        result: &ManageWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        self.note_chat_manage(chat, ChatProfileManageActionView::Rename, result, read)
    }

    /// Records what one attempt to DUPLICATE a profile came to (profile-management
    /// T3, S5).
    pub fn note_chat_duplicate(
        &self,
        chat: &ChatId,
        result: &ManageWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        self.note_chat_manage(chat, ChatProfileManageActionView::Duplicate, result, read)
    }

    /// Records what one attempt to DELETE a profile came to (profile-management
    /// T3, S5, L11 b).
    pub fn note_chat_delete(
        &self,
        chat: &ChatId,
        result: &ManageWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        self.note_chat_manage(chat, ChatProfileManageActionView::Delete, result, read)
    }

    /// The one lifecycle the three manage actions share: the re-read is installed
    /// exactly as a plain read installs it, the save slot comes free either way,
    /// and the attempt's answer is ONE line naming the action and the first of its
    /// writes that did not happen - `None` for an action that finished, so a
    /// successful rename says nothing at all (S9).
    fn note_chat_manage(
        &self,
        chat: &ChatId,
        action: ChatProfileManageActionView,
        result: &ManageWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        // One lock, one entry: the action's own answer, and nothing about a read
        // that may be in flight at the same time (L18).
        {
            let mut held = lock(&self.profile_work);
            let state = held.entry(chat.as_str().to_owned()).or_default();
            state.saving = false;
            state.manage_notice = result.step().map(|step| ChatProfileManageNoticeView {
                action,
                step: step_view(step),
            });
        }
        if reached_a_store(read) {
            let view = self.compose_view(chat, read);
            self.install_chat_profile(view);
        }
        Some(self.push_view())
    }

    /// Records that an attempt to write ONE pin layer of `chat`'s worktree could
    /// not even START (profiles-editor T6, the same liveness hole of L17(a)): the
    /// worker thread its command runs on could not be created, so the write never
    /// ran and will never answer.
    ///
    /// It is [`Self::note_chat_pin`] with the failure a child that did not answer
    /// leaves: nothing was written, the picker is usable again, and one short line
    /// says the pin could not be saved. A chat that closed meanwhile is dropped
    /// with its state.
    pub fn note_chat_pin_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_pin(
            chat,
            &PinWriteResult::failed(SetConfigOutcome::NoAnswer(NoAnswer::NotConnected)),
            &ChatConfigRead::unasked(),
        )
    }

    /// Records what one attempt to write ONE pin layer came to, with the
    /// configuration the attempt re-read, and answers the slice to push
    /// (profiles-editor T6, S2, S3).
    ///
    /// The same lifecycle as [`Self::note_chat_chain`]: the re-read is installed
    /// exactly as a plain read installs it (a read that reached no store leaves
    /// what the tab drew standing, L11-4), the save slot comes free either way, and
    /// the attempt's own answer - whether the pin could not be saved - travels in
    /// the pin editor's own notice, never in the switch's or a chain's. A chat that
    /// closed while the write ran is dropped with its state.
    pub fn note_chat_pin(
        &self,
        chat: &ChatId,
        result: &PinWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        // One lock, one entry: the save's own answer, and nothing about a read
        // that may be in flight at the same time (L18).
        {
            let mut held = lock(&self.profile_work);
            let state = held.entry(chat.as_str().to_owned()).or_default();
            state.saving = false;
            state.pin_failed = !result.saved();
        }
        if reached_a_store(read) {
            let view = self.compose_view(chat, read);
            self.install_chat_profile(view);
        }
        Some(self.push_view())
    }

    /// Records what one attempt to save a profile's orchestration mode came to,
    /// with the configuration the attempt re-read, and answers the slice to push
    /// (profiles-editor T3-mode, S2, S3).
    ///
    /// The re-read is installed exactly as a plain read installs it, and a read
    /// that reached no store leaves what the tab drew standing (L11-4). The
    /// attempt's own answer - that the switch may be used again, and whether the
    /// mode could not be saved - travels either way, because it is the user's
    /// click that has to be answered. A chat that closed while the write ran is
    /// dropped with its state, as its view is.
    pub fn note_chat_mode(
        &self,
        chat: &ChatId,
        result: &ModeWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        // One lock, one entry: the save's own answer, and nothing about a read
        // that may be in flight at the same time (L18).
        {
            let mut held = lock(&self.profile_work);
            let state = held.entry(chat.as_str().to_owned()).or_default();
            state.saving = false;
            state.failed = !result.saved();
        }
        if reached_a_store(read) {
            let view = self.compose_view(chat, read);
            self.install_chat_profile(view);
        }
        Some(self.push_view())
    }

    /// Records what one attempt to save a profile's controlled-engineering switch
    /// came to, with the configuration the attempt re-read, and answers the slice
    /// to push (profile-controlled T1). The parallel of [`Self::note_chat_mode`],
    /// in the controlled switch's own notice (`controlled_failed`).
    pub fn note_chat_controlled(
        &self,
        chat: &ChatId,
        result: &ModeWriteResult,
        read: &ChatConfigRead,
    ) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        {
            let mut held = lock(&self.profile_work);
            let state = held.entry(chat.as_str().to_owned()).or_default();
            state.saving = false;
            state.controlled_failed = !result.saved();
        }
        if reached_a_store(read) {
            let view = self.compose_view(chat, read);
            self.install_chat_profile(view);
        }
        Some(self.push_view())
    }

    /// Records that an attempt to APPLY one of `chat`'s profiles could not even
    /// START: the worker thread its command runs on could not be created, so the
    /// request never left and will never answer (profiles-editor T3b, L17(a)).
    ///
    /// It is [`Self::note_chat_apply`] with the failure a child that did not
    /// answer leaves - nothing was applied - so both buttons come back and one
    /// short line says why. A chat that closed meanwhile is dropped with its
    /// state.
    pub fn note_chat_apply_unstarted(&self, chat: &ChatId) -> Option<ViewState> {
        self.note_chat_apply(chat, &ChatProfileApply::unasked())
    }

    /// Records what one attempt to APPLY a profile came to, and answers the slice
    /// to push (profiles-editor T3b, S4, S8, S9, L30).
    ///
    /// Three shapes, and nothing else goes to the page:
    ///
    /// - the attempt RAN: both buttons are enabled again, any notice and any
    ///   pending dialog are dropped, the child's own notes travel as the answer
    ///   ([`ChatProfileView::apply_answer`]: `applied` on a profile whose routing
    ///   already matched asks nothing, so without them the click says nothing at
    ///   all), and the configuration the attempt re-read is installed exactly as a
    ///   plain read installs it (a read that reached no store leaves what the tab
    ///   drew, L11-4);
    /// - the child is ASKING: its own `title` and `message` travel verbatim, with
    ///   the token the acceptance carries back, and no notice - being asked is not
    ///   a failure, and nothing was written (L30 ruling 2);
    /// - the attempt wrote NOTHING: one short notice names the case, no answer
    ///   travels, and the view the tab drew stays as it is.
    ///
    /// A chat that closed while the apply ran is dropped with its state, as its
    /// view is.
    pub fn note_chat_apply(&self, chat: &ChatId, attempt: &ChatProfileApply) -> Option<ViewState> {
        if !self.is_open(chat) {
            lock(&self.profile_work).remove(chat.as_str());
            return None;
        }
        // One lock, one entry: the apply's own answer, and nothing about a read
        // or a save that may be in flight at the same time (L18).
        {
            let mut held = lock(&self.profile_work);
            let state = held.entry(chat.as_str().to_owned()).or_default();
            state.applying = false;
            match &attempt.result {
                ApplyProfileOutcome::ConfirmationRequired(confirmation) => {
                    state.confirmation = Some(ChatProfileApplyConfirmationView {
                        profile: confirmation.profile.clone(),
                        mode: apply_mode_view(confirmation.mode),
                        title: confirmation.title.clone(),
                        message: confirmation.message.clone(),
                        token: confirmation.token.as_str().to_owned(),
                    });
                    state.notice = None;
                    state.answer = None;
                }
                // Every other answer ends the flow that produced it: nothing is
                // pending any more, and what the page says is said below.
                result => {
                    state.confirmation = None;
                    state.notice = notice_of(result);
                    // An attempt that RAN said what it did, in the child's own
                    // words; one that wrote nothing has its short notice instead.
                    state.answer = answer_of(result);
                }
            }
        }
        // An attempt that RAN re-read the configuration, and that read is the
        // truth the tab draws; one that wrote nothing re-read nothing, so what it
        // drew stays.
        if let Some(read) = attempt.read.as_ref().filter(|read| reached_a_store(read)) {
            let view = self.compose_view(chat, read);
            self.install_chat_profile(view);
        }
        // The phone's snapshot carries this chat's apply state (pwa-parity S11,
        // T13c): signal the live hub after either an installed read or a state
        // change without one (a dialog, a notice, an answer).
        self.phone().live_hub().signal();
        Some(self.push_view())
    }

    /// Gives back the slot `work` of `chat` when the worker thread that would
    /// have run its command could not be CREATED (profiles-editor L18, L17(a)):
    /// a command that never ran left nothing in flight, so the chat's next ask
    /// must not be dropped for ever.
    ///
    /// Only the slot comes free: what the tab is told about the failure is the
    /// fold's own business, never this.
    pub fn note_chat_work_unstarted(&self, chat: &ChatId, work: ChatWork) {
        let mut held = lock(&self.profile_work);
        let Some(state) = held.get_mut(chat.as_str()) else {
            return;
        };
        match work {
            ChatWork::Read => state.reading = false,
            ChatWork::Save => state.saving = false,
            ChatWork::Apply => state.applying = false,
            ChatWork::SessionMode => state.session_mode = false,
        }
    }

    /// Takes the profile WORK `command` does for its chat, answering whether the
    /// command may be handed to a worker at all (profiles-editor L18).
    ///
    /// One read and one mode save are in flight per chat at most, and a duplicate
    /// ask is DROPPED here - not queued - because the tab's coalesced read and
    /// its disabled switch already make the second one unnecessary, and because
    /// the point of the cap is to leave that chat's child free. Every other
    /// command takes no slot and is always run.
    pub(super) fn begin_chat_command(&self, command: &ChatCommand) -> bool {
        let Some(work) = ChatWork::of(command) else {
            return true;
        };
        let mut held = lock(&self.profile_work);
        let state = held.entry(command.chat().as_str().to_owned()).or_default();
        let slot = match work {
            ChatWork::Read => &mut state.reading,
            ChatWork::Save => &mut state.saving,
            ChatWork::Apply => &mut state.applying,
            ChatWork::SessionMode => &mut state.session_mode,
        };
        if *slot {
            return false;
        }
        *slot = true;
        true
    }

    /// The view of one read, built off every lock it needs.
    fn compose_view(&self, chat: &ChatId, read: &ChatConfigRead) -> ChatProfileView {
        let session = lock(&self.session_files).clone();
        let session = session
            .as_ref()
            .map(|armed| (&armed.files, armed.store.as_path()));
        view(chat, read, session, self.language())
    }

    /// Stores one chat's view. Nothing else decides what the tab draws: the
    /// desktop slice reads the foreground chat's entry back through
    /// [`Self::chat_profile`], and the phone projects the chat it names through
    /// [`Self::chat_profile_for`].
    fn install_chat_profile(&self, view: ChatProfileView) {
        lock(&self.chat_profile).insert(view.chat_id.clone(), view);
        // The phone's named chat snapshot reads this store (pwa-parity S11,
        // T13c): wake its publisher so the profile view reaches the stream.
        self.phone().live_hub().signal();
    }

    /// Whether `chat` is still one of the app's open chats: the state's own set,
    /// which the user's Close chat takes a chat out of (`Chats::close`). Nothing
    /// else decides that an answer still belongs to a live chat.
    ///
    /// `pub(super)` because the session mode's own answer asks the same question
    /// before it installs anything (composer-dock T3b): one rule for both.
    pub(super) fn is_open(&self, chat: &ChatId) -> bool {
        lock(&self.app).chats.state(chat).is_some()
    }

    /// The Profile tab's view as it stands, for the slice. The projection onto the
    /// foreground chat is [`view_state`](crate::state_view::view_state)'s.
    ///
    /// The save state is overlaid here, from the shell's own map, so every slice
    /// is built with the same truth about a write in flight: a push, an intent's
    /// answer and the first read a view makes all carry it (profiles-editor
    /// T3-mode, T5). Only a SAVE disables the controls: a read in flight is the
    /// shell's own business and travels in no slice (L18).
    /// The two locks are taken one after another, never together.
    pub(super) fn chat_profile(&self) -> Option<ChatProfileView> {
        let foreground = lock(&self.app)
            .chats
            .foreground()
            .map(|chat| chat.as_str().to_owned())?;
        self.chat_profile_for(&foreground)
    }

    /// One chat's profile view with the shell's work state overlaid, whichever
    /// chat the window is on: the desktop slice gates [`Self::chat_profile`] to
    /// the foreground, while the phone's projection reads the chat it names
    /// (pwa-parity S11, T13c).
    pub(super) fn chat_profile_for(&self, chat: &str) -> Option<ChatProfileView> {
        let mut view = lock(&self.chat_profile).get(chat).cloned()?;
        let state = lock(&self.profile_work)
            .get(chat)
            .cloned()
            .unwrap_or_default();
        overlay_work(&mut view, &state);
        Some(view)
    }

    /// One chat's profile view for the phone's snapshot (pwa-parity S11, T13c):
    /// the stored view with its work state overlaid, or - when an apply state
    /// arrived before any read installed a base view - a minimal view carrying
    /// that state (a pending confirmation prompt, notice or answer) so the
    /// child's answer still reaches the phone. `None` while no view and no work
    /// state exist for that chat.
    pub(super) fn phone_chat_profile_for(&self, chat: &str) -> Option<ChatProfileView> {
        if let Some(view) = self.chat_profile_for(chat) {
            return Some(view);
        }
        let state = lock(&self.profile_work).get(chat).cloned()?;
        if !work_visible(&state) {
            return None;
        }
        let chat_id = ChatId::of_text(chat)?;
        let mut view = self.compose_view(&chat_id, &ChatConfigRead::unasked());
        overlay_work(&mut view, &state);
        Some(view)
    }

    /// The confirmation a chat is waiting on, with the token the resend needs
    /// (pwa-parity S11, T13c): read from THAT chat's work state only, so a
    /// confirm never borrows another chat's token.
    pub(super) fn pending_chat_apply_confirmation(
        &self,
        chat: &ChatId,
    ) -> Option<ChatProfileApplyConfirmationView> {
        lock(&self.profile_work)
            .get(chat.as_str())
            .and_then(|state| state.confirmation.clone())
    }

    /// Drops the view when it is that chat's, and that chat's work state with it
    /// (which also frees any slot an unanswered command held). Read by the fold
    /// that closes a chat: a view may not outlive the chat it was read for
    /// (L11-4), and neither may a write that will never answer.
    pub(super) fn forget_chat_profile(&self, chat: &ChatId) {
        lock(&self.chat_profile).remove(chat.as_str());
        lock(&self.profile_work).remove(chat.as_str());
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    use gentle_app::ChatId;
    use gentle_core::i18n::Language;
    use gentle_core::rpc::config_store::{self, GetConfigOutcome, StoreId, StoreValue};
    use gentle_runtime::chat_runtime::{ChatConfigRead, PinsRead, StoreRead};

    use super::{compose, lock, view};
    use crate::contract::{
        ChatProfileAvailabilityView, ChatProfilePinLayerView, ChatProfilePinMarkView,
        ChatProfilePinStatusView, ChatProfileView, OrchestratorModeView,
    };
    use crate::settings::FileRead;

    /// The channel's own documented frames, quoted from `desktop-rpc.md` in that
    /// fixture: the profiles, the fallback chains and the pins.
    const FRAMES: &str =
        include_str!("../../../../../crates/gentle-core/tests/fixtures/desktop-rpc-profiles.json");

    /// One session file that bound a profile: the documented fixture of the
    /// reader this view reuses (L9), whose newest bind entry is `team`.
    const SESSION: &str =
        include_str!("../../../../../crates/runtime/tests/fixtures/session-profile.jsonl");

    /// A session file whose profile family ends in a `clear`: the chat uses the
    /// default from then on.
    const CLEARED: &str = concat!(
        r#"{"type":"custom","customType":"gentle-pi.session-profile/v1","data":{"kind":"bind","origin":"user","name":"work","modelProfiles":{}}}"#,
        "\n",
        r#"{"type":"custom","customType":"gentle-pi.session-profile/v1","data":{"kind":"clear"}}"#,
        "\n",
    );

    /// The fixture's frames as one JSON document.
    fn frames() -> serde_json::Value {
        serde_json::from_str(FRAMES).expect("the documented frames are JSON")
    }

    /// One store's value, read by the channel's own parser - the same parse a
    /// real child's answer goes through.
    fn typed<T>(
        value: &serde_json::Value,
        store: StoreId,
        of: impl FnOnce(StoreValue) -> Option<T>,
    ) -> StoreRead<T> {
        let parsed = config_store::parse_store_value(store, value).expect("a documented value");
        StoreRead::Read(of(parsed).expect("the value of the store that was asked for"))
    }

    /// The `pins` answer: the documented value, the two pin files this worktree
    /// has and the two write targets it offers (the fixture's `pins_value` frame is
    /// quoted from `desktop-rpc.md:219-234`, which prints the value and the layers
    /// but not the targets of `:246-273`).
    fn pins_frame() -> serde_json::Value {
        let mut answer = frames()["pins_value"].clone();
        answer["writeTargets"] = serde_json::json!([
            {
                "target": "local",
                "status": "ok",
                "writeRevision": "sha256:1b1f0d6e9a3c47f2b8d5e0a7c4f19b62",
            },
            {
                "target": "repo",
                "status": "ok",
                "writeRevision": "sha256:2c2a1e7f0b4d49381a6e5c2f9d7b30a4",
            },
        ]);
        answer
    }

    /// One `pins` answer, typed the way the runtime types it: its value plus the
    /// two lists a pin write needs.
    fn pins_read(answer: &serde_json::Value) -> StoreRead<PinsRead> {
        let projection =
            config_store::parse_config_projection(answer).expect("a documented pins projection");
        let Some(StoreValue::Pins(value)) = projection.value.clone() else {
            panic!("the pins store answered a pins value");
        };
        StoreRead::Read(PinsRead::of(value, &projection))
    }

    /// The documented read: all three stores answered, each from its own frame.
    fn documented() -> ChatConfigRead {
        let frames = frames();
        ChatConfigRead {
            profiles: typed(
                &frames["profiles_data"],
                StoreId::Profiles,
                |value| match value {
                    StoreValue::Profiles(document) => Some(document),
                    _ => None,
                },
            ),
            fallbacks: typed(
                &frames["fallbacks_data"],
                StoreId::ProfileFallbacks,
                |value| match value {
                    StoreValue::Fallbacks(document) => Some(document),
                    _ => None,
                },
            ),
            pins: pins_read(&pins_frame()),
        }
    }

    /// The chat of a stored session, named by its path.
    fn stored() -> ChatId {
        ChatId::of_session("/sessions/a.jsonl")
    }

    /// The sessions store `stored` lives in: the folder a `SessionIndex` of this
    /// run's agent directory would enumerate.
    fn store() -> PathBuf {
        PathBuf::from("/sessions")
    }

    /// A reader that records every path it was asked for and answers
    /// [`SESSION`].
    fn recording() -> (FileRead, Arc<Mutex<Vec<PathBuf>>>) {
        let asked: Arc<Mutex<Vec<PathBuf>>> = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&asked);
        let files: FileRead = Arc::new(move |path: &Path, _language: Language| {
            lock(&kept).push(path.to_path_buf());
            Ok(Some(SESSION.to_owned()))
        });
        (files, asked)
    }

    /// The documented read, seen as one chat's own.
    fn view_of(read: &ChatConfigRead, session: Option<&str>) -> ChatProfileView {
        compose(&stored(), read, session)
    }

    #[test]
    fn the_view_names_the_chat_its_default_and_every_definition() {
        let view = view_of(&documented(), None);

        assert_eq!(view.chat_id, "session:/sessions/a.jsonl");
        assert_eq!(
            view.default_profile.as_deref(),
            Some("team"),
            "the profiles store's own `active` is the default"
        );
        assert_eq!(view.profiles.len(), 1, "one profile is defined");
        let team = &view.profiles[0];
        assert_eq!(team.name, "team");
        assert_eq!(
            team.agents
                .iter()
                .map(|agent| agent.agent.as_str())
                .collect::<Vec<_>>(),
            vec!["explore", "orchestrator"],
            "every agent of the profile, in the store's own order"
        );
        assert_eq!(
            team.agents[0].model.as_deref(),
            Some("anthropic/claude-sonnet-4")
        );
        assert_eq!(
            team.agents[0].thinking, None,
            "a row the store leaves partial draws nothing rather than a guess"
        );
        assert_eq!(team.agents[1].model.as_deref(), Some("openai/gpt-5"));
        assert_eq!(
            team.chains
                .iter()
                .map(|chain| chain.agent.as_str())
                .collect::<Vec<_>>(),
            vec!["*", "worker"],
            "each chain of the profile, the profile-wide `*` included"
        );
        assert_eq!(
            team.chains[1]
                .steps
                .iter()
                .map(|step| (step.model.as_str(), step.thinking.as_deref()))
                .collect::<Vec<_>>(),
            vec![("openai/gpt-fallback", Some("low"))]
        );
        assert_eq!(view.stores.profiles, ChatProfileAvailabilityView::Read);
        assert_eq!(view.stores.fallbacks, ChatProfileAvailabilityView::Read);
        assert_eq!(view.stores.pins, ChatProfileAvailabilityView::Read);
    }

    #[test]
    fn an_agent_row_carries_the_effort_and_the_tier_the_store_stores() {
        let routes: serde_json::Value = serde_json::from_str(
            r#"{
                "kind": "gentle-pi.agent_model_profiles",
                "version": 1,
                "profiles": {"fast": {"worker": {"model": "p/m", "thinking": "high", "tier": "cheap"}}}
            }"#,
        )
        .expect("a profile document");
        let read = ChatConfigRead {
            profiles: typed(&routes, StoreId::Profiles, |value| match value {
                StoreValue::Profiles(document) => Some(document),
                _ => None,
            }),
            ..ChatConfigRead::unasked()
        };

        let view = view_of(&read, None);

        let worker = &view.profiles[0].agents[0];
        assert_eq!(worker.agent, "worker");
        assert_eq!(worker.thinking.as_deref(), Some("high"));
        assert_eq!(worker.tier.as_deref(), Some("cheap"));
    }

    /// The documented read, with one `workflow` map instead of the frame's own.
    fn with_workflow(workflow: serde_json::Value) -> ChatConfigRead {
        let document = serde_json::json!({
            "kind": "gentle-pi.agent_model_profiles",
            "version": 1,
            "profiles": {
                "quiet": {"orchestrator": {"model": "p/m"}},
                "busy": {"orchestrator": {"model": "p/n"}}
            },
            "workflow": workflow,
        });
        ChatConfigRead {
            profiles: typed(&document, StoreId::Profiles, |value| match value {
                StoreValue::Profiles(document) => Some(document),
                _ => None,
            }),
            ..ChatConfigRead::unasked()
        }
    }

    /// The mode the view carries for one profile of `read`.
    fn mode_of(read: &ChatConfigRead, name: &str) -> OrchestratorModeView {
        view_of(read, None)
            .profiles
            .iter()
            .find(|profile| profile.name == name)
            .expect("the store defines the profile")
            .mode
    }

    #[test]
    fn a_profile_whose_workflow_names_full_delegation_carries_that_mode() {
        let view = view_of(&documented(), None);

        assert_eq!(
            view.profiles[0].mode,
            OrchestratorModeView::FullDelegation,
            "the documented frames name full-delegation for this profile (L22)"
        );
    }

    #[test]
    fn a_profile_the_workflow_does_not_name_is_organic() {
        let read =
            with_workflow(serde_json::json!({"busy": {"orchestratorMode": "full-delegation"}}));

        assert_eq!(
            mode_of(&read, "quiet"),
            OrchestratorModeView::Organic,
            "an absent entry is gentle-pi's own default, never a guess (L22)"
        );
        assert_eq!(
            mode_of(&read, "busy"),
            OrchestratorModeView::FullDelegation,
            "and the profile that names one keeps its own"
        );
    }

    #[test]
    fn a_workflow_entry_that_names_organic_is_organic() {
        let read = with_workflow(serde_json::json!({"quiet": {"orchestratorMode": "organic"}}));

        assert_eq!(mode_of(&read, "quiet"), OrchestratorModeView::Organic);
    }

    #[test]
    fn a_workflow_entry_of_another_profile_is_not_this_profiles() {
        let read =
            with_workflow(serde_json::json!({"gone": {"orchestratorMode": "full-delegation"}}));

        assert_eq!(
            mode_of(&read, "quiet"),
            OrchestratorModeView::Organic,
            "the mode is stored PER PROFILE: another name's entry says nothing about this one"
        );
        assert_eq!(mode_of(&read, "busy"), OrchestratorModeView::Organic);
    }

    /// The controlled-engineering flag the view carries for one profile of `read`.
    fn controlled_of(read: &ChatConfigRead, name: &str) -> bool {
        view_of(read, None)
            .profiles
            .iter()
            .find(|profile| profile.name == name)
            .expect("the store defines the profile")
            .controlled_engineering
    }

    #[test]
    fn a_profile_whose_workflow_enables_controlled_engineering_carries_it() {
        let read = with_workflow(serde_json::json!({
            "busy": {"orchestratorMode": "full-delegation", "controlledEngineering": true}
        }));

        assert!(controlled_of(&read, "busy"));
        assert_eq!(mode_of(&read, "busy"), OrchestratorModeView::FullDelegation);
        assert!(
            !controlled_of(&read, "quiet"),
            "an absent entry reads controlled engineering off"
        );
    }

    #[test]
    fn controlled_engineering_that_is_not_exact_true_reads_off() {
        for value in [
            serde_json::json!(false),
            serde_json::json!("true"),
            serde_json::json!(1),
            serde_json::json!(null),
        ] {
            let read = with_workflow(serde_json::json!({
                "quiet": {"orchestratorMode": "organic", "controlledEngineering": value}
            }));
            assert!(
                !controlled_of(&read, "quiet"),
                "only exact true is on: {value}"
            );
        }
    }

    #[test]
    fn an_entry_with_only_controlled_engineering_reads_organic_and_on() {
        let read = with_workflow(serde_json::json!({"quiet": {"controlledEngineering": true}}));

        assert_eq!(mode_of(&read, "quiet"), OrchestratorModeView::Organic);
        assert!(controlled_of(&read, "quiet"));
    }

    #[test]
    fn a_session_that_bound_a_profile_carries_it_as_the_approximation_it_is() {
        let view = view_of(&documented(), Some(SESSION));

        assert_eq!(
            view.bound.as_deref(),
            Some("team"),
            "the newest bind entry of the chat's own session file (L9)"
        );
        assert!(
            view.bound_from_session_file,
            "the tab labels the answer: it is read from a file, not from the channel (L8)"
        );
        assert_eq!(
            view.bound_origin.as_deref(),
            Some("local"),
            "the layer the entry recorded, as the record names it"
        );
    }

    #[test]
    fn a_chat_with_no_session_file_uses_the_default() {
        let view = view_of(&documented(), None);

        assert_eq!(view.bound, None, "nothing was ever bound");
        assert!(!view.bound_from_session_file);
        assert_eq!(view.bound_origin, None);
        assert_eq!(
            view.default_profile.as_deref(),
            Some("team"),
            "the chat follows the global default"
        );
    }

    #[test]
    fn a_session_file_that_cleared_the_binding_uses_the_default() {
        let view = view_of(&documented(), Some(CLEARED));

        assert_eq!(
            view.bound, None,
            "a cleared binding is the default, never the binding it replaced"
        );
        assert!(!view.bound_from_session_file);
        assert_eq!(view.bound_origin, None);
    }

    #[test]
    fn a_store_that_was_not_answered_is_unavailable_and_adds_nothing() {
        let read = ChatConfigRead {
            profiles: StoreRead::Unread(GetConfigOutcome::Unsupported),
            ..documented()
        };

        let view = view_of(&read, None);

        assert_eq!(
            view.stores.profiles,
            ChatProfileAvailabilityView::Unavailable
        );
        assert!(
            view.profiles.is_empty(),
            "a store that carried no content draws nothing, never an invented profile"
        );
        assert_eq!(view.default_profile, None);
    }

    #[test]
    fn a_store_that_was_never_asked_is_skipped() {
        let read = ChatConfigRead {
            pins: StoreRead::Skipped,
            ..documented()
        };

        let view = view_of(&read, None);

        assert_eq!(
            view.stores.pins,
            ChatProfileAvailabilityView::Skipped,
            "an earlier store got no answer, so this one was not asked: state 10, with no channel error"
        );
        assert_eq!(view.pins, None, "nothing of the pins is known");
        assert_eq!(
            view.stores.profiles,
            ChatProfileAvailabilityView::Read,
            "one store being skipped never hides another"
        );
    }

    #[test]
    fn a_worktree_that_cannot_be_resolved_is_carried_as_its_own_code() {
        let unresolvable: serde_json::Value = serde_json::from_str(
            r#"{
                "store": "pins",
                "scope": "local+repo",
                "readOnly": false,
                "status": "invalid",
                "revision": "sha256:0d19c0b7f0a94c29d5c33a0b1c9e6d21",
                "value": {"resolved": false, "reason": "worktree_unresolved", "invalid": [], "stale": []},
                "layers": [],
                "writeTargets": []
            }"#,
        )
        .expect("the no-worktree answer of the pins store");
        let read = ChatConfigRead {
            pins: pins_read(&unresolvable),
            ..documented()
        };

        let view = view_of(&read, None);

        let pins = view.pins.expect("the pins store answered");
        assert!(!pins.resolved);
        assert!(
            pins.worktree_unresolved,
            "no working directory inside a resolvable Git worktree"
        );
        assert_eq!(pins.reason.as_deref(), Some("worktree_unresolved"));
        assert_eq!(pins.winner, None);
        assert!(pins.layers.is_empty(), "no layer named a profile");
    }

    #[test]
    fn each_named_pin_layer_carries_its_own_mark() {
        let view = view_of(&documented(), None);

        let pins = view.pins.expect("the pins store answered");
        assert!(pins.resolved);
        assert_eq!(
            pins.winner,
            Some(ChatProfilePinLayerView {
                source: "repo".to_owned(),
                status: ChatProfilePinStatusView::Ok,
                profile: Some("team".to_owned()),
                mark: Some(ChatProfilePinMarkView::Winner),
                outranked: false,
                writable: true,
            })
        );
        assert_eq!(
            pins.layers,
            vec![
                ChatProfilePinLayerView {
                    source: "repo".to_owned(),
                    status: ChatProfilePinStatusView::Ok,
                    profile: Some("team".to_owned()),
                    mark: Some(ChatProfilePinMarkView::Winner),
                    outranked: false,
                    writable: true,
                },
                ChatProfilePinLayerView {
                    source: "local".to_owned(),
                    status: ChatProfilePinStatusView::Ok,
                    profile: Some("retired".to_owned()),
                    mark: Some(ChatProfilePinMarkView::Stale),
                    outranked: false,
                    writable: true,
                },
            ],
            "the winner and the layer that names a profile the store dropped"
        );
        assert!(!pins.worktree_unresolved);
    }

    /// One `pins` answer whose two files hold `local` and `repo`, with the value
    /// the owner computes for them.
    fn pins_answer(local: bool, repo: bool, value: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "store": "pins",
            "scope": "local+repo",
            "readOnly": false,
            "status": "ok",
            "revision": "sha256:pins",
            "value": value,
            "layers": [
                {"source": "local", "status": if local { "ok" } else { "missing" }},
                {"source": "repo", "status": if repo { "ok" } else { "missing" }},
            ],
            "writeTargets": [
                {"target": "local", "status": "ok", "writeRevision": "sha256:pin-local"},
                {"target": "repo", "status": "ok", "writeRevision": "sha256:pin-repo"},
            ],
        })
    }

    #[test]
    fn a_layer_with_no_pin_is_a_row_the_editor_can_fill() {
        let answer = pins_answer(
            false,
            true,
            serde_json::json!({
                "resolved": true,
                "winner": {"source": "repo", "profile": "team"},
                "invalid": [],
                "stale": [],
            }),
        );
        let read = ChatConfigRead {
            pins: pins_read(&answer),
            ..documented()
        };

        let pins = view_of(&read, None).pins.expect("the pins store answered");

        let local = pins
            .layers
            .iter()
            .find(|layer| layer.source == "local")
            .expect("a layer with no file is still a row: it is where a pin may be written");
        assert_eq!(local.status, ChatProfilePinStatusView::Missing);
        assert_eq!(local.profile, None, "no file holds no profile");
        assert_eq!(local.mark, None);
        assert!(!local.outranked);
        assert!(local.writable, "its write target is offered here");
    }

    #[test]
    fn a_valid_layer_another_one_outranks_is_drawn_but_claims_no_pin() {
        let answer = pins_answer(
            true,
            true,
            serde_json::json!({
                "resolved": true,
                "winner": {"source": "repo", "profile": "team"},
                "invalid": [],
                "stale": [],
            }),
        );
        let read = ChatConfigRead {
            pins: pins_read(&answer),
            ..documented()
        };

        let pins = view_of(&read, None).pins.expect("the pins store answered");

        let local = pins
            .layers
            .iter()
            .find(|layer| layer.source == "local")
            .expect("the outranked layer is a row too");
        assert_eq!(local.status, ChatProfilePinStatusView::Ok);
        assert_eq!(
            local.profile, None,
            "the value does not report it, so the tab may not name it"
        );
        assert_eq!(local.mark, None, "and it carries no mark");
        assert!(
            local.outranked,
            "the tab says the pin is not reported, instead of claiming it has none"
        );
        assert!(local.writable);
    }

    #[test]
    fn the_session_file_is_read_for_that_chats_own_path() {
        let (files, asked) = recording();
        let store = store();

        let view = view(
            &stored(),
            &documented(),
            Some((&files, store.as_path())),
            Language::En,
        );

        assert_eq!(
            *lock(&asked),
            vec![PathBuf::from("/sessions/a.jsonl")],
            "the chat's own session file, and nothing else"
        );
        assert_eq!(view.bound.as_deref(), Some("team"));
    }

    #[test]
    fn a_session_file_outside_the_store_is_not_read() {
        let (files, asked) = recording();
        let store = store();

        let view = view(
            &ChatId::of_session("/etc/a.jsonl"),
            &documented(),
            Some((&files, store.as_path())),
            Language::En,
        );

        assert!(
            lock(&asked).is_empty(),
            "the seam is never asked for a file outside the sessions store"
        );
        assert_eq!(
            view.bound, None,
            "nothing was read, so the chat uses the default - never an error"
        );
        assert_eq!(view.default_profile.as_deref(), Some("team"));
    }

    #[test]
    fn a_path_that_climbs_out_of_the_store_is_not_read() {
        let (files, asked) = recording();
        let store = store();

        let view = view(
            &ChatId::of_session("/sessions/../etc/a.jsonl"),
            &documented(),
            Some((&files, store.as_path())),
            Language::En,
        );

        assert!(
            lock(&asked).is_empty(),
            "a `..` component is refused by spelling, before the file is touched"
        );
        assert_eq!(view.bound, None);
    }

    #[test]
    fn a_file_of_another_kind_inside_the_store_is_not_read() {
        let (files, asked) = recording();
        let store = store();

        let view = view(
            &ChatId::of_session("/sessions/notes.txt"),
            &documented(),
            Some((&files, store.as_path())),
            Language::En,
        );

        assert!(
            lock(&asked).is_empty(),
            "only the `.jsonl` files the session list enumerates are session files"
        );
        assert_eq!(view.bound, None);
    }

    #[test]
    fn a_windows_style_path_outside_the_store_is_not_read() {
        let (files, asked) = recording();
        let store = store();

        let view = view(
            &ChatId::of_session(r"C:\Users\someone\.pi\agent\sessions\a.jsonl"),
            &documented(),
            Some((&files, store.as_path())),
            Language::En,
        );

        assert!(
            lock(&asked).is_empty(),
            "a drive letter names another place: nothing is asked, on either platform"
        );
        assert_eq!(view.bound, None);
    }

    #[test]
    fn a_fresh_chat_has_no_session_file_to_read() {
        let (files, asked) = recording();
        let store = store();

        let view = view(
            &ChatId::fresh(),
            &documented(),
            Some((&files, store.as_path())),
            Language::En,
        );

        assert!(
            lock(&asked).is_empty(),
            "a new chat has no session file yet, so there is nothing to ask"
        );
        assert_eq!(view.bound, None);
        assert_eq!(view.default_profile.as_deref(), Some("team"));
    }

    #[test]
    fn a_session_file_that_cannot_be_read_uses_the_default() {
        let denied: FileRead =
            Arc::new(|_path: &Path, _language: Language| Err("permission denied".to_owned()));
        let store = store();

        let view = view(
            &stored(),
            &documented(),
            Some((&denied, store.as_path())),
            Language::En,
        );

        assert_eq!(
            view.bound, None,
            "an unreadable file is the default, never an error and never a guess"
        );
        assert!(!view.bound_from_session_file);
    }
}
