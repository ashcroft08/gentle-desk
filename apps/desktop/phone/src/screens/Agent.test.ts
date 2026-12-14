// One agent's thread on the phone (phone-access S5, artboard screen D): what it was
// asked, then its own rows drawn with the chat's components - the thought, the tool
// call and the words it said.

import '../../../src/test-support/dom-env'
import { cleanup, render, screen } from '@testing-library/svelte'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import { adoptLanguage } from '../../../src/i18n/language.svelte'
import { agentThread } from '../../../src/test-support/phone'
import type { HelperThreadItemView_Serialize as HelperItem } from '../../../src/phone/contract'
import { phoneCopy } from '../copy'
import AgentScreen from './Agent.svelte'

const ES = phoneCopy('es')

const ITEMS: HelperItem[] = [
  { kind: 'Thinking', id: 'think-0', text: 'checking the ports', streaming: false, duration_ms: null },
  {
    kind: 'Tool',
    id: 'tool-1',
    tool_name: 'bash',
    args: { command: 'netstat -ano | findstr 11470' },
    partial_result: null,
    result: { output: 'TCP 127.0.0.1:11470 LISTENING 22036' },
    is_error: false,
    running: false,
    duration_ms: 900,
    truncated: false,
    dropped: false,
  },
  { kind: 'Said', text: 'The port is the streaming server.' },
  { kind: 'Note', text: 'no files were edited' },
]

beforeEach(() => adoptLanguage('es'))

afterEach(cleanup)

describe("an agent's thread", () => {
  it('draws what it was asked, then its rows with the chat’s own components', () => {
    render(AgentScreen, { thread: agentThread('h1', ITEMS), copy: ES })

    expect(screen.getByRole('heading', { name: 'Lo que se le pidió' })).toBeTruthy()
    expect(screen.getByText(/READ-ONLY DIAGNOSIS/)).toBeTruthy()
    // The chat's reasoning row and tool card, and the helper's own note/text rows.
    expect(screen.getByRole('button', { name: /Pensamiento/ })).toBeTruthy()
    expect(screen.getByText('netstat -ano | findstr 11470')).toBeTruthy()
    expect(screen.getByText('The port is the streaming server.')).toBeTruthy()
    expect(screen.getByText('no files were edited')).toBeTruthy()
  })

  it('draws the working line only while the agent still runs', () => {
    const running = render(AgentScreen, { thread: agentThread('h1', ITEMS), copy: ES })
    expect(screen.getByText('Trabajando')).toBeTruthy()
    running.unmount()

    render(AgentScreen, {
      thread: agentThread('h1', ITEMS, {
        thread: {
          ...agentThread('h1', ITEMS).thread,
          status: 'Done',
          status_label: 'done',
        },
      }),
      copy: ES,
    })
    expect(screen.queryByText('Trabajando')).toBeNull()
  })

  it('says which of its rows this snapshot left out', () => {
    const long = agentThread('h1', ITEMS, {
      thread: { ...agentThread('h1', ITEMS).thread, dropped: 12 },
    })
    render(AgentScreen, { thread: long, copy: ES })

    expect(screen.getByText('12 filas anteriores no están')).toBeTruthy()
  })

  it('draws no prompt block when the child published none', () => {
    const bare = agentThread('h1', [], { thread: { ...agentThread('h1', []).thread, prompt: '' } })
    render(AgentScreen, { thread: bare, copy: phoneCopy('en') })

    expect(screen.queryByRole('heading', { name: 'What it was asked' })).toBeNull()
  })
})
