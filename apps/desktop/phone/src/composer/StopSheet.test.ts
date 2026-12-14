// The Stop confirmation (phone-access S6 P2, artboard H): a tap on the phone is
// easy to make by accident, so stopping asks a second one - and the sheet is a
// real dialog: its own role and name, a focus that opens inside it, stays inside
// it while Tab moves, and (through the dock, its one host) returns to the button
// that opened it.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it } from 'vitest'
import { composerCopy } from '../composer/copy'
import StopSheet from '../composer/StopSheet.svelte'

const ES = composerCopy('es')

afterEach(cleanup)

/** Lets Svelte's own update land. */
async function settle(): Promise<void> {
  await tick()
  await tick()
}

/** Renders the sheet, with the two answers recorded. */
function open(busy = false) {
  const onConfirm: boolean[] = []
  const onCancel: boolean[] = []
  render(StopSheet, {
    copy: ES,
    busy,
    onConfirm: () => onConfirm.push(true),
    onCancel: () => onCancel.push(true),
  })
  return { onConfirm, onCancel }
}

describe('the Stop confirmation sheet (H)', () => {
  it('is a modal dialog with its own name, the question and the two choices', () => {
    open()

    const sheet = screen.getByRole('dialog')
    expect(sheet.getAttribute('aria-modal')).toBe('true')
    expect(screen.getByRole('heading', { name: ES.stopTitle })).toBeTruthy()
    expect(screen.getByText(ES.stopBody)).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.stopConfirm })).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.stopKeep })).toBeTruthy()
  })

  it('opens with the focus already inside it', async () => {
    open()
    await settle()

    expect(screen.getByRole('dialog').contains(document.activeElement)).toBe(true)
  })

  it('keeps Tab inside the sheet, from the last choice round to the first', async () => {
    open()
    const keep = screen.getByRole('button', { name: ES.stopKeep })
    keep.focus()

    await fireEvent.keyDown(keep, { key: 'Tab' })
    await settle()

    expect(document.activeElement).not.toBe(keep)
    expect(screen.getByRole('dialog').contains(document.activeElement)).toBe(true)
  })

  it('asks for the stop on its own button, and to keep working on the other', async () => {
    const stopping = open()
    await fireEvent.click(screen.getByRole('button', { name: ES.stopConfirm }))
    expect(stopping.onConfirm).toEqual([true])
    expect(stopping.onCancel).toEqual([])
    cleanup()

    const keeping = open()
    await fireEvent.click(screen.getByRole('button', { name: ES.stopKeep }))
    expect(keeping.onCancel).toEqual([true])
    expect(keeping.onConfirm).toEqual([])
  })

  it('cancels on Escape and on a tap outside, and never stops from either', async () => {
    const escaped = open()
    await fireEvent.keyDown(document.body, { key: 'Escape' })
    expect(escaped.onCancel).toEqual([true])
    expect(escaped.onConfirm).toEqual([])
    cleanup()

    const tapped = open()
    await fireEvent.click(screen.getByRole('button', { name: ES.stopCancel }))
    expect(tapped.onCancel).toEqual([true])
    expect(tapped.onConfirm).toEqual([])
  })

  it('draws the pending word and takes no second tap once the stop is on the wire', () => {
    open(true)

    const confirming = screen.getByRole('button', { name: ES.stopping }) as HTMLButtonElement
    expect(confirming.disabled).toBe(true)
  })
})
