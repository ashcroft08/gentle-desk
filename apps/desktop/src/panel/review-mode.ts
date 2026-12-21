// The Revisión tab's review-mode switch actions (the receipt-driven-development
// switch). The first call asks the chat on screen's child for the change; the
// child's answer - a confirmation to show a human, or the applied result -
// arrives on the next push (`panel.review.change`). `confirmReviewMode` resends
// the same change with the confirmation's token once the human approved it. A
// refusal is the child's own code in that slice, never an error thrown here.
import { commands } from '../contract/bindings'

/** Turns the switch on or off for one scope: this repository or every one. */
export async function setReviewMode(enabled: boolean, scope: 'clone' | 'global'): Promise<void> {
  try {
    await commands.setReviewMode(enabled, scope)
  } catch {
    // The next push carries the child's own answer, or nothing changed.
  }
}

/** Resends the pending review-mode change with the confirmation's token. */
export async function confirmReviewMode(): Promise<void> {
  try {
    await commands.confirmReviewMode()
  } catch {
    // The next push carries the child's own answer, or nothing changed.
  }
}
