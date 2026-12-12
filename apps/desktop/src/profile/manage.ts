// What a rename, a duplicate or a delete drags with it, as pure values
// (profile-management T3, S5, S9).
//
// The dialogs say, BEFORE the user confirms, which of the three neighbours the
// action will touch - its chains, the pin layers that name it, the global default
// - and that answer comes from the stores the tab already drew, never from a
// guess. Pure functions here, so a test reads the answer as a value instead of a
// click, and the components only draw what it says.
import type {
  ChatProfileDefinitionView_Serialize as Definition,
  ChatProfileManageNoticeView as Notice,
  ChatProfileView_Serialize as ChatProfile,
} from '../contract/bindings'
import type { ManageCopy } from './manage-copy'

/** The longest profile name the store's own pattern accepts, in bytes. */
const NAME_MAX = 64

/** What an action drags with it, read from the two stores the tab drew. */
export interface Follows {
  /** The agent rows the profile carries, which a rename keeps and a delete counts. */
  agents: number
  /** The profile has at least one fallback chain: its own second write. */
  chains: boolean
  /** Every pin layer that names it, in the store's order, empty when none does. */
  pins: string[]
  /** It is the store's global default, which a rename follows and a delete replaces. */
  isDefault: boolean
}

/**
 * Every pin layer that names `name`, in the store's order (`local`, then `repo`),
 * empty when none does.
 *
 * EVERY layer is read, not just the first one: the runtime moves or clears each
 * layer that names the profile (`move_pin`), so a dialog that named one of two
 * would undercount what the action touches.
 *
 * Only what the read REPORTS counts: a valid pin another layer outranks is not
 * named by the store at all (`ChatProfilePinLayerView::outranked`), so the dialog
 * never claims to know one, and a layer with no resolvable worktree reports none.
 */
export function pinLayersNaming(view: ChatProfile, name: string): string[] {
  const layers = view.pins?.layers ?? []
  return layers.filter((layer) => layer.profile === name).map((layer) => layer.source)
}

/** What one profile's rename or delete drags, from the stores the tab drew. */
export function followsOf(profile: Definition, view: ChatProfile): Follows {
  return {
    agents: profile.agents.length,
    chains: profile.chains.length > 0,
    pins: pinLayersNaming(view, profile.name),
    isDefault: view.default_profile === profile.name,
  }
}

/**
 * The profiles a delete may leave as the default: every OTHER profile the store
 * defines, and never the one going - the store refuses a document whose default
 * names a profile it does not have (L11 b).
 */
export function defaultChoices(view: ChatProfile, name: string): string[] {
  return view.profiles
    .map((profile) => profile.name)
    .filter((defined) => defined !== name)
    .sort((left, right) => left.localeCompare(right))
}

/**
 * The name a duplicate is offered: the source's own plus `suffix`, moved on
 * until the store would keep it, and never longer than the pattern allows.
 */
export function copyNameFor(source: string, existing: readonly string[], suffix: string): string {
  // The suffix and its number are counted INSIDE the pattern's limit, so a name
  // already at 64 characters still gets a suggestion the store would keep.
  for (let count = 1; count <= 999; count += 1) {
    const extra = count === 1 ? `-${suffix}` : `-${suffix}-${count}`
    const base = source.slice(0, NAME_MAX - extra.length)
    const candidate = `${base}${extra}`
    if (!existing.includes(candidate)) return candidate
  }
  // A store holding a thousand copies of one name is not one this tab guesses
  // another name for: the field starts empty and the user types one.
  return ''
}

/** The one line a manage action that did not finish leaves (S9). */
export function noticeLine(copy: ManageCopy, notice: Notice): string {
  return copy.notice(notice.action, notice.step)
}

/** The delete picker's "nothing chosen yet" value: never a profile name. */
export const DEFAULT_NONE = ''

/**
 * Whether a delete may be confirmed: never when no profile would remain, and, when
 * the profile going IS the default, never without a chosen replacement (L11 b).
 */
export function canDelete(
  choices: readonly string[],
  isDefault: boolean,
  chosen: string | null,
): boolean {
  if (choices.length === 0) return false
  if (!isDefault) return true
  return chosen !== null && choices.includes(chosen)
}

/**
 * The one line under the delete picker, `null` when there is nothing to say: the
 * default must be chosen first, or no profile can be left as the default at all.
 */
export function deleteHint(
  copy: ManageCopy,
  choices: readonly string[],
  isDefault: boolean,
  chosen: string | null,
): string | null {
  if (choices.length === 0) return null
  if (!isDefault || chosen !== null) return null
  return copy.deleteNeedsDefault
}
