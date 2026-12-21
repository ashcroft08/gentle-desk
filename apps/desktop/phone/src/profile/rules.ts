// The Profile tab's pure selection rules (pwa-parity S11, T13c): which profile
// the apply picker starts on and the key that tells two confirmation prompts
// apart without ever carrying a token.
import type {
  PhoneProfileApplyConfirmationView as Confirmation,
  PhoneProfileView_Serialize as ProfileView,
} from '../../../src/phone/contract'

/** The profile the apply picker starts on: the chat's bound profile, else the
 *  workspace default, else the first definition; null when none is defined. */
export function preselectedProfile(profile: ProfileView | null): string | null {
  if (profile === null) return null
  const names = profile.profiles.map((entry) => entry.name)
  for (const candidate of [profile.bound, profile.default_profile]) {
    if (candidate !== null && names.includes(candidate)) return candidate
  }
  return names[0] ?? null
}

/** The identity of one confirmation prompt without its token: the child's own
 *  profile, mode, title and message. */
export function confirmationKey(confirmation: Confirmation | null): string | null {
  if (confirmation === null) return null
  return [confirmation.profile, confirmation.mode, confirmation.title, confirmation.message].join(
    '\u0000',
  )
}
