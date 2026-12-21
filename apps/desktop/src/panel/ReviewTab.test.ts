// The Revisión tab's review-mode switch: the two stored settings the child
// reports (`scopes.global` / `scopes.clone`) with their states and buttons, the
// confirmation the child asks a human for (title and message verbatim, only
// Confirm resends), and the refusals worded from the child's error code.

import '../test-support/dom-env'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { PanelReviewView, PanelView_Serialize as PanelView } from '../contract/bindings'
import { adoptLanguage } from '../i18n/language.svelte'
import { handlerArgs, resetTauriMock, setHandler } from '../test-support/tauri-mock'
import ReviewTab from './ReviewTab.svelte'

vi.mock('@tauri-apps/api/core', () => import('../test-support/tauri-mock').then((m) => m.coreModule()))
vi.mock('@tauri-apps/api/event', () => import('../test-support/tauri-mock').then((m) => m.eventModule()))

beforeEach(() => {
  resetTauriMock()
  setHandler('set_review_mode', () => ({}))
  setHandler('confirm_review_mode', () => ({}))
  adoptLanguage('es')
})

afterEach(cleanup)

function panelWith(review: Partial<PanelReviewView>): PanelView {
  return {
    review: {
      effective: 'disabled',
      source: 'clone',
      global: 'enabled',
      clone: 'disabled',
      change: null,
      state: null,
      label: null,
      scope: null,
      ...review,
    },
  } as unknown as PanelView
}

describe('the review-mode switch (Revisión tab)', () => {
  it('draws both stored settings with their states, the effective line and the hint', () => {
    render(ReviewTab, { panel: panelWith({}) })

    expect(screen.getByRole('heading', { name: 'Modo de revisión' })).toBeTruthy()
    expect(screen.getByText('Desactivada para este repositorio.')).toBeTruthy()
    expect(screen.getByText('Este repositorio')).toBeTruthy()
    expect(screen.getByText('Todos los repositorios')).toBeTruthy()
    expect(screen.queryByText('Sin datos')).toBeNull()
    expect(screen.getByRole('button', { name: 'Activar' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Desactivar' })).toBeTruthy()
    expect(screen.getByText('Te pedimos que confirmes antes de que cambie algo.')).toBeTruthy()
  })

  it('asks to turn this repository on with its own scope', async () => {
    render(ReviewTab, { panel: panelWith({ clone: 'disabled', global: 'enabled' }) })

    await fireEvent.click(screen.getByRole('button', { name: 'Activar' }))

    await waitFor(() =>
      expect(handlerArgs('set_review_mode')).toEqual([{ enabled: true, scope: 'clone' }]),
    )
  })

  it('asks to turn the machine-wide setting off from its own row', async () => {
    render(ReviewTab, { panel: panelWith({ clone: 'unset', global: 'enabled' }) })

    await fireEvent.click(screen.getByRole('button', { name: 'Desactivar' }))

    await waitFor(() =>
      expect(handlerArgs('set_review_mode')).toEqual([{ enabled: false, scope: 'global' }]),
    )
  })

  it('shows the child confirmation verbatim and resends only on Confirm', async () => {
    const confirming = panelWith({
      change: {
        status: 'confirmation-required',
        enabled: false,
        scope: 'global',
        title: '¿Desactivar el modo de revisión en toda la máquina?',
        message: 'El desarrollo guiado por recibos está activo. Las revisiones quedan apagadas en todos los repositorios.',
        changed: null,
        error: null,
      },
    })
    render(ReviewTab, { panel: confirming })

    const box = screen.getByRole('alertdialog')
    expect(box.textContent).toContain('¿Desactivar el modo de revisión en toda la máquina?')
    expect(box.textContent).toContain('El desarrollo guiado por recibos está activo.')

    await fireEvent.click(screen.getByRole('button', { name: 'Cancelar' }))
    expect(handlerArgs('confirm_review_mode')).toEqual([])
    expect(screen.queryByRole('alertdialog')).toBeNull()

    cleanup()
    render(ReviewTab, { panel: confirming })
    await fireEvent.click(screen.getByRole('button', { name: 'Confirmar' }))

    await waitFor(() => expect(handlerArgs('confirm_review_mode')).toHaveLength(1))
  })

  it('words a refusal from the child error code', () => {
    render(ReviewTab, {
      panel: panelWith({
        change: {
          status: 'refused',
          enabled: null,
          scope: null,
          title: null,
          message: null,
          changed: null,
          error: 'review_mode_busy',
        },
      }),
    })

    expect(screen.getByRole('alert').textContent).toBe(
      'Ya hay un cambio en curso. Probá de nuevo en un momento.',
    )
  })
})
