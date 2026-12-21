// The chat's composer tuning (pwa-parity S6): the bar that names the chat's
// model and effort with its context use, and the sheet that changes them -
// models and thinking levels come from the chat's own snapshot, "Update
// options" asks its child again, and a pick sends the chat-targeted action.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it } from 'vitest'
import type { PhoneChatDetailView_Serialize } from '../../../src/phone/contract'
import { chat, detail } from '../../../src/test-support/phone'
import type { Act, ActOutcome, ActRequest } from '../act'
import { composerCopy } from './copy'
import Tune from './Tune.svelte'
import { tuneCopy } from './tuneCopy'

const ES = tuneCopy('es')
const COMPOSER = composerCopy('es')

afterEach(cleanup)

async function settle(): Promise<void> {
  await tick()
  await tick()
  await new Promise((resolve) => setTimeout(resolve, 0))
  await tick()
}

function recorder(...answers: ActOutcome[]): { act: Act; seen: ActRequest[] } {
  const seen: ActRequest[] = []
  const queue = [...answers]
  const act: Act = async (request) => {
    seen.push(request)
    return queue.shift() ?? { ok: true, queued: false, stopped: false }
  }
  return { act, seen }
}

const ROW = chat('session:chat-one', { title: 'Fix the sidebar mark' })
const COMPOSER_VIEW: PhoneChatDetailView_Serialize['composer'] = {
  model: { provider: 'prov', model_id: 'm2', name: 'Model Two' },
  thinking_level: 'high',
  thinking_levels: ['low', 'high'],
  models: [
    { provider: 'prov', model_id: 'm1', name: 'Model One' },
    { provider: 'prov', model_id: 'm2', name: 'Model Two' },
  ],
  context: { tokens: 24000, window: 200000, percent: 12 },
}

function mount(
  composer: PhoneChatDetailView_Serialize['composer'] = COMPOSER_VIEW,
  act: Act = recorder().act,
) {
  render(Tune, { detail: detail(ROW, { composer }), copy: ES, act })
}

describe('the composer tuning bar and sheet (pwa-parity S6)', () => {
  it('names the model and effort of the chat, and its context use', () => {
    mount()

    expect(screen.getByRole('button', { name: `${ES.label}: Model Two · high` })).toBeTruthy()
    expect(screen.getByText('Model Two · high')).toBeTruthy()
    expect(screen.getByText('Contexto 12%')).toBeTruthy()
  })

  it('says not set when the chat child reported nothing yet, and hides the context', () => {
    mount({
      model: null,
      thinking_level: null,
      thinking_levels: [],
      models: [],
      context: null,
    })

    expect(screen.getByText(`${ES.unknown} · ${ES.unknown}`)).toBeTruthy()
    expect(screen.queryByText(/Contexto/)).toBeNull()
  })

  it('opens the sheet and picks a model for THIS chat', async () => {
    const { act, seen } = recorder()
    mount(COMPOSER_VIEW, act)

    await fireEvent.click(screen.getByRole('button', { name: `${ES.label}: Model Two · high` }))
    await tick()
    expect(screen.getByRole('dialog', { name: ES.label })).toBeTruthy()
    expect(screen.getByRole('button', { name: ES.refresh }).getAttribute('title')).toBe(ES.refresh)
    const close = screen.getByRole('button', { name: ES.close })
    expect(close.getAttribute('title')).toBe(ES.close)
    expect(close.querySelector('svg')).not.toBeNull()
    expect(screen.getByRole('radio', { name: 'Model Two' }).getAttribute('aria-checked')).toBe(
      'true',
    )

    await fireEvent.click(screen.getByRole('radio', { name: 'Model One' }))
    await settle()

    expect(seen).toEqual([
      { kind: 'chatModel', chat: ROW.id, provider: 'prov', model_id: 'm1' },
    ])
    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('picks a thinking level for THIS chat', async () => {
    const { act, seen } = recorder()
    mount(COMPOSER_VIEW, act)

    await fireEvent.click(screen.getByRole('button', { name: `${ES.label}: Model Two · high` }))
    await tick()
    expect(screen.getByRole('radio', { name: 'high' }).getAttribute('aria-checked')).toBe('true')

    await fireEvent.click(screen.getByRole('radio', { name: 'low' }))
    await settle()

    expect(seen).toEqual([{ kind: 'chatEffort', chat: ROW.id, level: 'low' }])
  })

  it('asks the chat child for its options again with Update options', async () => {
    const { act, seen } = recorder()
    mount(COMPOSER_VIEW, act)

    await fireEvent.click(screen.getByRole('button', { name: `${ES.label}: Model Two · high` }))
    await tick()
    await fireEvent.click(screen.getByRole('button', { name: ES.refresh }))
    await settle()

    expect(seen).toEqual([{ kind: 'chatComposer', chat: ROW.id }])
    expect(screen.getByRole('dialog', { name: ES.label })).toBeTruthy()
  })

  it('words the empty lists and shows the refusal sentence, keeping the sheet', async () => {
    const { act } = recorder({ ok: false, failure: 'gone', status: 404 })
    mount(
      { model: null, thinking_level: null, thinking_levels: [], models: [], context: null },
      act,
    )

    await fireEvent.click(
      screen.getByRole('button', { name: `${ES.label}: ${ES.unknown} · ${ES.unknown}` }),
    )
    await tick()
    expect(screen.getByText(ES.noModels)).toBeTruthy()
    expect(screen.getByText(ES.noLevels)).toBeTruthy()

    await fireEvent.click(screen.getByRole('button', { name: ES.refresh }))
    await settle()

    expect(screen.getByRole('alert').textContent).toBe(COMPOSER.refusals.gone)
    expect(screen.getByRole('dialog', { name: ES.label })).toBeTruthy()
  })

  it('disables both header icon buttons while an update is in flight', async () => {
    let release: (outcome: ActOutcome) => void = () => {}
    const act: Act = () =>
      new Promise<ActOutcome>((resolve) => {
        release = resolve
      })
    mount(COMPOSER_VIEW, act)

    await fireEvent.click(screen.getByRole('button', { name: `${ES.label}: Model Two · high` }))
    await tick()
    await fireEvent.click(screen.getByRole('button', { name: ES.refresh }))
    await tick()
    expect(
      (screen.getByRole('button', { name: ES.refreshing }) as HTMLButtonElement).disabled,
    ).toBe(true)
    expect((screen.getByRole('button', { name: ES.close }) as HTMLButtonElement).disabled).toBe(
      true,
    )
    release({ ok: true, queued: false, stopped: false })
    await settle()
    expect((screen.getByRole('button', { name: ES.refresh }) as HTMLButtonElement).disabled).toBe(
      false,
    )
  })
})
