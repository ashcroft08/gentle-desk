// The published agent thread on the screen, end to end.
//
// The frame asserted here is the one `apps/desktop/src-tauri/tests/helper_thread_wire.rs`
// folds through the real Rust path: `gentle-pi`'s published projection of a
// finished task - text, thinking and tool items, where a tool item carries no
// `callId` and its `args` are stringified. Both files read the same frame, so a
// row that stops being drawn is caught on the side that broke it.
//
// The items below are exactly the ones the Rust slice serializes for that frame
// (flat `{ kind, … }` objects, not the chat's `{ kind, data }` pair).

import '../test-support/dom-env'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { cleanup, render, screen } from '@testing-library/svelte'
import type { HelperThreadItemView_Serialize as HelperThreadItem } from '../contract/bindings'
import { helperThread } from '../test-support/helper-thread'
import { resetTauriMock, setHandler, viewState } from '../test-support/tauri-mock'
import { threadCopy } from '../thread/copy'
import HelperThread from './HelperThread.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

/** The chat's own words: the cards and the reasoning row speak them. */
const words = threadCopy('en')

/** The rows the Rust side pushes for the published frame, in the order it folded. */
const PUSHED_ITEMS: HelperThreadItem[] = [
  {
    kind: 'Thinking',
    id: 'think-0',
    text: 'Let me start by reading the spec.',
    streaming: false,
    duration_ms: null,
  },
  {
    kind: 'Tool',
    id: 'tool-1',
    tool_name: 'read',
    args: { path: 'odd/tasks/a.md' },
    partial_result: null,
    result: 'the file',
    is_error: false,
    running: false,
    duration_ms: null,
    truncated: false,
    dropped: false,
  },
  { kind: 'Said', text: 'Scratch ready.' },
  {
    kind: 'Tool',
    id: 'tool-3',
    tool_name: 'bash',
    args: { command: 'cargo test' },
    partial_result: null,
    result: 'running the suite',
    is_error: false,
    running: true,
    duration_ms: null,
    truncated: false,
    dropped: false,
  },
  {
    kind: 'Tool',
    id: 'tool-4',
    tool_name: 'bash',
    args: { command: 'git status' },
    partial_result: null,
    result: 'no repository',
    is_error: true,
    running: false,
    duration_ms: null,
    truncated: false,
    dropped: false,
  },
]

afterEach(cleanup)

beforeEach(() => {
  resetTauriMock()
  setHandler('dispatch_intent', () => viewState())
  setHandler('open_link', () => null)
})

describe('the published agent thread', () => {
  it('draws every row it carries, with the chat components of each kind', () => {
    render(HelperThread, {
      props: {
        thread: helperThread({
          id: 'mxkpu7re',
          agent: 'gentle-ai-verify',
          title: 'verify the change',
          status: 'Failed',
          status_label: 'failed',
          prompt: 'Read-only independent verification in the repository',
          items: PUSHED_ITEMS,
        }),
        onBack: () => {},
        onStop: () => {},
      },
    })
    const region = screen.getByRole('region')

    const rows = Array.from(region.querySelectorAll('.think-row, .said, .tool-card'))
    expect(rows).toHaveLength(PUSHED_ITEMS.length)

    // The thought: the chat's reasoning row, folded because the child publishes
    // no stream.
    expect(rows[0].className).toContain('think-row')
    expect(rows[0].querySelector('.think')?.textContent).toContain(words.thought)

    // The read: its subject is the arguments, so the path is readable.
    expect(rows[1].querySelector('.tc-tool')?.textContent?.trim()).toBe('read')
    expect(rows[1].querySelector('.tc-cmd')?.textContent).toBe('read({"path":"odd/tasks/a.md"})')
    expect(rows[1].querySelector('.tc-out')?.textContent).toContain('the file')

    // The said text: markdown, like the chat's own replies.
    expect(rows[2].textContent).toContain('Scratch ready.')
    expect(rows[2].querySelector('.md')).not.toBeNull()

    // The running call states its state; the failed one never folds its reason
    // away.
    expect(rows[3].querySelector('.tc-state')?.textContent?.trim()).toBe(words.toolRunning)
    expect(rows[4].querySelector('.tc-line-error')?.textContent).toBe('no repository')
    expect(rows[4].querySelector('.tc-state')?.textContent?.trim()).toBe(words.toolFailed)
  })

  it('says a task whose thread arrived empty has no activity, never a blank panel', () => {
    render(HelperThread, {
      props: {
        thread: helperThread({ id: 'mxkpu7re', status: 'Failed', status_label: 'failed' }),
        onBack: () => {},
        onStop: () => {},
      },
    })

    // `gentle-pi` empties a finished task's thread when its whole payload does not
    // fit, so this is a state a reader really meets.
    expect(screen.getByRole('region').textContent).toContain('No activity yet')
  })
})
