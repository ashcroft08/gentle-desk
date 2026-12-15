//! Renaming a chat (T2, D1(a), S4): the shell's side of the one write gentle-desk
//! makes to the user's pi data.
//!
//! It is a COMMAND and not a `UiIntent` variant, for the same reason the two
//! workspace commands are: it waits for a human (the row's title becomes an input
//! and the rename runs when they press Enter) and it writes the disk. A reducer
//! answers in one step; this answers the same [`ViewState`] much later, so it is a
//! command the web side awaits.
//!
//! The append itself lives in [`gentle_backend::session_rename`], which owns pi
//! data access: one `session_info` line, and nothing else about the file changes.
//! What this module adds is the rule that must hold BEFORE that write: a chat
//! whose child is running a turn is not renamed, because the child appends to the
//! same file as the turn runs and two appenders could interleave (the rule D2(b)
//! gives delete). A refusal is a notice, never a crashed command.
//!
//! The write runs on a blocking thread - a file write takes as long as the disk
//! takes - and the pass that reads the new name back is asked for after it, so the
//! row and the header carry the new title on the next push with no path change
//! (S2).
//!
//! Two rules around that write are this module's own:
//!
//! - the working question is asked TWICE, once before the file is read and again
//!   after it, because reading the tail takes time and a turn that starts in that
//!   gap would otherwise have a line written under it. The second read answers the
//!   same refusal as the first.
//! - a rename that HEALS a file (its last line was the dangling entry an older
//!   build appended, see [`Tail::trailing_detached`]) closes that chat's child
//!   through the app's own Close chat: the child loaded the broken chain and holds
//!   no leaf, so its next append would write a new root and detach the history
//!   again. The next use of the chat starts a fresh child that loads the healed
//!   chain - which is exactly what the user does with a chat the bug emptied.

use std::path::Path;
use std::sync::Arc;

use gentle_app::{ChatActivity, ChatId};
use gentle_backend::session_rename::{self, DiskFiles, SessionFiles};
use gentle_core::i18n::{messages, Language};
use tauri::AppHandle;

use crate::bridge::AppStateHolder;
use crate::commands::Bridge;
use crate::contract::ViewState;
use crate::workspace_remove::CloseFirst;

/// The one line a user reads when they asked to rename a chat that is mid-turn,
/// in English: the catalog holds it in both languages and the command uses the
/// language the config carries.
pub const WORKING_CHILD: &str = messages::rename_working_refusal(Language::En);

/// The one line a user reads when the chat they asked to rename has no session
/// file yet: a fresh chat's name first reaches a file when its child stores the
/// session, so there is nothing to append a name to (English form; the catalog
/// holds both languages).
pub const NO_SESSION: &str = messages::rename_no_session_refusal(Language::En);

/// Whether the chat behind a session file has a child that is running a turn right
/// now. The app already knows it (the host's working mark, as the reducer reports
/// it), so this is a seam only to keep the command testable without a child.
pub trait WorkingChats {
    fn is_working(&self, session: &str) -> bool;
}

/// The real answer: the activity the reducer holds for that chat. A chat the app
/// has never heard of is idle, and an idle chat's child appends nothing until the
/// user sends a prompt, so only `Working` refuses the rename.
impl WorkingChats for AppStateHolder {
    fn is_working(&self, session: &str) -> bool {
        self.session_activity(session) == ChatActivity::Working
    }
}

/// What one rename came to: the slice to push, and whether the session file was
/// written - the caller then asks for the pass that reads the new name back.
pub struct Renamed {
    pub view: ViewState,
    pub written: bool,
    /// Whether the file this rename wrote was the dangling one an older build
    /// left: the entry just appended attaches to the last real one, so the
    /// conversation is reachable again and the chat's child was closed to load it.
    pub healed: bool,
}

/// Renames the chat the id `chat` names to `name`, or says why not in the slice.
///
/// The id arrives as the UI holds it, both ways: the chat header sends the
/// `foreground_chat` text (the `session:<path>` form) and a sidebar row sends the
/// bare session path. [`ChatId::session_path_of`] resolves either to the session
/// file, so one write serves both. A chat with no session file yet resolves to
/// nothing: a fresh chat's name first reaches a file when its child stores the
/// session, so the refusal is words instead of an OS error about a path that is
/// not there (`NO_SESSION`).
///
/// The working question is asked TWICE - before the file is read and again after
/// it - because the read takes as long as the disk takes and a turn that starts in
/// that gap must not have this line written under it.
///
/// Answers the slice the user must see either way: a refusal carries its reason in
/// `ViewState.sessions_notice` and leaves the file untouched, and a rename clears
/// whatever refusal was there before. A rename that HEALS a file an older build
/// detached closes the chat's child (`close`), so its next use loads the repaired
/// chain; a rename that heals nothing never touches a child.
pub fn rename(
    holder: &AppStateHolder,
    files: &dyn SessionFiles,
    working: &dyn WorkingChats,
    close: &dyn CloseFirst,
    chat: &str,
    name: &str,
) -> Renamed {
    let Some(session) = ChatId::session_path_of(chat) else {
        let refusal = messages::rename_no_session_refusal(holder.language()).to_owned();
        return refused(holder, refusal);
    };
    if working.is_working(session) {
        let refusal = messages::rename_working_refusal(holder.language()).to_owned();
        return refused(holder, refusal);
    }
    // The name's own refusal comes before the disk is asked anything, and the tail
    // is read here so the working question below can be asked AFTER it.
    let tail = match session_rename::rename_target(files, Path::new(session), name) {
        Ok(tail) => tail,
        Err(error) => return refused(holder, error.to_string()),
    };
    // The rule above answered before the read, and the read takes time: a turn
    // that started in that gap would have this line written under it, so it
    // refuses with the very same words and leaves the file as it is.
    if working.is_working(session) {
        let refusal = messages::rename_working_refusal(holder.language()).to_owned();
        return refused(holder, refusal);
    }
    if let Err(error) = session_rename::append_rename(files, Path::new(session), name, &tail) {
        return refused(holder, error.to_string());
    }
    // A file the old build detached is HEALED by the entry just written, and a
    // child that already loaded it holds no leaf: it is closed through the app's
    // own Close chat (an expected close, never a death), so the chat's next use
    // starts a child that reads the healed chain.
    let healed = tail.trailing_detached;
    holder.clear_sessions_notice();
    if healed {
        close.close(session);
    }
    Renamed {
        view: holder.push_view(),
        written: true,
        healed,
    }
}

/// A rename that wrote nothing: the reason reaches the user as the session notice,
/// the file is untouched and no child is touched either.
fn refused(holder: &AppStateHolder, message: String) -> Renamed {
    Renamed {
        view: holder.note_sessions_problem(message),
        written: false,
        healed: false,
    }
}

/// Renames one chat (S4): the chat id the UI holds - the row's session path or the
/// header's `foreground_chat` text - and the name typed in its title, and the
/// answer is the slice the sidebar draws.
///
/// The write happens off the window's thread. A rename that lands asks the session
/// list for the pass that reads the name back, which is what moves the row and the
/// header; a refusal asks for nothing, because no file changed.
#[tauri::command]
#[specta::specta]
pub async fn rename_session(
    session_id: String,
    name: String,
    bridge: tauri::State<'_, Bridge>,
    // Kept although the push now goes through the bridge's gate (`Bridge::gate`,
    // stream-perf S1): the web side's binding for this command is generated from
    // what it serializes, and the handle is one of Tauri's own arguments, never a
    // payload field.
    _app: AppHandle<tauri::Wry>,
) -> Result<ViewState, String> {
    bridge.accepting_work()?;
    let language = bridge.holder.language();
    let holder = Arc::clone(&bridge.holder);
    let close = bridge.close_first();
    let renamed = tauri::async_runtime::spawn_blocking(move || {
        rename(
            holder.as_ref(),
            &DiskFiles,
            holder.as_ref(),
            &close,
            &session_id,
            &name,
        )
    })
    .await
    .map_err(|error| messages::rename_failed(language, &error.to_string()))?;
    bridge.gate.immediate(&renamed.view)?;
    if renamed.written {
        bridge.sessions.request();
    }
    Ok(renamed.view)
}
