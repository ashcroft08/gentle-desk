// The close-chat rules as pure functions (phone-new-chat S5, T3): when a confirm
// is needed, what the options sheet header says, and the long-press budget.

import { describe, expect, it } from 'vitest'
import { chat } from '../../../src/test-support/phone'
import { optionsCopy } from './copy'
import { LONG_PRESS_MS, needsConfirm, optionsSub } from './rules'

const ES = optionsCopy('es')
const EN = optionsCopy('en')
const TWO_HOURS = 2 * 60 * 60 * 1000

describe('closing a chat asks first only when it is busy', () => {
  it.each(['Working', 'Queued', 'Opening', 'NeedsAttention'] as const)(
    'asks for %s',
    (mark) => {
      expect(needsConfirm(mark)).toBe(true)
    },
  )

  it.each(['Idle', 'NewReply', 'Ended'] as const)('closes %s directly', (mark) => {
    expect(needsConfirm(mark)).toBe(false)
  })
})

describe('the options sheet header line', () => {
  it('names the folder and the quiet time in the app language', () => {
    const row = chat('quiet', { workspace: 'Curriculum', age_ms: TWO_HOURS })
    expect(optionsSub(row, 'es', ES)).toBe('Curriculum \u00b7 sin actividad hace 2 h')
    expect(optionsSub(row, 'en', EN)).toBe('Curriculum \u00b7 quiet for 2 h')
  })

  it('words a chat that just moved as quiet now', () => {
    const row = chat('fresh', { workspace: 'Curriculum', age_ms: 0 })
    expect(optionsSub(row, 'es', ES)).toBe('Curriculum \u00b7 sin actividad ahora')
    expect(optionsSub(row, 'en', EN)).toBe('Curriculum \u00b7 quiet now')
  })

  it('never invents a part the snapshot did not carry', () => {
    expect(optionsSub(chat('a', { workspace: null, age_ms: null }), 'es', ES)).toBeNull()
    expect(optionsSub(chat('a', { workspace: 'Curriculum', age_ms: null }), 'es', ES)).toBe(
      'Curriculum',
    )
    expect(optionsSub(chat('a', { workspace: null, age_ms: TWO_HOURS }), 'es', ES)).toBe(
      'sin actividad hace 2 h',
    )
  })
})

describe('the long press budget', () => {
  it('waits half a second, like a phone long press', () => {
    expect(LONG_PRESS_MS).toBe(500)
  })
})
