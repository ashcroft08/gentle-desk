// The intents the Profile tab sends about a PROFILE (profiles-editor T3-mode, T3b,
// T4, T5, T6; profile-management T2, S3, L8): each one names the profile it
// belongs to - the one the editor was drawn for, never "the profile this chat
// uses" - and the chat whose own child performs it. None of them applies a
// definition by itself (S4, S8): a profile write STORES the definition.
//
// They are pure builders, so the rule that makes editing a profile this chat does
// not use safe is a value a test can read instead of a click, and the tab spends no
// line of its own on the intent's shape.
import type {
  ChatProfileStepView_Serialize as Step,
  OrchestratorModeView,
  UiIntent,
} from '../contract/bindings'

/** One agent row's whole route: its model and its effort, `null` clearing it. */
export interface Route {
  model: string | null
  thinking: string | null
}

/** One write on one profile, and the notice it raises if it does not happen. */
export type ProfileWrite =
  | { kind: 'agent'; agent: string; route: Route }
  | { kind: 'chain'; agent: string; steps: Step[] }
  | { kind: 'new-chain'; key: string; steps: Step[] }
  | { kind: 'mode'; mode: OrchestratorModeView }

/** The kind of a profile write: one notice per kind, never a shared one (L8). */
export type WriteKind = ProfileWrite['kind']

/** The write this tab last asked for: the profile it named, and which ones it was. */
export interface Attempt {
  profile: string
  kinds: WriteKind[]
}

/** Saves ONE row, chain or new chain of `profile`, under that profile's own name. */
export function profileWrite(chat: string, profile: string, write: ProfileWrite): UiIntent {
  switch (write.kind) {
    case 'agent':
      return {
        type: 'SaveChatProfileAgent',
        data: {
          chat_id: chat,
          profile,
          agent: write.agent,
          model: write.route.model,
          thinking: write.route.thinking,
        },
      }
    case 'chain':
      return {
        type: 'SaveChatProfileChain',
        data: { chat_id: chat, profile, agent: write.agent, steps: write.steps },
      }
    case 'new-chain':
      return {
        type: 'SaveChatProfileNewChain',
        data: { chat_id: chat, profile, key: write.key, steps: write.steps },
      }
    case 'mode':
      return modeWrite(chat, profile, write.mode)
  }
}

/** Saves one profile's orchestration mode (profiles-editor T3-mode). */
export function modeWrite(chat: string, profile: string, mode: OrchestratorModeView): UiIntent {
  return { type: 'SaveChatProfileMode', data: { chat_id: chat, profile, mode } }
}

/** Applies `profile` to this chat (`session`) or globally (`default`, T3b). */
export function applyWrite(chat: string, profile: string, mode: 'session' | 'default'): UiIntent {
  return { type: 'ApplyChatProfile', data: { chat_id: chat, profile, mode, confirmation: null } }
}

/**
 * RENAMES `profile` to `name` (profile-management T3, S5): the shell puts the
 * `profiles` document first, then the chains, then the pin, and the page never
 * chooses that order.
 */
export function renameWrite(chat: string, profile: string, name: string): UiIntent {
  return { type: 'RenameChatProfile', data: { chat_id: chat, profile, name } }
}

/** DUPLICATES `profile` under `name` (profile-management T3, S5): one write. */
export function duplicateWrite(chat: string, profile: string, name: string): UiIntent {
  return { type: 'DuplicateChatProfile', data: { chat_id: chat, profile, name } }
}

/**
 * DELETES `profile` (profile-management T3, S5, L11 b), naming the profile that
 * becomes the default when the deleted one IS the default, and `null` otherwise.
 */
export function deleteWrite(chat: string, profile: string, chosen: string | null): UiIntent {
  return { type: 'DeleteChatProfile', data: { chat_id: chat, profile, default: chosen } }
}

/**
 * CHOOSES `profile` as the default the global layer uses (profile-management T4,
 * S6): `profiles.json`'s `active`, one member of one document. It applies nothing -
 * `Make default` is [`applyWrite`]'s action, with its own confirmation - and a
 * workspace pin still outranks the default at launch.
 */
export function defaultWrite(chat: string, profile: string): UiIntent {
  return { type: 'DefaultChatProfile', data: { chat_id: chat, profile } }
}

/**
 * CLEARS this chat's session profile binding (profile-management T5, S7): the
 * owner's own `clear_profile_binding`, which writes no store and touches no other
 * chat.
 */
export function unbindWrite(chat: string): UiIntent {
  return { type: 'UnbindChatProfile', data: { chat_id: chat } }
}

/** Writes ONE pin layer of this chat's worktree (profiles-editor T6). */
export function pinWrite(chat: string, source: string, profile: string | null): UiIntent {
  return { type: 'SaveChatProfilePin', data: { chat_id: chat, source, profile } }
}

/**
 * The profile one failed write belongs to: the one the attempt named, and `used`
 * for a notice this tab did not raise (a view another window wrote, or a re-read
 * after a restart, which carries no name of its own). The view's own flag stays the
 * truth about WHETHER a write failed; this only says whose notice it is (L8), so a
 * failure is drawn on the profile that failed and never on another.
 */
export function failedProfile(
  attempt: Attempt | null,
  kind: WriteKind,
  failed: boolean,
  used: string | null,
): string | null {
  if (!failed) return null
  return attempt !== null && attempt.kinds.includes(kind) ? attempt.profile : used
}
