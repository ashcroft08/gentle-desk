// The phone's PWA fixtures (phone-access S5): what the three snapshots carry, typed
// from the contract the server generates (`src/phone/contract.ts`), so a screen
// test can state a shape the Rust side really publishes.
//
// The values are the artboard's own (design/phone-access/02-pwa.html): four chats
// in four states, a chat with a workspace and a model, an agent running and one
// finished. Nothing here is a rule - a test that cares about a rule asks the
// module that owns it.

import type {
  ChatItemView_Serialize as ChatItem,
  DialogView_Serialize,
  HelperThreadItemView_Serialize as HelperItem,
  PhoneAgentThreadView_Serialize,
  PhoneAgentView_Serialize as Agent,
  PhoneAgentsView_Serialize as Agents,
  PhoneChatDetailView_Serialize,
  PhoneChatView_Serialize as Chat,
  PhoneChromeView,
  PhoneInboxView_Serialize,
  PhoneSavedChatView_Serialize as SavedRow,
  PhoneSavedThreadView_Serialize,
  PhoneSavedView_Serialize,
  PhoneTranscriptStateView,
  PhoneWorkspaceView,
  ToolCallItemView_Serialize as Tool,
} from '../../src/phone/contract'

/** The desktop's look and words, as every snapshot carries them. */
export function chrome(over: Partial<PhoneChromeView> = {}): PhoneChromeView {
  return { language: 'es', theme: 'dark', ...over }
}

/** The opaque workspace id the fixture's chat belongs to (phone-sessions S8): a
 *  shaped name, never a path, so a test that filters by it has something real to
 *  use and nothing of the machine's to leak. */
export const WORKSPACE_ID = '4f2a9c1e5b7d8a3f6c0e2d4b8a1f9c7e'

/** One chat row, with the artboard's own values unless a test says otherwise. */
export function chat(id: string, over: Partial<Chat> = {}): Chat {
  return {
    id,
    title: `${id} chat`,
    workspace: 'gentle-desk',
    workspace_id: WORKSPACE_ID,
    model: 'Claude Sonnet 5.5',
    mark: 'Idle',
    foreground: false,
    preview: 'the last thing it said',
    age_ms: 2 * 60 * 1000,
    agents: 0,
    agents_running: 0,
    ...over,
  }
}

/** An inbox with `chats`, and a total a test may make larger than the list. */
export function inbox(chats: Chat[], over: Partial<PhoneInboxView_Serialize> = {}): PhoneInboxView_Serialize {
  return { at_ms: 1_765_000_000_000, total: chats.length, chats, chrome: chrome(), ...over }
}

/** One agent card: the panel's row plus the child's own clock. */
export function agent(id: string, over: Partial<Agent> = {}): Agent {
  const status = over.status ?? 'Running'
  return {
    id,
    title: `${id} job`,
    agent: 'gentle-ai-verify',
    status,
    // The child's own word for the status, spelled as the runtime spells it.
    status_label: status.toLowerCase(),
    turns: 4,
    tool_calls: 12,
    last_step: 'bash \u00b7 netstat -ano',
    error: null,
    started_at: 1_765_000_000_000,
    ended_at: null,
    ...over,
  }
}

/** A chat's agents, with the counters line the panel draws. */
export function agents(rows: Agent[], over: Partial<Agents> = {}): Agents {
  return {
    summary_line: `${rows.length} agents`,
    running: rows.filter((row) => row.status === 'Running').length,
    queued: 0,
    waiting: 0,
    finished: rows.filter((row) => row.status === 'Done').length,
    total: rows.length,
    started_at: 1_765_000_000_000,
    ended_at: null,
    rows,
    ...over,
  }
}

/** One chat screen's snapshot. */
export function detail(
  row: Chat,
  over: Partial<PhoneChatDetailView_Serialize> = {},
): PhoneChatDetailView_Serialize {
  return {
    at_ms: 1_765_000_000_000,
    chat: row,
    working: false,
    items: [],
    dropped: 0,
    dialog: null,
    dialogs: 0,
    agents: agents([]),
    chrome: chrome(),
    ...over,
  }
}

/** A user or assistant message row. */
export function message(id: string, role: 'User' | 'Assistant', text: string): ChatItem {
  return {
    kind: 'Message',
    data: { id, role, text, streaming: false, error: null, images: [] },
  }
}

/** One tool call row: a bash call that finished, unless a test says otherwise. */
export function tool(id: string, over: Partial<Tool> = {}): ChatItem {
  return {
    kind: 'Tool',
    data: {
      id,
      tool_name: 'bash',
      args: { command: 'cargo test -p gentle-core' },
      partial_result: null,
      result: { output: 'test result: ok. 463 passed; 0 failed' },
      is_error: false,
      running: false,
      duration_ms: 12_400,
      truncated: false,
      dropped: false,
      ...over,
    },
  }
}

/** One reasoning row. */
export function thought(id: string, text = 'thinking it through'): ChatItem {
  return { kind: 'Thinking', data: { id, text, streaming: false, duration_ms: 3_000 } }
}

/** One agent's thread, with the card the header writes its meta from. */
export function agentThread(
  id: string,
  items: HelperItem[] = [],
  over: Partial<PhoneAgentThreadView_Serialize> = {},
): PhoneAgentThreadView_Serialize {
  return {
    at_ms: 1_765_000_000_000,
    chat_id: 'chat-one',
    thread: {
      id,
      title: 'READ-ONLY DIAGNOSIS',
      agent: 'gentle-ai-verify',
      status: 'Running',
      status_label: 'running',
      prompt: 'READ-ONLY DIAGNOSIS. Do not edit files, install anything.',
      prompt_cut: false,
      dropped: 0,
      items,
    },
    // The agent's own card, the same value the agents screen draws for it: the
    // header's meta is this row's counts and clock, never a second derivation.
    agent: agent(id),
    chrome: chrome(),
    ...over,
  }
}

// ------------------------------------------------------ the history's rows
//
// The stored sessions the phone lists and reads (phone-sessions S1, S2, S8): the
// values are the approved artboard's own (design/phone-sessions/01-saved.html,
// screens A2, B and G2). Nothing here is a rule - a test that cares about one
// asks the module that owns it.

/** One history row: the title the sidebar cut, the workspace LABEL, never a path. */
export function savedRow(id: string, over: Partial<SavedRow> = {}): SavedRow {
  return {
    id,
    title: `session ${id}`,
    workspace: 'gentle-desk',
    message_count: 41,
    age_ms: 3 * 24 * 60 * 60 * 1000,
    ...over,
  }
}

/** One workspace chip the saved list carries: the opaque id and the label. */
export function savedWorkspace(
  id: string,
  label: string,
  over: Partial<PhoneWorkspaceView> = {},
): PhoneWorkspaceView {
  return { id, label, count: 1, ...over }
}

/** The saved list as one snapshot carries it, bounded or not. */
export function savedView(
  rows: SavedRow[],
  over: Partial<PhoneSavedView_Serialize> = {},
): PhoneSavedView_Serialize {
  return {
    at_ms: 1_765_000_000_000,
    total: rows.length,
    rows,
    workspaces: [],
    chrome: chrome(),
    ...over,
  }
}

/** One stored session's READ-ONLY transcript, `Ready` unless a test says otherwise. */
export function savedThread(
  row: SavedRow,
  over: Partial<PhoneSavedThreadView_Serialize> = {},
): PhoneSavedThreadView_Serialize {
  return {
    at_ms: 1_765_000_000_000,
    chat: row,
    state: 'Ready' satisfies PhoneTranscriptStateView,
    items: [],
    dropped: 0,
    chrome: chrome(),
    ...over,
  }
}

// ------------------------------------------------------- the pending questions
//
// The four shapes the chat snapshot's `dialog` carries (phone-access S6 P2,
// artboard design/phone-access/03-pwa-actions.html: G and G2). The values are the
// artboard's own, and each factory answers ONE variant, so a test of one kind
// cannot accidentally read another.

/** A select: one button per option, in the extension's own order. */
export function selectDialog(
  over: Partial<Extract<DialogView_Serialize, { kind: 'Select' }>> = {},
): Extract<DialogView_Serialize, { kind: 'Select' }> {
  return {
    kind: 'Select',
    id: 'dlg-select',
    title: '¿Marco Sí o No en QA Tester RU?',
    options: ['Sí, por las pruebas de la tesis', 'No, lo estricto'],
    ...over,
  }
}

/** A confirm: the question, its message, and iced's Yes / No. */
export function confirmDialog(
  over: Partial<Extract<DialogView_Serialize, { kind: 'Confirm' }>> = {},
): Extract<DialogView_Serialize, { kind: 'Confirm' }> {
  return {
    kind: 'Confirm',
    id: 'dlg-confirm',
    title: '¿Borro los 3 borradores viejos?',
    message: 'No se puede deshacer.',
    ...over,
  }
}

/** An input: one line of text, with the hint an empty field shows. */
export function inputDialog(
  over: Partial<Extract<DialogView_Serialize, { kind: 'Input' }>> = {},
): Extract<DialogView_Serialize, { kind: 'Input' }> {
  return {
    kind: 'Input',
    id: 'dlg-input',
    title: 'Nombre del nuevo perfil',
    placeholder: 'mi-perfil-rapido',
    ...over,
  }
}

/** An editor: a long text, prefilled with what the extension proposes. */
export function editorDialog(
  over: Partial<Extract<DialogView_Serialize, { kind: 'Editor' }>> = {},
): Extract<DialogView_Serialize, { kind: 'Editor' }> {
  return {
    kind: 'Editor',
    id: 'dlg-editor',
    title: 'Revisá el mensaje del commit',
    prefill: 'fix(phone): the composer sends\n\nIt goes to this chat.',
    ...over,
  }
}
