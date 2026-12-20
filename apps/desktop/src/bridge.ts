// The thin command layer of the web side: components never call `invoke`
// themselves, they name an intent here and the bridge decides what to send.
//
// A refusal is not thrown back at the view: Rust answers with the current slice
// and the reason reaches the user as `ViewState.workspace_notice` (a folder
// that is gone, a name Windows would not take) or `ViewState.config_notice`
// (what became of the config file) in the next push, which the sidebar draws.

import { commands, type AttachmentView, type D2CliView_Serialize as D2CliView, type SettingsSnapshot_Serialize as SettingsSnapshot, type TerminalActionView, type TerminalShellView, type UiIntent, type UsageView_Serialize as UsageView, type ViewState_Serialize as ViewState, type WhatsNewRead } from './contract/bindings'

/** Sends one user intent; the answer is drawn through the next pushed state. */
export async function dispatchIntent(intent: UiIntent): Promise<void> {
  try {
    await commands.dispatchIntent(intent)
  } catch {
    // The push carries the reason; a failed dispatch leaves the view as it was.
  }
}

/**
 * "Choose an existing folder": the native folder picker, then a new chat in the
 * folder the user picked. A refused or cancelled pick changes nothing.
 */
export async function addWorkspace(): Promise<void> {
  try {
    await commands.addWorkspace()
  } catch {
    // Same as above: `workspace_notice` says why nothing was added.
  }
}

/**
 * The optional D2 CLI's state in Settings (odd/tasks/diagram-tool.md, T4): the
 * bounded `d2 version` probe. `null` when the command could not run at all, so
 * the pane says it could not read it instead of inventing a state.
 */
/**
 * Runs a package command the user typed in Settings: the line is validated and
 * rewritten to gentle-shell by Rust, and its output streams into `update_run`.
 * Answers `null` when accepted, or the error word to draw under the field.
 */
export async function runPackageInstall(line: string): Promise<string | null> {
  try {
    await commands.dispatchIntent({ type: 'RunPackageInstall', data: { line } })
    return null
  } catch (error) {
    return typeof error === 'string' ? error : error instanceof Error ? error.message : String(error)
  }
}

export async function d2CliStatus(): Promise<D2CliView | null> {
  try {
    return await commands.d2CliStatus()
  } catch {
    return null
  }
}

/**
 * Opens a link of a drawn reply in the system browser. The web side only
 * forwards (and refuses an empty or non-web href before calling); Rust decides
 * what it opens, and a refusal is silent here because the shell already told
 * the user nothing happened.
 */
export async function openLink(url: string): Promise<void> {
  try {
    await commands.openLink(url)
  } catch {
    // Rust refuses with a reason that has no drawn home in this slice.
  }
}

/**
 * Opens a local file or folder a reply named, resolved by Rust against the
 * foreground chat's folder when relative (`path_link`). The path is checked and
 * canonicalized by the shell; a refusal is silent here, exactly as `openLink`.
 */
export async function openPath(path: string, folder: string | null): Promise<void> {
  try {
    await commands.openPath(path, folder)
  } catch {
    // The shell refused the path (missing, outside the chat folder, control
    // characters); nothing is drawn for a refusal in this slice.
  }
}

/**
 * Renames one chat (T2): the row sends the session path it was given and the name
 * the user typed in its title, and Rust appends it to the session file. A
 * refused rename - a chat that is working, a blank name, a file the disk would
 * not take - is not thrown back at the view: the next push carries the reason in
 * `ViewState.sessions_notice`.
 */
export async function renameSession(sessionId: string, name: string): Promise<void> {
  try {
    await commands.renameSession(sessionId, name)
  } catch {
    // The push carries the reason; a failed call leaves the title as it was.
  }
}

/**
 * Deletes one chat (T3): the row's confirm dialog sends the session path it named,
 * and this is the only caller, so `confirmed` is always the user's answer in that
 * dialog and never a default. Rust removes that one file and asks for the pass
 * that heals the list. A refusal - a chat that is working, a file that is already
 * gone - is not thrown back at the view: the next push carries the reason in
 * `ViewState.sessions_notice`, and a workspace the delete empties says so in
 * `ViewState.workspace_notice`.
 */
export async function deleteSession(sessionId: string): Promise<void> {
  try {
    await commands.deleteSession(sessionId, true)
  } catch {
    // The push carries the reason; a failed call leaves the file where it is.
  }
}

/**
 * "Create a new folder": Rust validates the name and then asks for the parent
 * folder, so the name can sit behind a picker for minutes; the caller shows a
 * busy state meanwhile. A refusal is not thrown back at the view either: the
 * dialog closes and the next push carries `workspace_notice`.
 */
export async function createWorkspace(name: string): Promise<void> {
  try {
    await commands.createWorkspace(name)
  } catch {
    // Same as above: `workspace_notice` says why no folder was created.
  }
}

/**
 * The file dialog the composer's clip opens (design/composer-dock T4, S3): the
 * paths the human picked, and the empty list for a cancel so nothing changes.
 * `title` is the composer's own word for the dialog, in the language it is drawn
 * in, so one dictionary names both the button and what it opens. A dialog that
 * could not open is the same as a cancel: nothing is attached and nothing is
 * said on top of the line the composer already has.
 */
export async function pickFiles(title: string): Promise<string[]> {
  try {
    const answer = await commands.pickFiles(title)
    // The command answers `ViewState`-style errors in the envelope, so a refusal
    // is the same as a cancel here: nothing is attached.
    return answer.status === 'ok' ? answer.data : []
  } catch {
    return []
  }
}

/**
 * What each path the clip or a drop named is (design/composer-dock T4, R5, R6):
 * an image is handed on to the image command, every other file becomes a chip,
 * and a refused path carries its reason. `folder` is the foreground chat's own
 * working directory, which is what makes a file "outside" it. A call that fails
 * attaches nothing: it is the shell's own command, so a refusal has nothing to
 * say that the composer could draw.
 */
export async function describeAttachments(
  paths: string[],
  folder: string | null,
): Promise<AttachmentView[]> {
  try {
    return await commands.describeAttachments(paths, folder)
  } catch {
    return []
  }
}

/**
 * Attaches the images a drop named: the paths come from Tauri's own drop event,
 * because a browser `File` has no path to give. Nothing but PATHS travel up: Rust
 * reads the files, checks them, and answers with a thumbnail's name and URL in
 * the next push, or with `images_notice` when it refused one.
 */
export async function attachImages(paths: string[]): Promise<void> {
  try {
    await commands.attachImages(paths)
  } catch {
    // The next push carries `images_notice`, the same reason the call carried.
  }
}

/**
 * Pastes the image the clipboard holds (paste-screenshot T2, S1, S3): the bitmap
 * lives in the SYSTEM clipboard, so the page names nothing and only the shell can
 * read it, encode it and attach it to the foreground chat. A clipboard holding
 * text answers nothing and pushes nothing, and the box's own paste is what pastes
 * that text - a paste the shell answered leaves it exactly as it was.
 */
export async function pasteImage(): Promise<void> {
  try {
    await commands.pasteImage()
  } catch {
    // The next push carries what the chat really holds.
  }
}

/**
 * The dismiss of the what's-new modal (S5): it stores the version this run runs
 * as and clears the notes it pushed. It takes no argument on purpose - the page
 * says it put the modal away, and the shell is the one that knows its version -
 * and a failure is silent, because the notes simply come back and the modal is
 * drawn again, which is the right answer to a dismiss that did not land.
 */
export async function storeLastRunVersion(): Promise<void> {
  try {
    await commands.storeLastRunVersion()
  } catch {
    // The next push still carries the notes; the modal comes back.
  }
}

/**
 * The Settings dialog's one read (settings-snapshot): every page's data in one
 * plain object - the theme, the language, the home, the running version, and the
 * three reads that cost something (the sign-ins, the published versions and the
 * subscription usage). The dialog asks for it ONCE per open and every section
 * draws from the answer, so walking the rail reads nothing.
 *
 * `null` is a load that did not answer at all: the dialog keeps drawing what the
 * last push carried, and a section whose own read failed says so INSIDE the
 * object (each section carries its own status), never here.
 */
export async function settingsSnapshot(): Promise<SettingsSnapshot | null> {
  try {
    const answer = await commands.settingsSnapshot()
    // The command answers its refusals in the envelope, so a load that did not
    // run is the same here as one that said nothing: `null`.
    return answer.status === 'ok' ? answer.data : null
  } catch {
    return null
  }
}

/**
 * The Usage view's dedicated read (usage-fast T1, S1): only the shell's usage
 * sources, answered from the bridge's in-memory cache when fresh (`force`
 * bypasses it for "Check again"). `null` is a read that did not answer at all
 * - refused or broken - and the pane keeps the previous reading it held.
 */
export async function usageSnapshot(force: boolean): Promise<UsageView | null> {
  try {
    const answer = await commands.usageSnapshot(force)
    // The command answers its refusals in the envelope, so a read that did not
    // run is the same here as one that said nothing: `null`.
    return answer.status === 'ok' ? answer.data : null
  } catch {
    return null
  }
}

/**
 * "What is new in this version" (settings-redesign T4, S9, D6): the one read on
 * demand of the RUNNING version's notes, so the About pane can open the modal on
 * every run and not only right after an update. It takes no argument - the shell
 * knows which version this run runs as and fetches the notes off the window's
 * thread.
 *
 * The answer says what the pane draws and nothing more: `Shown` means the notes
 * reached `ViewState.whats_new` and the modal is up by itself, so the pane draws
 * NOTHING of its own; `Unavailable(line)` carries the one quiet line it shows
 * instead, already worded in the app's language, and leaves the modal closed.
 * A refusal - the shell closing under the click - is the same as no answer:
 * `null`, and the pane stays as quiet as it was.
 */
export async function showWhatsNew(): Promise<WhatsNewRead | null> {
  try {
    const answer = await commands.showWhatsNew()
    // The command answers its refusals in the envelope, so a read that did not
    // run is the same here as one that said nothing: `null`.
    return answer.status === 'ok' ? answer.data : null
  } catch {
    return null
  }
}

/**
 * The explicit extensions check (packages-status T6, S7): pi's own update check,
 * run once over the chat in front's own child, on a thread of its own and with a
 * deadline long enough for the shell's own refresh. `null` is a call that did not
 * run at all - refused, or broken - and then nothing is pushed.
 *
 * The answer is the slice as it stands, NOT the check: the command returns at
 * once and the result reaches the app as the pushed `updates.packages`, so the
 * caller never waits for it to know whether Settings can be drawn.
 */
export async function checkPackages(): Promise<ViewState | null> {
  try {
    const answer = await commands.checkPackages()
    // The command answers its refusals in the envelope, so a check that did not
    // run is the same here as one that said nothing: `null`.
    return answer.status === 'ok' ? answer.data : null
  } catch {
    return null
  }
}

/**
 * Opens a visible terminal window on one of the jobs the desk does not do
 * itself (0.1.12, S1, S2, T2, T3): the shell's profiles screen, its login or
 * logout, or its own update. Rust resolves the launcher and runs it with the
 * home flags the chats' children get, so the window reads the home the desk is
 * showing. A refusal - no launcher on this machine, no console to open - comes
 * back as the one line the pane draws under its button, so a click that did
 * nothing is never silent.
 */
export async function openTerminal(action: TerminalActionView): Promise<string | null> {
  try {
    const answer = await commands.openTerminal(action)
    return answer.status === 'ok' ? null : answer.error
  } catch (error) {
    return error instanceof Error ? error.message : String(error)
  }
}

/**
 * Takes one attached image away before its send, named by the id the composer
 * drew. Nothing is sent, and a chat that goes away first changes nothing.
 */
export async function removeImage(id: string): Promise<void> {
  try {
    await commands.removeImage(id)
  } catch {
    // The next push carries what the chat really holds.
  }
}

/**
 * The composer's microphone (voice-dictation T2, S1, S3): the five actions of one
 * dictation, each named exactly once.
 *
 * Every one of them is a WRITE toward the chat on screen, and none of them returns
 * the status: the child answers over its own `/gentle:desktop` channel, that answer
 * is folded into the chat's voice state, and the composer draws it from the push
 * that follows. A refused action - a closed run, a chat that went away - is silent
 * here for the same reason: the slice is the truth, and the child's own error code
 * arrives in it.
 */
export async function voiceStatus(): Promise<void> {
  try {
    await commands.voiceStatus()
  } catch {
    // The next push carries the child's own status, or nothing changed.
  }
}

/** Starts the opt-in install the card asked for (S3). */
export async function voiceInstall(): Promise<void> {
  try {
    await commands.voiceInstall()
  } catch {
    // The progress arrives as the child's own events, never from this answer.
  }
}

/** Starts a recording (S1, S4). The audio never crosses this bridge. */
export async function voiceStart(): Promise<void> {
  try {
    await commands.voiceStart()
  } catch {
    // A start that could not run leaves the mic as it was.
  }
}

/** Ends a recording (S5): the transcript follows in the child's own event. */
export async function voiceStop(): Promise<void> {
  try {
    await commands.voiceStop()
  } catch {
    // Same as above: the state, not this call, says what happened.
  }
}

/** Discards a recording (S4): nothing of it becomes text. */
export async function voiceCancel(): Promise<void> {
  try {
    await commands.voiceCancel()
  } catch {
    // The next push carries the child's own state.
  }
}

/**
 * Starts one Terminal panel PTY session (embedded-terminal T2): the folder and
 * tab/session id reach the PTY backend, which streams base64 output and exit
 * notices as typed events and answers whether the shell started. `shell` is the
 * Terminal shell preference (settings-improvements T1); `null` keeps Auto.
 */
export async function startTerminal(folder: string, sessionId: string, cols: number, rows: number, shell: TerminalShellView | null = null): Promise<{ ok: true; shell: string } | { ok: false; error: string }> {
  try {
    // With no preference, send no shell (an undefined key is dropped from the
    // invoke payload) so callers keep the previous Auto request shape.
    const answer =
      shell === null
        ? await commands.terminalStart(folder, sessionId, cols, rows, undefined as unknown as TerminalShellView)
        : await commands.terminalStart(folder, sessionId, cols, rows, shell)
    if (answer.status === 'ok') return { ok: true, shell: answer.data.shell }
    return { ok: false, error: answer.error }
  } catch (error) {
    return { ok: false, error: error instanceof Error ? error.message : String(error) }
  }
}

/** Sends keystrokes or pasted text to a terminal's PTY. */
export async function writeTerminal(sessionId: string, data: string): Promise<void> {
  try {
    await commands.terminalWrite(sessionId, data)
  } catch {
    // The session may have exited already; the exit event is the truth.
  }
}

/** Tells the PTY the terminal's new grid size. */
export async function resizeTerminal(sessionId: string, cols: number, rows: number): Promise<void> {
  try {
    await commands.terminalResize(sessionId, cols, rows)
  } catch {
    // Already closed: nothing to resize.
  }
}

/** Kills one terminal's shell tree; a session already gone is a quiet no-op. */
export async function closeTerminal(sessionId: string): Promise<void> {
  try {
    await commands.terminalClose(sessionId)
  } catch {
    // Already exited or gone.
  }
}
