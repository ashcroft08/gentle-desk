// The phone's four actions (phone-access S6 P2, T4; phone-sessions S4): send a
// prompt, stop a turn, answer a question, and open a STORED session as a chat on
// the computer - the whole client side of the closed allowlist the server owns.
//
// Four rules, and they are why this is a module of its own:
//
// - the request is RELATIVE and named exactly as the route is (`api.ts`): the
//   page is served under a secret prefix the user can rotate, and this build
//   cannot know it;
// - the only header written here is the body's own `Content-Type`. The browser
//   adds the same-site evidence (`Origin`, `Sec-Fetch-Site`) itself, and writing
//   an auth header of our own would be a second door into the computer;
// - the ANSWER drives the UI: nothing is shown as done before the server said so,
//   and a refusal is one TYPED value the caller words in the user's own language -
//   never the server's English line, which is for whoever debugs the bridge;
// - a failure never throws. A dropped connection is a value like any other, so a
//   caller has one shape to handle and the typed text is never lost to a reject.

import type { DialogAnswer } from '../../src/contract/bindings'
import type {
  ApplyModeView,
  EditorPrefsView,
  FontSizeView,
  FontView,
  LanguageView,
  NotificationsMode,
  TerminalPrefsView,
  ThemeView,
} from '../../src/phone/contract'
import { bodyOf, failureOf, readAnswer, urlOf } from './act-wire'
import { apiFetch } from './request'
import { validRequest } from './profile/wire'

/** One validated attachment on the new-chat request. */
export interface NewAttachmentPayload {
  kind: 'image' | 'document'
  name: string
  data: string
}

/** One safe-settings action (pwa-parity S11, T13b): the closed set of preference,
 *  push and import writes, each answering `{"ok":true}`. */
export type SettingsRequest =
  | { kind: 'settingsTheme'; theme: ThemeView }
  | { kind: 'settingsFont'; font: FontView; font_size: FontSizeView }
  | { kind: 'settingsLanguage'; language: LanguageView | null }
  | { kind: 'settingsNotifications'; mode: NotificationsMode }
  | { kind: 'settingsTerminal'; prefs: TerminalPrefsView }
  | { kind: 'settingsTerminalReset' }
  | { kind: 'settingsEditor'; prefs: EditorPrefsView }
  | { kind: 'settingsEditorReset' }
  | { kind: 'settingsPush'; enabled: boolean }
  | { kind: 'settingsPushRemove'; id: string }
  | { kind: 'settingsPushTest' }
  | { kind: 'settingsImport'; document: Record<string, unknown> }

/** One action, with everything it needs: the four shapes and no other. */
export type ActRequest =
  | { kind: 'send'; chat: string; text: string }
  | { kind: 'stop'; chat: string }
  | { kind: 'answer'; chat: string; dialog: string; answer: DialogAnswer }
  /** Open one STORED session as a chat on the computer, in the background
   *  (phone-sessions S4): the opaque id a saved row carried, never a path. */
  | { kind: 'continue'; session: string }
  /** One validated attachment the new-chat request carries (phone-polish S7):
   *  the same closed kind, display name and strict base64 as `api/upload`. */
  | {
      kind: 'new'
      workspace: string
      text: string
      attachments?: NewAttachmentPayload[]
      /** The model the new chat starts on (pwa-parity S6), optional. */
      model?: { provider: string; model_id: string }
      /** The thinking level the new chat starts on, optional. */
      effort?: string
    }
  /** Close one open chat (phone-new-chat S5, T3): `force` is the confirm's yes. */
  | { kind: 'close'; chat: string; force: boolean }
  /** Stop the RUNNING agent `agent` of the chat `chat` (pwa-parity S1): the
   *  desktop helper thread bar's stop square, spoken about one chat. The chat
   *  keeps running; an agent that is not running is a clear no-op. */
  | { kind: 'agentStop'; chat: string; agent: string }
  /** Rename one open chat (pwa-parity S2): the desktop sidebar's own rename. */
  | { kind: 'chatRename'; chat: string; name: string }
  /** Delete one open chat (pwa-parity S2): its session file is removed and the
   *  chat is closed, the desktop sidebar's own delete. */
  | { kind: 'chatDelete'; chat: string }
  /** Create a workspace folder inside the known workspace `workspace`, or inside
   *  the home folder when `workspace` is null (pwa-parity S5). */
  | { kind: 'workspaceCreate'; workspace: string | null; name: string }
  /** Adopt an EXISTING folder as a workspace (pwa-parity S10): the base workspace
   *  (or the home folder when omitted/null) and a relative subpath (empty/absent
   *  for the base itself). The phone never sends an absolute path. */
  | { kind: 'workspaceAdopt'; workspace?: string | null; path?: string }
  /** Ask one open chat's child for its composer data (pwa-parity S6). */
  | { kind: 'chatComposer'; chat: string }
  /** Make one model that open chat's model (pwa-parity S6). */
  | { kind: 'chatModel'; chat: string; provider: string; model_id: string }
  /** Set that open chat's thinking level (pwa-parity S6). */
  | { kind: 'chatEffort'; chat: string; level: string }
  /** Take one queued prompt out of the chat's queue to edit it (pwa-parity S7):
   *  the answer carries its text. */
  | { kind: 'queueTake'; chat: string; id: number }
  /** Drop one queued prompt of the chat (pwa-parity S7). */
  | { kind: 'queueDrop'; chat: string; id: number }
  /** Ask the chat's child to turn the review mode on or off for one scope
   *  (pwa-parity S9). The child's answer rides the next chat snapshot. */
  | { kind: 'reviewMode'; chat: string; enabled: boolean; scope: 'clone' | 'global' }
  /** Confirm the review-mode change the child asked a human to approve (S9):
   *  the token stays on the computer, so the phone sends only the chat. */
  | { kind: 'reviewConfirm'; chat: string }
  /** Ask one chat's own child for its per-chat profile view (pwa-parity S11,
   *  T13c); the view arrives in the next chat snapshot. */
  | { kind: 'profileRefresh'; chat: string }
  /** Apply one profile to one chat in one of the two desktop modes (S11, T13c):
   *  `session` for this chat or `default` for the global default. */
  | { kind: 'profileApply'; chat: string; profile: string; mode: ApplyModeView }
  /** Confirm the chat's pending profile apply (S11, T13c): the confirmation token
   *  stays Rust-side, so the phone sends only the chat. */
  | { kind: 'profileConfirm'; chat: string }
  /** Draw one D2 diagram on the computer (pwa-parity S12, T14): the source the
   *  markdown carried and the current appearance. The phone never compiles D2. */
  | { kind: 'diagram'; source: string; theme: 'light' | 'dark' }
  | SettingsRequest

/**
 * Why an action did not happen, as the phone words it. The status codes are the
 * server's (`Refusal`), folded here so a screen never reads one: `busy` and
 * `stale` are the two halves of a 409, told apart by the action that asked, and
 * `cap` and `noSession` are the two the history's own route answers with
 * (phone-sessions S5, L9: a 409 there is the live cap, a 404 a session that left
 * the index).
 */
export type Failure =
  | 'forbidden'
  | 'gone'
  | 'busy'
  | 'working'
  | 'stale'
  | 'cap'
  | 'noSession'
  | 'noWorkspace'
  /** The chat has no session file yet (pwa-parity S2): a fresh chat's name
   *  first reaches a file when its child stores the session. */
  | 'noSessionYet'
  /** The folder name is not one the computer takes (pwa-parity S5). */
  | 'workspaceName'
  /** A folder of that name already exists there and is not empty (S5). */
  | 'workspaceExists'
  /** The folder could not be created on the computer (S5). */
  | 'workspaceFailed'
  | 'tooLong'
  | 'tooMany'
  | 'unavailable'
  | 'refused'
  | 'network'

/**
 * What one action answered: what happened, or why it did not.
 *
 * A `continue` answers the chat it opened (or found open) beside the state that
 * produced it, which is the id write-to-resume sends to next (phone-sessions S4).
 * Both fields are absent on every other action's success: the prompt is never
 * echoed back, and neither is any text of the chat's.
 */
export type ActOutcome =
  | {
      ok: true
      queued: boolean
      stopped: boolean
      /** The chat a `continue` / `new` opened, or the `close` closed. */
      chat?: string
      /** Which of the three that action was. */
      state?: 'opened' | 'already_open' | 'closed'
      /** The workspace a `workspaceCreate` made or a `workspaceAdopt` adopted:
       *  its opaque id and label. */
      workspace?: { id: string; label: string }
      /** The text a `queueTake` took out of the queue, verbatim. */
      text?: string
      /** The SVG a `diagram` action drew on the computer, verbatim. */
      svg?: string
    }
  | { ok: false; failure: Failure; status: number | null }

/** What runs one action: the real client, or a test's stand-in. */
export type Act = (request: ActRequest) => Promise<ActOutcome>

/** Whether the last answer said the prompt went out, or waits for a slot (S7). */
export type Answer = { ok: true; queued: boolean; stopped: boolean }

/**
 * Sends one action and folds the server's answer.
 *
 * It is never optimistic: a caller learns that a prompt was sent only from the
 * body the server answered, and a 200 whose body this side cannot read is a
 * refusal like any other.
 */
export const perform: Act = async (request) => {
  if (!validRequest(request)) return { ok: false, failure: 'refused', status: null }
  let response: Response
  try {
    response = await apiFetch(urlOf(request), {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(bodyOf(request)),
    })
  } catch {
    // No network at all: the phone walked out of its tailnet, or the computer is
    // off. Nothing was done, and the draft stays where the user left it.
    return { ok: false, failure: 'network', status: null }
  }
  if (!response.ok) {
    return { ok: false, failure: failureOf(response.status, request.kind), status: response.status }
  }
  return readAnswer(response, request.kind)
}
