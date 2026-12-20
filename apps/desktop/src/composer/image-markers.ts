// The composer's `[img#N]` markers as plain data (S1): where a new image's
// marker goes in the draft and how removing an image takes its marker away and
// renumbers the later ones. The pure token rules live here; the small
// per-composer sync controller below owns the baseline ids and captured caret.
//
// The marker is exactly `[img#<N>]` for a 1-based image position. Insertion is
// plain text splicing (no extra spaces are added): at the caret, replacing a
// selection when `start < end`, or appended at the end when no caret/selection
// is given. Only exact `[img#<positive integer>]` tokens are touched by removal
// or renumbering; `[img#]`, `[img#0]`, `[img#01]` and `[img#x]` stay untouched.
// Any literal `[img#N]` the person typed is part of that token language, so it
// is affected by the same rules - acceptable, as the markers are plain draft text.
import { tick, untrack } from 'svelte'
import { isRekey } from './draft-state.svelte'
import { markerOf, reconcileEditedMarkers } from './marker-edit'

export { markerOf }

/** A draft after insertion, with the caret place that follows the new text. */
export type MarkerInsertion = {
  text: string
  caret: number | null
}

function clamped(value: number, min: number, max: number): number {
  return Math.min(Math.max(Math.trunc(value), min), max)
}

function insertOne(
  text: string,
  start: number | null,
  end: number | null,
  n: number,
): { text: string; caret: number } {
  const token = markerOf(n)
  if (start === null || end === null) {
    return { text: text + token, caret: text.length + token.length }
  }
  const from = clamped(start, 0, text.length)
  const to = end > start ? clamped(end, from, text.length) : from
  return {
    text: text.slice(0, from) + token + text.slice(to),
    caret: from + token.length,
  }
}

/**
 * Inserts the markers for `ns` in order, advancing the caret after each one so
 * several accepted images land consecutively at the captured place. The first
 * insertion replaces the captured selection; later ones insert after the
 * previous marker.
 */
export function insertMarkers(
  text: string,
  start: number | null,
  end: number | null,
  ns: number[],
): MarkerInsertion {
  const noCaret = start === null || end === null
  let current = text
  let at: number | null = noCaret ? null : start
  let until: number | null = noCaret ? null : end
  for (const n of ns) {
    const result = insertOne(current, at, until, n)
    current = result.text
    at = noCaret ? null : result.caret
    until = at
  }
  return { text: current, caret: noCaret ? null : at }
}

/** Inserts one `[img#n]` marker at the caret (or appends with no caret). */
export function insertMarker(
  text: string,
  start: number | null,
  end: number | null,
  n: number,
): string {
  return insertMarkers(text, start, end, [n]).text
}

/**
 * Removes the `[img#n]` token (if present) and renumbers every later marker
 * `[img#k]` with `k > n` to `[img#k - 1]`, leaving all other text untouched.
 * Renumbering happens even when the removed image's own marker was absent.
 */
export function removeMarker(text: string, n: number): string {
  return text.replace(/\[img#([1-9]\d*)\]/g, (match, digits: string) => {
    const value = Number(digits)
    if (value === n) return ''
    if (value > n) return markerOf(value - 1)
    return match
  })
}

/** The draft store surface the marker controller writes through. */
export type MarkerDraftStore = {
  text(chat: string | null): string
  setText(chat: string, value: string): void
}

/** The composer surface the marker controller coordinates. */
export type ImageMarkerController = {
  /** Captures the box's caret/selection when an image attach starts. */
  capture(): void
  /** Inserts markers for image ids that appeared since the last sync. */
  sync(chat: string | null, images: { id: string }[]): void
  /** Removes and renumbers markers for one image taken away by `id`. */
  take(chat: string | null, images: { id: string }[], id: string): void
  /** Repairs a draft after typing: damaged markers lose their images. */
  edited(
    chat: string | null,
    images: { id: string }[],
    next: string,
  ): { text: string; removedIds: string[] }
}

/**
 * Per-composer marker sync (S1): remembers the image ids already seen so only a
 * newly accepted id gets a marker, keeps the caret captured when the attach
 * started, and clears it after use. A chat rekey keeps the same baseline; any
 * other chat switch starts fresh without adding markers for existing images.
 */
export function createImageMarkers(
  store: MarkerDraftStore,
  box: () => HTMLTextAreaElement | null,
): ImageMarkerController {
  let knownChat: string | null | undefined = undefined
  let knownIds: string[] = []
  let captured: { start: number; end: number } | null | undefined = undefined

  return {
    capture() {
      const area = box()
      if (area !== null && document.activeElement === area) {
        captured = { start: area.selectionStart, end: area.selectionEnd }
      } else {
        captured = null
      }
    },
    sync(open, images) {
      const current = images.map((view) => view.id)
      if (open !== knownChat) {
        const previous = knownChat
        knownChat = open
        const rekeyed =
          previous !== undefined &&
          previous !== null &&
          open !== null &&
          isRekey(previous, open)
        if (!rekeyed) {
          knownIds = current
          captured = undefined
          return
        }
      }
      const known = new Set(knownIds)
      // A restored draft (an edited queued prompt) already carries its markers;
      // an image whose marker is already there must not be inserted twice.
      const base = open === null ? '' : untrack(() => store.text(open))
      const fresh = images
        .map((view, index) => ({ id: view.id, n: index + 1 }))
        .filter((entry) => !known.has(entry.id) && !base.includes(markerOf(entry.n)))
      knownIds = current
      if (fresh.length === 0 || open === null) return
      const caret = captured
      captured = undefined
      const inserted = insertMarkers(
        base,
        caret?.start ?? null,
        caret?.end ?? null,
        fresh.map((entry) => entry.n),
      )
      store.setText(open, inserted.text)
      if (inserted.caret !== null) {
        const at = inserted.caret
        void tick().then(() => {
          const area = box()
          if (area !== null && knownChat === open) area.setSelectionRange(at, at)
        })
      }
    },
    take(open, images, id) {
      if (open === null) return
      const index = images.findIndex((view) => view.id === id)
      if (index < 0) return
      const before = store.text(open)
      const after = removeMarker(before, index + 1)
      if (after !== before) store.setText(open, after)
    },
    edited(open, images, next) {
      if (open === null || images.length === 0) return { text: next, removedIds: [] }
      const previous = untrack(() => store.text(open))
      const result = reconcileEditedMarkers(previous, next, images.length)
      const removedIds = result.removed
        .map((n) => images[n - 1]?.id)
        .filter((id): id is string => id !== undefined)
      return { text: result.text, removedIds }
    },
  }
}
