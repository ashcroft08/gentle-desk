// WHETHER THE STATUS PANEL'S TAB ROW STILL FITS (status-panel S13, the maintainer's
// «no se muestre nada... y solo ocupe espacio cuando se esta haciendo algo»; the
// approved artboard design/status-panel/04-tab-counts.html, notes 3-4).
//
// A width written in the stylesheet cannot be the switch. The artboard measured
// the five labels with a font-metric table and got 252.2px, but those widths come
// from GDI+ while the window draws with DirectWrite, which renders a little wider
// - and an earlier draft folded at 310px precisely because of that gap, while the
// shipped row still clipped at 320px. So the row asks the BROWSER instead: it
// restores its full form, compares `scrollWidth` with `clientWidth`, and folds
// only when the content really does not fit.
//
// This module is that comparison alone, with no DOM in it, so the boundary can be
// pinned without a browser: the component measures, this decides.

/** The room a folded row must gain before its labels come back, in CSS px. */
export const HYSTERESIS = 8

/** A difference no reader could see: sub-pixel rounding is not a cut. */
const SLACK = 0.5

/**
 * Whether the row should be folded, from what its content asks (`content`, always
 * the width of the FULL form: a folded row is narrower than its own labels, so it
 * could never answer this) and the box it has (`box`).
 *
 * `folded` is the answer the row already gives, and it decides which side of the
 * band applies: a row that is folded stays folded until its content fits with
 * `HYSTERESIS` px to spare, and an unfolded row folds the moment its content no
 * longer fits. Without that asymmetry a row sitting exactly on the edge would
 * flip on every measurement.
 *
 * A row nobody has laid out yet - jsdom, or a panel drawn with `hidden` - reports
 * 0 for both numbers, and keeps the answer it had instead of folding a row it
 * never measured.
 */
export function needsFold(content: number, box: number, folded: boolean): boolean {
  if (box <= 0) return folded
  return folded ? content > box - HYSTERESIS : content > box + SLACK
}
