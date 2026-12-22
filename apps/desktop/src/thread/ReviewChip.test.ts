// The status popover's review card draws ONE card frame (rdd-status S1): the
// outer `.review-pop` frame holds the heading, effective line, rows and hint;
// `.review-unknown` and the embedded `ReviewSwitch` card contribute none.
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'

const SOURCE = readFileSync(resolve(process.cwd(), 'src/thread/ReviewChip.svelte'), 'utf8')

function block(selector: RegExp): string {
  const match = SOURCE.match(selector)
  expect(match, `missing CSS rule for ${selector}`).not.toBeNull()
  return match?.[1] ?? ''
}

describe('the review card is a single frame (rdd-status S1)', () => {
  it('strips the inner frame from .review-unknown', () => {
    const rule = block(/\.review-unknown\s*\{([^}]*)\}/)
    expect(rule).not.toMatch(/\bborder\s*:/)
    expect(rule).not.toMatch(/\bborder-radius\s*:/)
    expect(rule).not.toMatch(/\bbackground\s*:/)
    expect(rule).not.toMatch(/\bpadding\s*:/)
  })

  it('neutralises the ReviewSwitch card embedded inside .review-pop', () => {
    const rule = block(/\.review-pop\s+:global\(\.sp-review-switch\)\s*\{([^}]*)\}/)
    expect(rule).toMatch(/\bborder\s*:\s*0\b/)
    expect(rule).toMatch(/\bborder-radius\s*:\s*0\b/)
    expect(rule).toMatch(/\bbackground\s*:\s*transparent\b/)
    expect(rule).toMatch(/\bpadding\s*:\s*0\b/)
  })
})
