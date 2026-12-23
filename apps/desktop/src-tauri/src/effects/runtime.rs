//! The real executor: the app's per-chat commands against `gentle-runtime`.
//!
//! The chat host is built on the FIRST command that needs it, never at startup:
//! a window where nobody opens a chat resolves no launcher and starts no
//! process. `gentle_runtime::startup::start()` is deliberately not used - it
//! also brings up the session index, the watcher and the first refresh pass,
//! which are other slices - so the three parts a chat host needs are assembled
//! here, from the same public pieces the runtime's startup uses.
//!
//! Child events are NOT handled here: the tagged stream is handed to
//! [`EventPump`] the moment the host is built, and the pump's own thread turns
//! them into reducer inputs and pushes the slice. Nothing else reads it.

use std::ffi::OsString;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use gentle_app::ChatCommand;
use gentle_backend::chat_host::{
    ChatHost, Clock, Limits, ProcessSpawner, Spawner, SystemClock, TaggedEvent,
};
use gentle_backend::home::{with_home_flag, HomeEnv};
use gentle_backend::launcher::{self, LauncherEnv};
use gentle_core::i18n::{messages, Language};
use gentle_core::rpc::permission::{PermissionOutcome, SessionMode};
use gentle_core::rpc::NoAnswer;
use gentle_runtime::chat_runtime::{
    ChatAgentWrite, ChatChainWrite, ChatConfigRead, ChatControlledWrite, ChatManageWrite,
    ChatModeWrite, ChatNewChainWrite, ChatNewProfileWrite, ChatPinWrite, ChatProfileApply,
    ChatRuntime, Outcome,
};

use super::ChatExecutor;
use crate::bridge::AppStateHolder;
use crate::close::closing;
use crate::events::EventPump;
use crate::images;
use crate::pending::PendingFolders;

/// Runs chat commands against the real children, building the host the first
/// time one arrives.
pub struct RuntimeExecutor {
    /// The host, built once. `Err` keeps the run's fatal message, so every
    /// later command answers the same way instead of retrying a broken launcher
    /// on each click.
    runtime: OnceLock<Result<Arc<ChatRuntime>, String>>,
    /// Where the child events go: the first build hands it the tagged stream,
    /// which is what starts its thread (the `arm` of startup holds the other
    /// half). This is the lazy start the pump documents.
    pump: Arc<EventPump>,
    /// The folders the workspace intents named, waiting for the open of a chat
    /// (`pending`).
    folders: Arc<PendingFolders>,
    /// Where a launcher that cannot be resolved is reported: the run's one fatal
    /// bar (`bridge::fatal`), which the next push carries.
    holder: Arc<AppStateHolder>,
    /// Set by the close before anything else: from then on no command resolves a
    /// launcher, builds a host or starts a child.
    closed: AtomicBool,
    /// The spawner once the host was built, so the orchestrator mode can reach
    /// the children started from now on (0.1.12, S1, T4): the host holds it as
    /// `Arc<dyn Spawner>`, and this is the same spawner.
    spawner: Mutex<Option<Arc<ProcessSpawner>>>,
    /// The arguments every child is forwarded, when the caller named them
    /// instead of this process's own (`Bridge::with_forwarded_args`). `None` is
    /// the app's rule: the flags this run was started with.
    forwarded_args: Mutex<Option<Vec<OsString>>>,
}

impl RuntimeExecutor {
    pub fn new(
        pump: Arc<EventPump>,
        folders: Arc<PendingFolders>,
        holder: Arc<AppStateHolder>,
    ) -> Self {
        Self {
            runtime: OnceLock::new(),
            pump,
            folders,
            holder,
            closed: AtomicBool::new(false),
            spawner: Mutex::new(None),
            forwarded_args: Mutex::new(None),
        }
    }

    /// Names the arguments every child is started with, instead of this
    /// process's own (see [`Bridge::with_forwarded_args`]
    /// (crate::commands::Bridge::with_forwarded_args)). Set before the first
    /// chat opens: the spawner is built once, on the first command that needs a
    /// child.
    pub fn set_forwarded_args(&self, args: Vec<OsString>) {
        *lock(&self.forwarded_args) = Some(args);
    }

    /// Stops accepting new work: the close flow's first step, and the reason a
    /// command that arrives while shutting down starts nothing.
    pub fn stop_work(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }

    /// Whether new work is refused.
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    /// Stops every live child, through the host's own close path: stdin first,
    /// then its 2 s grace, then the whole process tree. Blocking by design (one
    /// grace period per child that lingers), so the close flow runs it off the
    /// window's thread with its own deadline. A host that was never built has
    /// nothing to stop, and one that failed to build has no children.
    pub fn shutdown(&self) {
        if let Some(Ok(runtime)) = self.runtime.get() {
            runtime.shutdown();
        }
    }

    /// Stops the idle background children, under the host's own window and
    /// protection rules (S7). The shell runs this on its timer.
    ///
    /// Only an already-built host is asked: a run with no chat opened has no
    /// children to reap, and building one just to reap nothing would start the
    /// event thread for no chat at all.
    pub fn reap_idle(&self) {
        if let Some(Ok(runtime)) = self.runtime.get() {
            runtime.reap_idle();
        }
    }

    /// The host, built now if this is the first ask, and its event stream handed
    /// to the pump exactly once.
    fn runtime(&self) -> Result<Arc<ChatRuntime>, String> {
        self.runtime
            .get_or_init(|| match self.build() {
                Ok((runtime, events)) => {
                    let runtime = Arc::new(runtime);
                    self.pump.feed(Arc::clone(&runtime), events);
                    Ok(runtime)
                }
                // A launcher that cannot be resolved makes every chat
                // impossible, so it is the run's fatal bar and not only this
                // chat's notice. Noted once, here, because this resolution is
                // kept: no later command retries a broken launcher.
                Err(message) => {
                    self.holder.note_fatal(message.clone());
                    Err(message)
                }
            })
            .clone()
    }

    /// The host itself, with the spawner this run keeps: building it stores the
    /// spawner, so a later switch reaches the host already running.
    fn build(&self) -> Result<(ChatRuntime, std::sync::mpsc::Receiver<TaggedEvent>), String> {
        let spawner = self.spawner()?;
        let host = ChatHost::with_parts(
            Limits::default(),
            spawner as Arc<dyn Spawner>,
            Arc::new(SystemClock) as Arc<dyn Clock>,
        );
        Ok(ChatRuntime::new(host))
    }

    /// The spawner of this run, built once and remembered.
    ///
    /// It is told no orchestrator mode (profiles-editor T2d): the session-only
    /// switch that used to set `GENTLE_PI_ORCHESTRATOR_MODE` here is gone, so
    /// every child starts on gentle-pi's own default and each profile's
    /// `workflow` is what decides the mode (`profiles.json`, T3-mode). The
    /// spawner's own mode plumbing is kept untouched in
    /// `gentle_backend::chat_host::spawner`; this run simply never arms it.
    fn spawner(&self) -> Result<Arc<ProcessSpawner>, String> {
        let forwarded = lock(&self.forwarded_args).clone();
        let spawner = Arc::new(spawner(self.holder.language(), forwarded)?);
        *lock(&self.spawner) = Some(Arc::clone(&spawner));
        Ok(spawner)
    }
}

impl ChatExecutor for RuntimeExecutor {
    fn execute(&self, command: ChatCommand) -> Outcome {
        // The gate comes first: a command that arrives while the window is
        // closing answers the closing line without resolving a launcher, building
        // a host or starting a child.
        if self.is_closed() {
            return refuse(self.holder.language(), command);
        }
        let folder = match &command {
            // The folder waits until this open runs, which for a new chat is its
            // composer's own ask and never the click that allocated it
            // (welcome-screen T4, R2). A background open consumes it exactly the
            // same way: the chat is ONE chat whether the phone asked for it or
            // the window did, and the folder it was handed is the folder its
            // child starts in.
            ChatCommand::OpenProcess { chat } | ChatCommand::OpenProcessBackground { chat } => {
                self.folders.take(chat.as_str())
            }
            ChatCommand::Send { .. }
            | ChatCommand::CloseProcess { .. }
            | ChatCommand::StopHelper { .. }
            | ChatCommand::ReadChatProfile { .. }
            | ChatCommand::SetChatProfileMode { .. }
            | ChatCommand::SetChatProfileControlledEngineering { .. }
            | ChatCommand::ApplyChatProfile { .. }
            | ChatCommand::SetChatProfileChain { .. }
            | ChatCommand::SetChatProfileAgent { .. }
            | ChatCommand::SetChatProfileNew { .. }
            | ChatCommand::SetChatProfileNewChain { .. }
            | ChatCommand::SetChatProfileRename { .. }
            | ChatCommand::SetChatProfileDuplicate { .. }
            | ChatCommand::SetChatProfileDelete { .. }
            | ChatCommand::SetChatProfilePin { .. }
            | ChatCommand::SessionMode { .. }
            | ChatCommand::SetWorking { .. } => None,
        };
        // The chat's attached images are merged in HERE, beside the folder and
        // never through `crates/app`: `ChatCommand` carries no image, and the
        // prompt that was folded is the one this send is.
        let command = self.with_images(command);
        match self.runtime() {
            Ok(runtime) => runtime.execute_in_language(self.holder.language(), command, folder),
            Err(message) => match command {
                ChatCommand::OpenProcess { chat } | ChatCommand::OpenProcessBackground { chat } => {
                    Outcome::OpenFailed { chat, message }
                }
                ChatCommand::Send { chat, .. } => Outcome::SendFailed { chat, message },
                // A run with no host has no children, so the chat is already
                // closed: the slice needs no failure line for it.
                ChatCommand::CloseProcess { chat } => Outcome::Closed { chat },
                // And no child is no stop: today's behaviour, silently (S7).
                ChatCommand::StopHelper { chat, helper_id } => {
                    Outcome::NotStopped { chat, helper_id }
                }
                // There is no host, so there is no child to ask for the chat's
                // profile configuration: nothing was read and nothing is said.
                ChatCommand::ReadChatProfile { chat } => Outcome::ChatProfile {
                    chat,
                    read: Box::new(ChatConfigRead::unasked()),
                },
                // Nor is there a child to write a profile's mode to: nothing is
                // written, and the page hears the not-connected reason a read of
                // that chat would report (profiles-editor T3-mode).
                ChatCommand::SetChatProfileMode { chat, .. } => unasked_mode(chat),
                ChatCommand::SetChatProfileControlledEngineering { chat, .. } => {
                    unasked_controlled(chat)
                }
                // Nor is there a child to apply a profile to: nothing was
                // applied and nothing is re-read (profiles-editor T3b).
                ChatCommand::ApplyChatProfile { chat, .. } => unasked_apply(chat),
                // Nor is there a child to write a fallback chain to: nothing is
                // written, and the page hears the same not-connected reason
                // (profiles-editor T5).
                ChatCommand::SetChatProfileChain { chat, .. } => unasked_chain(chat),
                // Nor is there a child to write an agent row to: nothing is
                // written, and the page hears the same not-connected reason
                // (profiles-editor T4).
                ChatCommand::SetChatProfileAgent { chat, .. } => unasked_agent(chat),
                // Nor is there a child whose store a new profile could be added
                // to: nothing is written (profile-management T1).
                ChatCommand::SetChatProfileNew { chat, .. } => unasked_new_profile(chat),
                // Nor is there a child whose fallbacks store a new chain could be
                // added to: nothing is written (profile-management T2).
                ChatCommand::SetChatProfileNewChain { chat, .. } => unasked_new_chain(chat),
                // Nor is there a child whose store a profile could be renamed,
                // duplicated or deleted over: nothing is written, and every
                // action answers the not-connected reason at its first write
                // (profile-management T3).
                ChatCommand::SetChatProfileRename { chat, .. } => unasked_rename(chat),
                ChatCommand::SetChatProfileDuplicate { chat, .. } => unasked_duplicate(chat),
                ChatCommand::SetChatProfileDelete { chat, .. } => unasked_delete(chat),
                // Nor is there a child whose worktree a pin could be written to:
                // nothing is written, and the page hears the same reason
                // (profiles-editor T6).
                ChatCommand::SetChatProfilePin { chat, .. } => unasked_pin(chat),
                // Nor is there a child whose session mode a read or a change
                // could reach: nothing is read, nothing is written, and the
                // answer is the not-connected reason (composer-dock T3b, L7).
                ChatCommand::SessionMode { chat, change } => unasked_session_mode(chat, change),
                // There is no host, so there is nothing to protect from and
                // nothing to reap: the mark has no reader in this run.
                ChatCommand::SetWorking { chat, working } => Outcome::Working { chat, working },
            },
        }
    }
}

impl RuntimeExecutor {
    /// The send with the chat's attached images in it, and the same command when
    /// the chat attached nothing.
    ///
    /// Only a real USER PROMPT takes them: every other command to the child (a
    /// dialog's answer) and the shell's internal `/gentle:desktop` control
    /// prompts (panel refresh, voice) leave the chat's images waiting for the
    /// user prompt that follows.
    fn with_images(&self, command: ChatCommand) -> ChatCommand {
        let taken = match &command {
            ChatCommand::Send { chat, rpc }
                if rpc.prompt_text().is_some() && !rpc.is_control_prompt() =>
            {
                let attachments = self.holder.take_images(chat);
                if attachments.is_empty() {
                    None
                } else {
                    Some((chat.clone(), attachments))
                }
            }
            _ => None,
        };
        let Some((chat, attachments)) = taken else {
            return command;
        };
        // Before the merged command is built: the thread draws them from now on,
        // and the composer stops holding them. Bound to the chat's last USER
        // row, so a queued prompt's images attach to the message they were
        // composed with rather than to the reply that ended the previous turn.
        self.holder.note_images_sent_for_prompt(&chat, &attachments);
        images::with_attachments(command, attachments)
    }
}

/// The outcome of a command that arrived after the close: the failed open or
/// failed send the reducer already knows, carrying [`closing`]'s line in the
/// language this run speaks (0.2.0, S3).
fn refuse(language: Language, command: ChatCommand) -> Outcome {
    let message = closing(language);
    match command {
        ChatCommand::OpenProcess { chat } | ChatCommand::OpenProcessBackground { chat } => {
            Outcome::OpenFailed { chat, message }
        }
        ChatCommand::Send { chat, .. } => Outcome::SendFailed { chat, message },
        // The app is going away, and the close flow stops every child: this is
        // the one command that asks for what is already happening.
        ChatCommand::CloseProcess { chat } => Outcome::Closed { chat },
        // A stop that arrives while the window closes changes nothing: the
        // helpers go with their children, and nothing is said (S7).
        ChatCommand::StopHelper { chat, helper_id } => Outcome::NotStopped { chat, helper_id },
        // Nor is there a child left to answer for a chat's profile: the pane
        // keeps what it drew. This arm is the mirror of an unopened chat (T2b-1).
        ChatCommand::ReadChatProfile { chat } => Outcome::ChatProfile {
            chat,
            read: Box::new(ChatConfigRead::unasked()),
        },
        // The window is closing and its children go with it: a mode write that
        // arrives now never reaches a store (profiles-editor T3-mode).
        ChatCommand::SetChatProfileMode { chat, .. } => unasked_mode(chat),
        ChatCommand::SetChatProfileControlledEngineering { chat, .. } => unasked_controlled(chat),
        // Nor does an apply: its child is going away, so nothing is applied and
        // nothing is read (profiles-editor T3b).
        ChatCommand::ApplyChatProfile { chat, .. } => unasked_apply(chat),
        // Nor does a chain write: it is the same store family, the same answer
        // (profiles-editor T5).
        ChatCommand::SetChatProfileChain { chat, .. } => unasked_chain(chat),
        // Nor an agent row: the child whose store it would touch is going away
        // (profiles-editor T4).
        ChatCommand::SetChatProfileAgent { chat, .. } => unasked_agent(chat),
        // Nor a new profile: the child whose store it would be added to is going
        // away (profile-management T1).
        ChatCommand::SetChatProfileNew { chat, .. } => unasked_new_profile(chat),
        // Nor a new chain: the store it would be added to goes with it
        // (profile-management T2).
        ChatCommand::SetChatProfileNewChain { chat, .. } => unasked_new_chain(chat),
        // Nor a rename, a duplicate or a delete: the child whose store they
        // would touch is going away (profile-management T3).
        ChatCommand::SetChatProfileRename { chat, .. } => unasked_rename(chat),
        ChatCommand::SetChatProfileDuplicate { chat, .. } => unasked_duplicate(chat),
        ChatCommand::SetChatProfileDelete { chat, .. } => unasked_delete(chat),
        // Nor a pin write: the child whose worktree it would touch is going away
        // (profiles-editor T6).
        ChatCommand::SetChatProfilePin { chat, .. } => unasked_pin(chat),
        // Nor a session mode: the child that would answer for it is going away,
        // so nothing is read and nothing is written (composer-dock T3b).
        ChatCommand::SessionMode { chat, change } => unasked_session_mode(chat, change),
        // No host is left to mark, and the run that would have read the mark is
        // the one being torn down.
        ChatCommand::SetWorking { chat, working } => Outcome::Working { chat, working },
    }
}

/// The mode save a run with no host - or a window that is closing - answers: no
/// child to ask, so nothing was written and nothing was read.
fn unasked_mode(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatModeWrite::unasked();
    Outcome::ChatMode {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The controlled-engineering save a run with no host - or a window that is
/// closing - answers: no child to ask, so nothing was written and nothing read.
fn unasked_controlled(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatControlledWrite::unasked();
    Outcome::ChatControlled {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The apply a run with no host - or a window that is closing - answers: no
/// child to ask, so no profile was applied and nothing was read (T3b).
fn unasked_apply(chat: gentle_app::ChatId) -> Outcome {
    Outcome::ChatApply {
        chat,
        attempt: Box::new(ChatProfileApply::unasked()),
    }
}

/// The chain save a run with no host - or a window that is closing - answers: no
/// child to ask, so nothing was written and nothing was read.
fn unasked_chain(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatChainWrite::unasked();
    Outcome::ChatChain {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The agent-row save a run with no host - or a window that is closing -
/// answers: no child to ask, so nothing was written and nothing was read (T4).
fn unasked_agent(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatAgentWrite::unasked();
    Outcome::ChatAgent {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The create a run with no host - or a window that is closing - answers: no
/// child to ask, so nothing was written and nothing was read (profile-management
/// T1).
fn unasked_new_profile(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatNewProfileWrite::unasked();
    Outcome::ChatNewProfile {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The new-chain write a run with no host - or a window that is closing -
/// answers: no child to ask, so nothing was written and nothing was read
/// (profile-management T2).
fn unasked_new_chain(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatNewChainWrite::unasked();
    Outcome::ChatNewChain {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The rename a run with no host - or a window that is closing - answers: no
/// child to ask, so nothing was written and nothing was read (profile-management
/// T3).
fn unasked_rename(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatManageWrite::unasked();
    Outcome::ChatProfileRename {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The duplicate a run with no host - or a window that is closing - answers
/// (profile-management T3).
fn unasked_duplicate(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatManageWrite::unasked();
    Outcome::ChatProfileDuplicate {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The delete a run with no host - or a window that is closing - answers
/// (profile-management T3).
fn unasked_delete(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatManageWrite::unasked();
    Outcome::ChatProfileDelete {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The pin write a run with no host - or a window that is closing - answers: no
/// child to ask, so nothing was written and nothing was read (T6).
fn unasked_pin(chat: gentle_app::ChatId) -> Outcome {
    let write = ChatPinWrite::unasked();
    Outcome::ChatPin {
        chat,
        result: write.result,
        read: Box::new(write.read),
    }
}

/// The session-mode answer a run with no host - or a window that is closing -
/// gives: no child to ask, so the not-connected reason is the whole answer, and
/// nothing was written (composer-dock T3b, L7).
fn unasked_session_mode(chat: gentle_app::ChatId, change: Option<SessionMode>) -> Outcome {
    Outcome::SessionMode {
        chat,
        change,
        outcome: PermissionOutcome::NoAnswer(NoAnswer::NotConnected),
    }
}

/// The spawner of one child per chat, with the launcher this run resolves and
/// the arguments this process was started with (a home flag is added when they
/// name none).
fn spawner(language: Language, forwarded: Option<Vec<OsString>>) -> Result<ProcessSpawner, String> {
    let args: Vec<OsString> = with_home_flag(
        forwarded.unwrap_or_else(|| std::env::args_os().skip(1).collect()),
        &HomeEnv::from_process(),
    );
    // The bundled D2 skill rides on every child (odd/tasks/diagram-tool.md, S4):
    // pi advertises it in every chat so diagrams come out as D2 blocks.
    let args = crate::skills::with_bundled_skills(
        args,
        gentle_backend::dirs::data_root().map(|dir| dir.into_os_string()),
    );
    let launcher = launcher::resolve(&LauncherEnv::from_process()).map_err(|error| {
        // Logged once, here: a notice saying "not available" is for the user,
        // the reason is for whoever reads the bridge's output.
        let message = messages::shell_not_available(language);
        eprintln!("{message}: {error}");
        message.to_owned()
    })?;
    Ok(ProcessSpawner::new(launcher).with_args(args))
}

/// A lock that survives a poisoned mutex: a thread that died holding one must
/// not stop every later chat from starting.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gentle_app::{ChatCommand, ChatId, Input, Intent};
    use gentle_core::rpc::{base64, ImageContent, RpcCommand, RpcEvent};

    use super::*;
    use crate::contract::UiIntent;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\none";

    #[test]
    fn a_control_prompt_never_takes_the_images_of_the_released_queued_send() {
        let scratch = tempfile::tempdir().expect("a temp dir outside the worktree");
        let file = scratch.path().join("shot.png");
        std::fs::write(&file, PNG).expect("the scratch image is writable");
        let path = file.to_string_lossy().into_owned();

        let holder = Arc::new(AppStateHolder::default());
        let chat = ChatId::of_session("/sessions/a.jsonl");
        holder.fold_input(Input::Intent(Intent::OpenChat(chat.clone())));
        holder.fold_input(Input::ChatOpened { chat: chat.clone() });
        holder.attach_images(std::slice::from_ref(&path));
        assert_eq!(holder.images().pending(chat.as_str()).len(), 1);

        holder.fold_input(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::AgentStart,
        });
        let (_, queued) = holder.dispatch_commands(UiIntent::SendPrompt {
            text: "mirá esto".into(),
        });
        assert!(
            queued.is_empty(),
            "the running turn queues the prompt instead of sending it"
        );

        let (_, settled) = holder.fold_event(Input::ChatEvent {
            chat: chat.clone(),
            event: RpcEvent::AgentSettled,
        });
        let send = settled
            .iter()
            .find(|command| {
                matches!(
                    command,
                    ChatCommand::Send { rpc, .. } if rpc.prompt_text() == Some("mirá esto")
                )
            })
            .cloned()
            .expect("the queued prompt is released when the turn settles");
        let control = settled
            .iter()
            .find(|command| {
                matches!(
                    command,
                    ChatCommand::Send { rpc, .. }
                        if rpc
                            .prompt_text()
                            .is_some_and(|text| text.starts_with("/gentle:desktop "))
                )
            })
            .cloned()
            .expect("the settled foreground turn asks its panel over the desktop command");

        let pump = Arc::new(EventPump::new(Arc::clone(&holder)));
        let executor = RuntimeExecutor::new(
            pump,
            Arc::new(PendingFolders::default()),
            Arc::clone(&holder),
        );

        let control_after = executor.with_images(control.clone());
        assert_eq!(
            control_after, control,
            "a control prompt stays plain and never takes the chat's images"
        );
        assert_eq!(
            holder.images().pending(chat.as_str()).len(),
            0,
            "the queued prompt parks its image until the release takes it"
        );
        let ChatCommand::Send {
            rpc: control_rpc, ..
        } = &control_after
        else {
            panic!("a control send stays a send");
        };
        assert!(
            !control_rpc
                .prompt_text()
                .expect("the control prompt has text")
                .contains("Attached image:"),
            "the control prompt carries no attached-image text"
        );

        let send_after = executor.with_images(send);
        assert_eq!(
            send_after,
            ChatCommand::Send {
                chat: chat.clone(),
                rpc: RpcCommand::prompt_with_images(
                    format!("mirá esto\n\nAttached image: {path}"),
                    vec![ImageContent {
                        mime_type: "image/png".to_owned(),
                        data: base64::encode(PNG),
                    }],
                ),
            },
            "the released user prompt carries its pending image"
        );
        assert!(
            holder.images().pending(chat.as_str()).is_empty(),
            "the release leaves no pending images behind"
        );
        assert!(
            holder.view().images.is_empty(),
            "the composer no longer holds the sent image"
        );
    }
}
