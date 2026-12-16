// One stored session, read only (phone-sessions S2, S4; artboard B, E, E2, F2):
// the badge that says nothing here starts anything, the bounded tail in the open
// chat's own rows, the two states that say why there is no transcript, and the
// session that left the computer.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { adoptLanguage } from '../../../src/i18n/language.svelte'
import type { Act, ActOutcome, ActRequest } from '../act'
import { message, savedRow, savedThread, tool } from '../../../src/test-support/phone'
import { phoneCopy } from '../copy'
import Saved from './Saved.svelte'

const ES = phoneCopy('es')
const EN = phoneCopy('en')
const ROW = savedRow('a1b2c3', {
  title: 'Fix the sidebar mark',
  workspace: 'gentle-desk',
  message_count: 41,
})

const ITEMS = [
  message('msg-1', 'User', 'Corre los tests del core y dime cuantos pasaron.'),
  tool('tool-1'),
  message('msg-2', 'Assistant', 'Pasaron **463** tests, 0 fallaron.'),
]

// The page adopts the desktop's language when the first snapshot lands
// (`App.svelte`), which is what makes the reused rows read Spanish too.
beforeEach(() => adoptLanguage('es'))

afterEach(cleanup)

/** An `act` that records what it was asked and answers one success. */
function recorder() {
  const seen: ActRequest[] = []
  const act: Act = async (request) => {
    seen.push(request)
    return { ok: true, queued: false, stopped: false, chat: 'session:a1b2c3', state: 'opened' }
  }
  return { act, seen }
}

describe('a stored session, read only', () => {
  it('draws the read-only preview strip instead of the old notice', () => {
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { items: ITEMS }),
      copy: ES,
      language: 'es',
      onBack: () => {},
      onDone: () => {},
    })

    expect(screen.getByText('Vista rápida \u00b7 Últimos turnos')).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Cargar todo' })).toBeTruthy()
    expect(screen.queryByText('Este chat está en tu computadora')).toBeNull()
    expect(screen.queryByText('Aquí lo ves en solo lectura.')).toBeNull()
  })

  it('opens the full chat from the strip, and disables it while that runs', async () => {
    const seen: ActRequest[] = []
    let release: (outcome: ActOutcome) => void = () => {}
    const act: Act = (request) => {
      seen.push(request)
      return new Promise<ActOutcome>((resolve) => {
        release = resolve
      })
    }
    const onDone = vi.fn()
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { items: ITEMS }),
      copy: ES,
      language: 'es',
      act,
      onBack: () => {},
      onDone,
    })

    await fireEvent.click(screen.getByRole('button', { name: 'Cargar todo' }))
    expect(screen.getByRole('button', { name: 'Cargando todo…' }).hasAttribute('disabled')).toBe(
      true,
    )

    release({ ok: true, queued: false, stopped: false, chat: 'session:a1b2c3', state: 'opened' })
    await settle()

    expect(seen).toEqual([{ kind: 'continue', session: 'a1b2c3' }])
    expect(onDone).toHaveBeenCalledWith({
      ok: true,
      chat: 'session:a1b2c3',
      state: 'opened',
      sent: false,
    })
  })

  it("draws the tail with the window's own rows, the tool card included", () => {
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { items: ITEMS }),
      copy: ES,
      language: 'es',
      onBack: () => {},
      onDone: () => {},
    })

    expect(screen.getByText('Corre los tests del core y dime cuantos pasaron.')).toBeTruthy()
    // The tool card is the desktop's component, collapsed at its own state.
    expect(screen.getAllByText('bash').length).toBeGreaterThan(0)
    expect(screen.getByText('463').tagName).toBe('STRONG')
  })

  it('says which earlier turns the tail left out', () => {
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { items: ITEMS, dropped: 120 }),
      copy: ES,
      language: 'es',
      onBack: () => {},
      onDone: () => {},
    })

    expect(screen.getByText('No se muestran los turnos anteriores')).toBeTruthy()
  })

  it('says a session too long to preview, with the card and one clear open action', () => {
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { state: 'TooLong', items: ITEMS }),
      copy: ES,
      language: 'es',
      onBack: () => {},
      onDone: () => {},
    })

    expect(screen.getByText('No se puede previsualizar aquí')).toBeTruthy()
    expect(
      screen.getByText(
        'Esta sesión supera los 8 MiB. Cargala completa para verla y seguir escribiendo.',
      ),
    ).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Cargar chat completo' })).toBeTruthy()
    // One clear primary: no preview strip duplicating the open action.
    expect(screen.queryByText('Vista rápida \u00b7 Últimos turnos')).toBeNull()
    expect(screen.queryByRole('button', { name: 'Cargar todo' })).toBeNull()
    // Never a partial guess at what the file held…
    expect(screen.queryByText('Corre los tests del core y dime cuantos pasaron.')).toBeNull()
    // …and the session can still be resumed: the composer stays enabled.
    expect(screen.getByRole('textbox')).toBeTruthy()
    expect(screen.getByPlaceholderText('Escribe un mensaje…')).toBeTruthy()
    expect(screen.getByText('O escribí un mensaje para retomarlo.')).toBeTruthy()
  })

  it('opens the full chat from the too-long card, and disables it while that runs', async () => {
    const seen: ActRequest[] = []
    let release: (outcome: ActOutcome) => void = () => {}
    const act: Act = (request) => {
      seen.push(request)
      return new Promise<ActOutcome>((resolve) => {
        release = resolve
      })
    }
    const onDone = vi.fn()
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { state: 'TooLong', items: ITEMS }),
      copy: ES,
      language: 'es',
      act,
      onBack: () => {},
      onDone,
    })

    await fireEvent.click(screen.getByRole('button', { name: 'Cargar chat completo' }))
    expect(
      screen.getByRole('button', { name: 'Cargando chat completo…' }).hasAttribute('disabled'),
    ).toBe(true)

    release({ ok: true, queued: false, stopped: false, chat: 'session:a1b2c3', state: 'opened' })
    await settle()

    expect(seen).toEqual([{ kind: 'continue', session: 'a1b2c3' }])
    expect(onDone).toHaveBeenCalledWith({
      ok: true,
      chat: 'session:a1b2c3',
      state: 'opened',
      sent: false,
    })
  })

  it('says a file it could not read, with the same honest card and open action', () => {
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { state: 'Unreadable' }),
      copy: ES,
      language: 'es',
      onBack: () => {},
      onDone: () => {},
    })

    expect(screen.getByText('No se puede previsualizar aquí')).toBeTruthy()
    expect(
      screen.getByText('No se pudo leer el archivo de la sesión en tu computadora.'),
    ).toBeTruthy()
    expect(screen.queryByText(/8 MiB/)).toBeNull()
    expect(screen.getByRole('button', { name: 'Cargar chat completo' })).toBeTruthy()
    expect(screen.queryByText('Vista rápida \u00b7 Últimos turnos')).toBeNull()
    expect(screen.getByText('O escribí un mensaje para retomarlo.')).toBeTruthy()
  })

  it('says when the session is no longer on this computer, with the one way out', async () => {
    const onBack = vi.fn()
    render(Saved, {
      session: 'a1b2c3',
      thread: null,
      gone: true,
      copy: ES,
      language: 'es',
      onBack,
      onDone: () => {},
    })

    expect(screen.getByText('Esa sesión ya no está en tu computadora')).toBeTruthy()
    // Nothing can be resumed from an id the computer does not hold: no composer.
    expect(screen.queryByRole('textbox')).toBeNull()
    await fireEvent.click(screen.getByRole('button', { name: 'Volver al historial' }))
    expect(onBack).toHaveBeenCalledTimes(1)
  })

  it('draws the dormant composer, and resumes the session with what was written', async () => {
    const onDone = vi.fn()
    const { act, seen } = recorder()
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { items: ITEMS }),
      copy: ES,
      language: 'es',
      act,
      onBack: () => {},
      onDone,
    })

    // The strip carries the one primary action, and the composer says what
    // sending does in the artboard's hint (S4).
    expect(screen.getByPlaceholderText('Escribe un mensaje…')).toBeTruthy()
    expect(screen.getByText('Escribí un mensaje para retomarlo.')).toBeTruthy()
    expect(
      screen.queryByText('También puedes escribir un mensaje: se abre en tu computadora y se envía.'),
    ).toBeNull()
    expect(screen.getByRole('button', { name: 'Cargar todo' })).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'Abrir en tu computadora' })).toBeNull()
    expect(screen.queryByRole('button', { name: /Continuar/ })).toBeNull()
    expect(screen.queryByRole('button', { name: 'Solo abrir' })).toBeNull()

    await fireEvent.input(screen.getByRole('textbox'), { target: { value: 'Ahora probá con 1200 px' } })
    await fireEvent.click(screen.getByRole('button', { name: 'Enviar y abrir' }))
    await settle()

    expect(seen).toEqual([
      { kind: 'continue', session: 'a1b2c3' },
      { kind: 'send', chat: 'session:a1b2c3', text: 'Ahora probá con 1200 px' },
    ])
    expect(onDone).toHaveBeenCalledWith({
      ok: true,
      chat: 'session:a1b2c3',
      state: 'opened',
      sent: true,
    })
  })

  it('writes the same screen in English', () => {
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { items: ITEMS }),
      copy: EN,
      language: 'en',
      onBack: () => {},
      onDone: () => {},
    })

    expect(screen.getByText('Quick view \u00b7 Latest turns')).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Load all' })).toBeTruthy()
    expect(screen.queryByText('This chat is on your computer')).toBeNull()
    expect(screen.queryByText('Shown here read-only.')).toBeNull()
    expect(screen.getByPlaceholderText('Write a message…')).toBeTruthy()
    expect(screen.getByText('Write a message to resume it.')).toBeTruthy()
    expect(screen.queryByRole('button', { name: 'Open on your computer' })).toBeNull()
    expect(screen.queryByRole('button', { name: 'Just open' })).toBeNull()
  })

  it('writes the too-long and unreadable cards in English', () => {
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { state: 'TooLong', items: ITEMS }),
      copy: EN,
      language: 'en',
      onBack: () => {},
      onDone: () => {},
    })

    expect(screen.getByText('This cannot be previewed here')).toBeTruthy()
    expect(
      screen.getByText(
        'This session is over 8 MiB. Load it in full to see it and keep writing.',
      ),
    ).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Load full chat' })).toBeTruthy()
    expect(screen.queryByText('Quick view \u00b7 Latest turns')).toBeNull()
    expect(screen.getByPlaceholderText('Write a message…')).toBeTruthy()
    expect(screen.getByText('Or write a message to resume it.')).toBeTruthy()

    cleanup()
    render(Saved, {
      session: 'a1b2c3',
      thread: savedThread(ROW, { state: 'Unreadable' }),
      copy: EN,
      language: 'en',
      onBack: () => {},
      onDone: () => {},
    })

    expect(screen.getByText('This cannot be previewed here')).toBeTruthy()
    expect(
      screen.getByText('The session file could not be read on your computer.'),
    ).toBeTruthy()
    expect(screen.queryByText(/8 MiB/)).toBeNull()
    expect(screen.getByRole('button', { name: 'Load full chat' })).toBeTruthy()
  })
})

/** Lets the request's continuation and Svelte's update both land. */
async function settle(): Promise<void> {
  await Promise.resolve()
  await new Promise((resolve) => setTimeout(resolve, 0))
}
