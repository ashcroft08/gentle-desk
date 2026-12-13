// The Appearance section's live slice (typography S4): the theme, the family and
// the base size reach the dialog as ONE value, taken from the push and never from
// the dialog's one read. A state that has not arrived yet draws the defaults of a
// window that chose nothing, which is what the stylesheet already spells.
import { describe, expect, it } from 'vitest'
import { viewState } from '../test-support/tauri-mock'
import { appearanceFor } from './appearance'

describe('the appearance slice', () => {
  it('takes the three values the push carries', () => {
    expect(appearanceFor(viewState({ theme: 'light', font: 'georgia', font_size: '125' }))).toEqual({
      theme: 'light',
      font: 'georgia',
      font_size: '125',
    })
  })

  it('draws the defaults while the state has not arrived', () => {
    expect(appearanceFor(null)).toEqual({ theme: 'system', font: 'system', font_size: '100' })
  })
})
