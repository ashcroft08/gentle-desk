// The create form's rule, as a pure function (profile-management T1, S1, S4).
//
// The rule is the STORE's own, and this file is its copy in the page: a profile
// name matches `^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$`, is never one of the three
// names every record already has, and is never a name the document already
// records. Checking it here is what keeps a create from becoming a request that
// the owner refuses (S4): the button is disabled until the name is one the store
// would keep, and the runtime checks the same rule again before it writes.
//
// The Rust half is `crates/gentle-core/src/rpc/config_store/profile.rs`; the two
// must answer the same thing for the same input, which `new-profile.test.ts`
// pins case by case.
/** The longest profile name the owner's pattern accepts, in UTF-8 bytes. */
export const PROFILE_NAME_MAX = 64

/** The three names every JavaScript record already has. */
export const RESERVED_PROFILE_NAMES = ['__proto__', 'constructor', 'prototype']

/** Why one name is not one the store would keep: one case per thing to fix. */
export type NewProfileProblem =
  | { kind: 'blank' }
  | { kind: 'too-long'; length: number }
  | { kind: 'first-char'; first: string }
  | { kind: 'unsafe-char'; character: string }
  | { kind: 'reserved'; name: string }
  | { kind: 'taken'; name: string }

/** The bytes of `name`, which is the length the store's own pattern counts. */
function bytesOf(name: string): number {
  return new TextEncoder().encode(name).length
}

/** Whether `character` may appear after the first one. */
function keptInTail(character: string): boolean {
  return /[A-Za-z0-9._-]/.test(character)
}

/**
 * What is wrong with `name` among `existing` profile names, or `null` when the
 * store would keep it. The order is the Rust rule's: an empty name, a reserved
 * one, one that is too long, a first character that is neither a letter nor a
 * digit, a character the pattern does not carry, and a name already taken.
 */
export function newProfileProblem(
  name: string,
  existing: readonly string[],
): NewProfileProblem | null {
  if (name === '') return { kind: 'blank' }
  if (RESERVED_PROFILE_NAMES.includes(name)) return { kind: 'reserved', name }
  const length = bytesOf(name)
  if (length > PROFILE_NAME_MAX) return { kind: 'too-long', length }
  const characters = Array.from(name)
  const first = characters[0]
  if (!/^[A-Za-z0-9]$/.test(first)) return { kind: 'first-char', first }
  for (const character of characters.slice(1)) {
    if (!keptInTail(character)) return { kind: 'unsafe-char', character }
  }
  if (existing.includes(name)) return { kind: 'taken', name }
  return null
}

/** Whether `name` is one this tab may ask the store to create. */
export function newProfileAcceptable(name: string, existing: readonly string[]): boolean {
  return newProfileProblem(name, existing) === null
}
