// The workspace chips (phone-sessions S8; artboard G1-G3): one row under the
// header, the chip that filters nothing first, the dot on the workspace whose chat
// needs the reader, and a tap that reports the OPAQUE id - never a path.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { phoneCopy } from '../copy'
import type { Chip } from '../history'
import Chips from './Chips.svelte'

const ES = phoneCopy('es')
const EN = phoneCopy('en')

const CHIPS: Chip[] = [
  { id: 'id-a', label: 'gentle-desk', needsYou: false },
  { id: 'id-b', label: 'Curriculum', needsYou: true },
]

afterEach(cleanup)

describe('the chip row', () => {
  it('draws the chip that filters nothing first, then one per workspace', () => {
    render(Chips, { chips: CHIPS, filter: null, copy: ES, onFilter: () => {} })

    const buttons = screen.getAllByRole('button')
    expect(buttons.map((button) => button.textContent?.trim().split(/\s+/)[0])).toEqual([
      'Todos',
      'gentle-desk',
      'Curriculum',
    ])
    expect(screen.getByRole('group', { name: 'Filtrar por proyecto' })).toBeTruthy()
  })

  it('says which chip is on, and reports the id of the one that was tapped', async () => {
    const onFilter = vi.fn()
    render(Chips, { chips: CHIPS, filter: 'id-a', copy: ES, onFilter })

    expect(screen.getByRole('button', { name: 'gentle-desk' }).getAttribute('aria-pressed')).toBe(
      'true',
    )
    expect(screen.getByRole('button', { name: 'Todos' }).getAttribute('aria-pressed')).toBe('false')

    // The dot's chip is named by its label AND by what the dot means.
    await fireEvent.click(screen.getByRole('button', { name: /^Curriculum/ }))
    expect(onFilter).toHaveBeenCalledWith('id-b')

    // The chip that filters nothing clears the filter, which is `null` and never an
    // empty string: the server reads a present-but-empty filter as a refusal.
    await fireEvent.click(screen.getByRole('button', { name: 'Todos' }))
    expect(onFilter).toHaveBeenLastCalledWith(null)
  })

  it('marks the workspace whose chat needs the reader, and says so in words too', () => {
    render(Chips, { chips: CHIPS, filter: null, copy: ES, onFilter: () => {} })

    // A colour alone is not a state: the dot's meaning travels as text.
    expect(screen.getByText('Curriculum, 1 chat te necesita')).toBeTruthy()
    expect(document.querySelectorAll('.pwa-cd')).toHaveLength(1)
  })

  it('writes the same row in English', () => {
    render(Chips, { chips: CHIPS, filter: null, copy: EN, onFilter: () => {} })

    expect(screen.getByRole('button', { name: 'All' })).toBeTruthy()
    expect(screen.getByText('Curriculum, 1 chat needs you')).toBeTruthy()
  })
})
