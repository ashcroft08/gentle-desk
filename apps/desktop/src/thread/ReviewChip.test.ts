// The status popover's review card draws ONE frame (rdd-status S1): the outer
// `.review-pop` frame holds the status card and the embedded `ReviewSwitch`
// contributes no frame of its own.
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { describe, expect, it } from 'vitest'

const SOURCE = readFileSync(resolve(process.cwd(), 'src/thread/ReviewChip.svelte'), 'utf8')

function block(selector: RegExp): string {
  const match = SOURCE.match(selector)
  expect(match, `missing CSS rule for ${selector}`).not.toBeNull()
  return match?.[1] ?? ''
}

describe('the review popover is a single frame (rdd-status S1)', () => {
  it('positions the popover over the composer like the jobs popover', () => {
    const rule = block(/\.review-pop\s*\{([^}]*)\}/)
    expect(rule).toContain('position: absolute')
    expect(rule).toContain('right: 0')
    expect(rule).toContain('bottom: calc(100% + 10px)')
    expect(rule).toContain('z-index: 31')
  })

  it('neutralises the ReviewSwitch card embedded inside .review-pop', () => {
    const rule = block(/\.review-pop\s+:global\(\.sp-review-switch\)\s*\{([^}]*)\}/)
    expect(rule).toMatch(/\bborder\s*:\s*0\b/)
    expect(rule).toMatch(/\bborder-radius\s*:\s*0\b/)
    expect(rule).toMatch(/\bbackground\s*:\s*transparent\b/)
    expect(rule).toMatch(/\bpadding\s*:\s*0\b/)
  })
})
