//! The recording fake of the chat effects' seam, shared by the effect tests.
//!
//! It answers what a test says and remembers every command it was asked, so the
//! tests name the outcome they are about instead of building one inline. No
//! process, no window, no launcher ever runs here.
#![allow(dead_code)] // each test binary uses one part of it

use std::sync::Mutex;

use gentle_app::{ChatCommand, ChatId};
use gentle_backend::chat_host::Opened;
use gentle_core::rpc::permission::PermissionOutcome;
use gentle_desk_lib::effects::ChatExecutor;
use gentle_runtime::chat_runtime::{
    AgentWriteResult, ChainWriteResult, ChatBindingClear, ChatConfigRead, ChatProfileApply,
    ManageWriteResult, ModeWriteResult, NewChainWriteResult, NewProfileWriteResult, Outcome,
    PinWriteResult,
};

/// A stored session, as the sidebar names one: by its path, before any chat of
/// it exists. The app builds the chat id from it.
pub const SESSION_PATH: &str = "/sessions/a.jsonl";

pub fn stored() -> ChatId {
    ChatId::of_session(SESSION_PATH)
}

/// What the fake answers, named per test. It answers like a host: the answer is
/// about the open, and a send to a chat whose child came up is delivered.
pub enum Answer {
    Sent,
    Started,
    Existing,
    OpenFailed(&'static str),
    /// The chat's child accepted the stop of one helper (helper-stop T3).
    HelperStopped,
    /// No stop happened: no child, an inactive channel, a timeout or a refusal
    /// (helper-stop S7).
    HelperNotStopped,
    /// The chat's own child answered its profile configuration with this read
    /// (profiles-editor T2b-2).
    ChatProfile(Box<ChatConfigRead>),
    /// One profile's orchestration mode was saved (or not) and this is the
    /// configuration the attempt re-read (profiles-editor T3-mode).
    ChatMode(Box<ModeWriteResult>, Box<ChatConfigRead>),
    /// One saved profile was applied over that chat's own child, or the answer is
    /// the screen's dialog / a typed refusal (profiles-editor T3b).
    ChatApply(Box<ChatProfileApply>),
    /// One profile's fallback chain was saved (or not) and this is the
    /// configuration the attempt re-read (profiles-editor T5).
    ChatChain(Box<ChainWriteResult>, Box<ChatConfigRead>),
    /// ONE pin layer of that chat's worktree was written (or not) and this is the
    /// configuration the attempt re-read (profiles-editor T6).
    ChatPin(Box<PinWriteResult>, Box<ChatConfigRead>),
    /// ONE agent row of that chat's profile was saved (or not) and this is the
    /// configuration the attempt re-read (profiles-editor T4).
    ChatAgent(Box<AgentWriteResult>, Box<ChatConfigRead>),
    /// A profile was CREATED in that chat's store (or not) and this is the
    /// configuration the attempt re-read (profile-management T1).
    ChatNewProfile(Box<NewProfileWriteResult>, Box<ChatConfigRead>),
    /// ONE fallback chain was ADDED to a profile (or not) and this is the
    /// configuration the attempt re-read (profile-management T2).
    ChatNewChain(Box<NewChainWriteResult>, Box<ChatConfigRead>),
    /// ONE profile was RENAMED, or the action stopped at one of its three writes,
    /// with the configuration the attempt re-read (profile-management T3).
    ChatRename(Box<ManageWriteResult>, Box<ChatConfigRead>),
    /// ONE profile was DUPLICATED (or not), with the configuration the attempt
    /// re-read (profile-management T3).
    ChatDuplicate(Box<ManageWriteResult>, Box<ChatConfigRead>),
    /// ONE profile was DELETED (or not), with the configuration the attempt
    /// re-read (profile-management T3).
    ChatDelete(Box<ManageWriteResult>, Box<ChatConfigRead>),
    /// ONE profile was chosen as the DEFAULT (or not), with the configuration the
    /// attempt re-read (profile-management T4).
    ChatDefault(Box<ManageWriteResult>, Box<ChatConfigRead>),
    /// This chat's session binding was CLEARED, or the owner's typed answer says
    /// it was not (profile-management T5).
    ChatUnbind(Box<ChatBindingClear>),
    /// The user's Close chat stopped that chat's child, as the host reports it
    /// (profiles-editor T2b-3).
    Closed,
    /// One chat's session permission mode was read, or one change of it was
    /// answered (composer-dock T3b, L7).
    SessionMode(Box<PermissionOutcome>),
}

impl Answer {
    fn of(&self, command: &ChatCommand) -> Outcome {
        let chat = command.chat().clone();
        let opened = |how| Outcome::Opened {
            chat: chat.clone(),
            how,
        };
        match (self, command) {
            (Self::OpenFailed(message), ChatCommand::OpenProcess { .. }) => Outcome::OpenFailed {
                chat,
                message: (*message).to_owned(),
            },
            (Self::OpenFailed(message), ChatCommand::Send { .. }) => Outcome::SendFailed {
                chat,
                message: (*message).to_owned(),
            },
            (Self::Started, ChatCommand::OpenProcess { .. }) => opened(Opened::Started),
            (Self::Existing, ChatCommand::OpenProcess { .. }) => opened(Opened::Existing),
            (
                Self::HelperStopped,
                ChatCommand::StopHelper {
                    helper_id: stopped, ..
                },
            ) => Outcome::Stopped {
                chat,
                helper_id: stopped.clone(),
            },
            (
                Self::HelperNotStopped,
                ChatCommand::StopHelper {
                    helper_id: stopped, ..
                },
            ) => Outcome::NotStopped {
                chat,
                helper_id: stopped.clone(),
            },
            (Self::ChatProfile(read), ChatCommand::ReadChatProfile { .. }) => {
                Outcome::ChatProfile {
                    chat,
                    read: read.clone(),
                }
            }
            (Self::ChatMode(result, read), ChatCommand::SetChatProfileMode { .. }) => {
                Outcome::ChatMode {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatApply(attempt), ChatCommand::ApplyChatProfile { .. }) => {
                Outcome::ChatApply {
                    chat,
                    attempt: attempt.clone(),
                }
            }
            (Self::ChatChain(result, read), ChatCommand::SetChatProfileChain { .. }) => {
                Outcome::ChatChain {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatPin(result, read), ChatCommand::SetChatProfilePin { .. }) => {
                Outcome::ChatPin {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatAgent(result, read), ChatCommand::SetChatProfileAgent { .. }) => {
                Outcome::ChatAgent {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatNewProfile(result, read), ChatCommand::SetChatProfileNew { .. }) => {
                Outcome::ChatNewProfile {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatNewChain(result, read), ChatCommand::SetChatProfileNewChain { .. }) => {
                Outcome::ChatNewChain {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatRename(result, read), ChatCommand::SetChatProfileRename { .. }) => {
                Outcome::ChatProfileRename {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatDuplicate(result, read), ChatCommand::SetChatProfileDuplicate { .. }) => {
                Outcome::ChatProfileDuplicate {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatDelete(result, read), ChatCommand::SetChatProfileDelete { .. }) => {
                Outcome::ChatProfileDelete {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatDefault(result, read), ChatCommand::SetChatProfileDefault { .. }) => {
                Outcome::ChatProfileDefault {
                    chat,
                    result: (**result).clone(),
                    read: read.clone(),
                }
            }
            (Self::ChatUnbind(attempt), ChatCommand::ClearChatProfileBinding { .. }) => {
                Outcome::ChatProfileUnbind {
                    chat,
                    attempt: attempt.clone(),
                }
            }
            (Self::Closed, ChatCommand::CloseProcess { .. }) => Outcome::Closed { chat },
            (Self::SessionMode(outcome), ChatCommand::SessionMode { change, .. }) => {
                Outcome::SessionMode {
                    chat,
                    change: *change,
                    outcome: (**outcome).clone(),
                }
            }
            // Sent, and every send after an open: the child took it.
            _ => Outcome::Sent,
        }
    }
}

pub struct Fake {
    answer: Answer,
    asked: Mutex<Vec<ChatCommand>>,
}

impl Fake {
    pub fn answering(answer: Answer) -> Self {
        Self {
            answer,
            asked: Mutex::new(Vec::new()),
        }
    }

    /// Every command the fake was asked, in order.
    pub fn asked(&self) -> Vec<ChatCommand> {
        self.asked.lock().expect("asked mutex").clone()
    }
}

impl ChatExecutor for Fake {
    fn execute(&self, command: ChatCommand) -> Outcome {
        let outcome = self.answer.of(&command);
        self.asked.lock().expect("asked mutex").push(command);
        outcome
    }
}
