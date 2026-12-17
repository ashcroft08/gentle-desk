// A chat header DRAWN from its dictionary (0.2.0, S2, S3; status-panel S11): one
// local language write redraws the pencil, the Perfil button and the panel toggle
// with the count on it in the same tick - no push, no restart (S2) - while the
// count itself stays the number Rust pushed, never a word of ours (D7).
//
// The English words are asserted literally: they are what the artboards draw. The
// two columns themselves are pinned in `copy.test.ts`.
import '../test-support/dom-env'
import { afterEach, describe, expect, it } from 'vitest'
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte'
import { tick } from 'svelte'
import { setLanguage } from '../i18n/language.svelte'
import Header from './Header.svelte'

afterEach(cleanup)

describe('a drawn header', () => {
  it('flips the header pencil and the field it opens in the same tick', async () => {
    setLanguage('en')
    render(Header, { props: { title: 'Idle one' } })

    expect(screen.getByRole('button', { name: 'Rename chat' })).toBeTruthy()

    setLanguage('es')
    await tick()

    const pencil = screen.getByRole('button', { name: 'Renombrar el chat' })
    expect(pencil.getAttribute('data-tip')).toBe('Renombrar el chat')
    await fireEvent.click(pencil)
    expect(screen.getByRole('textbox', { name: 'Nombre del chat' })).toBeTruthy()

    setLanguage('en')
  })

  it('flips the Perfil button and the way back it names once pressed (S11)', async () => {
    setLanguage('en')
    render(Header, { props: { title: 'Idle one', profileOpen: true } })

    expect(screen.getByRole('button', { name: 'Profile' }).getAttribute('data-tip')).toBe(
      'Back to chat',
    )

    setLanguage('es')
    await tick()

    const button = screen.getByRole('button', { name: 'Perfil' })
    expect(button.getAttribute('data-tip')).toBe('Volver al chat')
    expect(button.getAttribute('aria-pressed')).toBe('true')

    setLanguage('en')
  })

  it('flips the Usage button and the way back it names once pressed (S1)', async () => {
    setLanguage('en')
    render(Header, { props: { title: 'Idle one', usageOpen: true } })

    expect(screen.getByRole('button', { name: 'Usage' }).getAttribute('data-tip')).toBe(
      'Back to chat',
    )

    setLanguage('es')
    await tick()

    const button = screen.getByRole('button', { name: 'Uso' })
    expect(button.getAttribute('data-tip')).toBe('Volver al chat')
    expect(button.getAttribute('aria-pressed')).toBe('true')

    setLanguage('en')
  })

  it('names the panel toggle with its count in the language of the moment (S11)', async () => {
    setLanguage('en')
    render(Header, { props: { title: 'Busy one', running: 2 } })

    expect(screen.getByRole('button', { name: 'Status panel, 2 agents working' })).toBeTruthy()

    setLanguage('es')
    await tick()

    const toggle = screen.getByRole('button', { name: 'Panel de estado, 2 agentes trabajando' })
    // The badge is the count itself: it does not change with the language.
    expect(toggle.querySelector('.sp-count')?.textContent).toBe('2')

    setLanguage('en')
  })
})
