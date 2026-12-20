// The open chat's chrome, taken from the same pushed `ViewState` the sidebar and
// the thread read (S2). Rust owns the state; this module only picks the three
// slices the main area draws around the thread:
//
// - the header's title, which is Rust's `foreground_title` (the stored
//   session's own title, "New chat" for a chat with no session file yet);
// - the mark the foreground chat's activity calls for, which is what decides
//   Send, Stop and the disabled composer's reason (S6: the rule itself lives in
//   Rust, `crates/runtime`, and arrives here as plain data);
// - the notices, unchanged and in the order Rust keeps them, every level drawn;
// - the foreground chat's helpers: the counters line and the cards the panel
//   draws, the selection the reducer keeps for it, and the thread that
//   selection opens (T7b-2);
// - that chat's status panel (status-panel S4-S7), the four sections its child
//   answered, which the right-hand panel draws beside the chat;
// - the first pending dialog of that chat, one at a time, which the dialogs
//   slice draws as a modal;
// - the images the chat holds and the line that says why a drop was refused,
//   which are the shell's own: it reads the files, so it is what answers with a
//   thumbnail's URL or with a refusal (S1, S4);
// - the folder the chat runs in (design/composer-dock S2, R4): Rust projects its
//   working directory as the last segment plus the whole path, and the
//   composer's chip draws the name with the path in the hover;
// - the branch that folder is on (design/composer-dock S2, R3, R4): the shell
//   reads it once per working directory and the chip draws it after the folder,
//   or not at all when there is no repository to name;
// - the run's one fatal failure, which belongs to no chat and outlives all of
//   them: a launcher that cannot be resolved means no chat can start at all;
// - the notes of the version this run follows, which the what's-new modal draws
//   (S4): they belong to the run too, so they are read whatever chat is open;
// - that chat's profile view, which the Profile tab draws (profiles-editor T2c):
//   Rust projects it only while its chat is the foreground one, and the tab reads
//   it fresh when it opens (L13);
// - view A's data, which the welcome screen draws (welcome-screen T2): Rust sends
//   it ONLY while no chat is in the foreground, so it is carried as it arrives and
//   compared by value - every push rebuilds it, a text delta included.
//
// No chat open draws no chat chrome at all: a push that carries a title, a
// notice or a dialog for a chat that is already gone must not leave a header
// behind. The fatal bar is the exception, because it is not about a chat.

import type {
  BranchView,
  ChatActivityMark,
  ChatProfileView_Serialize as ChatProfileView,
  ContextUsageView_Serialize as ContextUsageView,
  DialogView,
  FolderView,
  ImageView,
  HelperThreadView as HelperThreadView,
  HelpersView_Serialize as HelpersView,
  ModelChipView_Serialize as ModelChipView,
  NoticeView,
  PanelView_Serialize as PanelView,
  QueuedPromptView,
  SessionModeView_Serialize as SessionModeView,
  UpdatesView_Serialize as UpdatesView,
  ShellView,
  ViewState_Serialize as ViewState,
  VoiceView_Serialize as VoiceView,
  WelcomeView_Serialize as WelcomeView,
  WhatsNewView,
} from '../contract/bindings'
import { createSessionsStore, type SessionsStore } from '../sessions/store'
import { appPrefsOf, DEFAULT_APP_PREFS, type AppPrefsView } from './prefs'
import { NO_SHELL, sameImages, sameNotices, samePanel, sameShell, sameSlice, sameVoice, sameWelcome } from './same'

/** What the main area can draw around the thread right now. */
export type ChatViewState = {
  /** The foreground chat, or `null` while no chat is open. */
  chat: string | null
  /** Whether Rust still marks the foreground chat as a new chat with no row of
   * its own (new-chat-hero S1, S2): carried through the rekey, dropped on the
   * first own row. `false` while no chat is open. */
  fresh: boolean
  /** The header's title, or `null` while no chat is open. */
  title: string | null
  /** That chat's mark, or `null` when it is idle (or no chat is open). */
  mark: ChatActivityMark | null
  /** Every notice Rust pushes, oldest first, with its level and its one action. */
  notices: NoticeView[]
  /** The foreground chat's helpers panel, or `null` while no chat is open. */
  helpers: HelpersView | null
  /** The helper card the reducer selected, or `null` for the list itself. */
  selectedHelper: string | null
  /** The selected helper's thread, or `null` while no thread is open. */
  helperThread: HelperThreadView | null
  /** The foreground chat's status panel (status-panel S4-S7): the four sections
   * its child answered, each absent until it does. `null` while no chat is open,
   * and every section of it absent for a child that does not serve the panel. */
  panel: PanelView | null
  /** The first dialog that chat's extension is waiting on, or `null`. */
  dialog: DialogView | null
  /** The images the foreground chat holds, waiting for its send. */
  images: ImageView[]
  /** Why the last drop was refused, or `null`. */
  imagesNotice: string | null
  /** The foreground chat's waiting prompts above the composer, FIFO. */
  queued: QueuedPromptView[]
  /** What the composer's model chip shows (0.1.11): the child's truth, never
   * the page's guess. */
  modelChip: ModelChipView | null
  /** How full this chat's context is (0.1.12, S5): pi's own reading, every
   * field null when there is none. `null` while no chat is open. */
  contextUsage: ContextUsageView | null
  /** The folder this chat runs in (design/composer-dock S2, R4): the last
   * segment of its working directory and the whole path, `null` for a chat whose
   * session is not listed yet - absent, never a placeholder. */
  folder: FolderView | null
  /** The branch that folder is on (design/composer-dock S2, R3, R4): its name
   * and the directory it was read from, `null` whenever there is no branch to
   * draw - no repository, a bare one, no git on this machine, or an answer that
   * has not landed yet. `null` draws no chip at all (R3). */
  branch: BranchView | null
  /** The profile view the shell holds for this chat (profiles-editor T2c), or
   * `null` until a read answered and after a chat closes. */
  chatProfile: ChatProfileView | null
  /** The foreground chat's voice state (voice-dictation T2, S2), as the child
   * answered and pushed it: whether the local dictation model is installed, an
   * install's progress, whether it is recording or transcribing, the last failure's
   * code and the one-shot transcript. `null` for a child that said nothing about
   * voice - which is not the same as one that said "not installed". */
  voice: VoiceView | null
  /** The session permission mode of this chat (composer-dock T3c): the mode its
   * own child reported, the refusal of the last attempt that wrote nothing and
   * the count of answered writes. `null` until an exchange answers, which is
   * exactly when the status row draws no control at all. */
  sessionMode: SessionModeView | null
  /** The run's fatal launcher failure, or `null`; not about any one chat. */
  fatal: string | null
  /** The notes of the version this run follows, or `null`; not about a chat. */
  whatsNew: WhatsNewView | null
  /** What the app found about pi and what was chosen; not about any one chat. */
  shell: ShellView
  /** The Terminal and Files/Editor preferences the app holds, live. */
  prefs: AppPrefsView
  /** The updates the shell reports, for the right rail's Settings dot. */
  updates: UpdatesView | null
  /** View A's data (welcome-screen T2): the workspace worked in last, its recent
   * chats and the other workspaces, or `null` before the first push and while a
   * chat is in the foreground (Rust sends it only when none is). */
  welcome: WelcomeView | null
}

export type ChatView = {
  get(): ChatViewState
  subscribe(listener: (state: ChatViewState) => void): () => void
  /** Settles once the first read and the subscription have been attempted. */
  ready: Promise<void>
  dispose(): void
}

export type ChatViewDeps = { store?: SessionsStore }

/** The one empty notice list, so "no notices" never looks like a new push. */
const NO_NOTICES: NoticeView[] = []

/** The one empty image list, for the same reason. */
const NO_IMAGES: ImageView[] = []

/** The one empty queued list, for the same reason. */
const NO_QUEUED: QueuedPromptView[] = []

/** Every slice of a chat view with no chat in the foreground. */
const EMPTY_CHROME: ChatViewState = {
  chat: null,
  fresh: false,
  title: null,
  mark: null,
  notices: NO_NOTICES,
  helpers: null,
  selectedHelper: null,
  helperThread: null,
  panel: null,
  dialog: null,
  images: NO_IMAGES,
  imagesNotice: null,
  queued: NO_QUEUED,
  modelChip: null,
  contextUsage: null,
  folder: null,
  branch: null,
  chatProfile: null,
  sessionMode: null,
  voice: null,
  fatal: null,
  whatsNew: null,
  shell: NO_SHELL,
  prefs: DEFAULT_APP_PREFS,
  updates: null,
  welcome: null,
}

/** The slice of `view` the main area's chrome draws. */
export function chatOf(view: ViewState | null): ChatViewState {
  const chat = view?.foreground_chat ?? null
  // The fatal bar is the run's, so it is read whatever chat is open.
  const fatal = view?.fatal ?? null
  // So is what the app found about the shell: it is not about a chat either.
  const shell = view?.shell ?? NO_SHELL
  // And so are the notes of the version this run follows, which the modal draws.
  const whatsNew = view?.whats_new ?? null
  // View A's slice travels as it arrives: Rust sends it only while no chat is in
  // the foreground, which is the one state the welcome screen is drawn in.
  const prefs = appPrefsOf(view)
  if (chat === null) {
    return { ...EMPTY_CHROME, fatal, whatsNew, shell, prefs, welcome: view?.welcome ?? null }
  }
  return {
    chat,
    fresh: view?.foreground_fresh === true,
    title: view?.foreground_title ?? null,
    mark: markOf(view, chat),
    notices: view?.notices ?? NO_NOTICES,
    helpers: view?.helpers ?? null,
    selectedHelper: view?.selected_helper ?? null,
    helperThread: view?.helper_thread ?? null,
    panel: view?.panel ?? null,
    dialog: view?.dialog ?? null,
    images: view?.images ?? NO_IMAGES,
    imagesNotice: view?.images_notice ?? null,
    queued: view?.queued_prompts ?? NO_QUEUED,
    modelChip: view?.model_chip ?? null,
    contextUsage: view?.context_usage ?? null,
    folder: view?.foreground_folder ?? null,
    branch: view?.foreground_branch ?? null,
    chatProfile: view?.chat_profile ?? null,
    sessionMode: view?.session_mode ?? null,
    voice: view?.voice ?? null,
    fatal,
    whatsNew,
    shell,
    prefs,
    updates: view?.updates ?? null,
    welcome: view?.welcome ?? null,
  }
}

/**
 * Whether two pushes say the same about the session mode. By value, because the
 * shell builds the slice afresh on every push and it is three plain fields
 * (composer-dock T3c).
 */
function sameQueued(a: QueuedPromptView[], b: QueuedPromptView[]): boolean {
  if (a.length !== b.length) return false
  return a.every((item, index) => item.id === b[index].id && item.text === b[index].text)
}

function sameSessionMode(a: SessionModeView | null, b: SessionModeView | null): boolean {
  if (a === null || b === null) return a === b
  return a.mode === b.mode && a.refusal === b.refusal && a.attempt === b.attempt
}

/**
 * The mark of one chat: only the chats that are not idle are listed, so a chat
 * the list does not name is idle. An activity name the contract does not carry
 * draws nothing rather than a wrong mark.
 */
function markOf(view: ViewState | null, chat: string): ChatActivityMark | null {
  return view?.activity.find((entry) => entry.chat_id === chat)?.activity ?? null
}

/**
 * Starts the view. The first answer arrives through `subscribe`, so a component
 * that binds to it draws a value from the first render, never `undefined`.
 */
export function createChatView(deps: ChatViewDeps = {}): ChatView {
  const store = deps.store ?? createSessionsStore()
  let state: ChatViewState = { ...EMPTY_CHROME, notices: [], images: [] }
  const listeners = new Set<(state: ChatViewState) => void>()

  function emit(next: ChatViewState): void {
    state = next
    for (const listener of [...listeners]) listener(state)
  }

  const stop = store.subscribe((view) => {
    const next = chatOf(view)
    // A push that moves none of these slices changes nothing here. Rust rebuilds
    // the slices on every push, so the lists and small views compare by value
    // (stream-perf S7): a delta that leaves the chrome alone emits nothing.
    if (
      next.chat === state.chat &&
      next.fresh === state.fresh &&
      next.title === state.title &&
      next.mark === state.mark &&
      sameNotices(next.notices, state.notices) &&
      sameSlice(next.helpers, state.helpers) &&
      next.selectedHelper === state.selectedHelper &&
      sameSlice(next.helperThread, state.helperThread) &&
      samePanel(next.panel, state.panel) &&
      sameSlice(next.dialog, state.dialog) &&
      sameImages(next.images, state.images) &&
      next.imagesNotice === state.imagesNotice &&
      sameQueued(next.queued, state.queued) &&
      sameSlice(next.modelChip, state.modelChip) &&
      sameSlice(next.contextUsage, state.contextUsage) &&
      sameSlice(next.folder, state.folder) &&
      sameSlice(next.branch, state.branch) &&
      sameSlice(next.chatProfile, state.chatProfile) &&
      sameSessionMode(next.sessionMode, state.sessionMode) &&
      sameVoice(next.voice, state.voice) &&
      next.fatal === state.fatal &&
      sameSlice(next.whatsNew, state.whatsNew) &&
      sameShell(next.shell, state.shell) &&
      sameSlice(next.prefs, state.prefs) &&
      sameSlice(next.updates, state.updates) &&
      sameWelcome(next.welcome, state.welcome)
    ) {
      return
    }
    emit(next)
  })

  function subscribe(listener: (state: ChatViewState) => void): () => void {
    listeners.add(listener)
    listener(state)
    return () => {
      listeners.delete(listener)
    }
  }

  function dispose(): void {
    stop()
    store.dispose()
    listeners.clear()
  }

  return { get: () => state, subscribe, ready: store.ready, dispose }
}
