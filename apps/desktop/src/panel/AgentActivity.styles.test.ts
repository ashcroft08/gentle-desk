// The agent activity feed is a bounded-height flex column that scrolls. Its
// direct children are cards from `HelperThreadItem` / `HelperPrompt`; the
// screenshot of a working agent showed every tool card crushed to a 2px line
// (only its top and bottom borders) because a flex item with `overflow: hidden`
// has an automatic minimum height of 0 and shrinks before the feed scrolls.
// jsdom lays nothing out, so the rule that keeps the cards at their content
// height is pinned as TEXT, the way `chat/chrome-styles.test.ts` pins its own.

import { describe, expect, it } from 'vitest'
import AGENT_ACTIVITY from './AgentActivity.svelte?raw'

/** The body of the rule whose selector is `selector`, in `sheet`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

describe('the agent activity feed keeps its cards at full height', () => {
  it('stops the feed from shrinking its children', () => {
    expect(ruleIn(AGENT_ACTIVITY, '.ag-activity-feed > :global(*)')).toContain('flex: none')
  })

  // The net the fix must not take away: with children at their content height
  // the feed itself is what scrolls, and the spacing between cards stays.
  it('keeps the feed scrolling with its card spacing', () => {
    const feed = ruleIn(AGENT_ACTIVITY, '.ag-activity-feed')

    expect(feed).toContain('overflow-y: auto')
    expect(feed).toContain('gap: 10px')
  })
})
