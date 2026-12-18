// The shared view modal (modals-views T1, S2): Uso and Perfil open over the chat
// as modal dialogs with a title and a close control, bounded to the window with
// an internal scroll, closing on Escape and on that control. Escape yields first
// to a nested dialog, a popover, or a field that owns the keyboard.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { createRawSnippet } from 'svelte'
import APP_CSS from '../app.css?raw'
import ViewModal from './ViewModal.svelte'
import ViewModalHost from '../test-support/ViewModalHost.svelte'

afterEach(cleanup)

/** The body of the first rule whose selector is exactly `selector`, in `sheet`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

describe('the view modal', () => {
  it('draws a modal dialog with a title, a close control and its body', () => {
    render(ViewModalHost)

    const dialog = screen.getByRole('dialog', { name: 'Usage' })
    expect(dialog.getAttribute('aria-modal')).toBe('true')
    expect(screen.getByRole('heading', { name: 'Usage' })).toBeTruthy()
    expect(screen.getByText('Modal body')).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Close' })).toBeTruthy()
    // The default header carries no subtitle and no extra action.
    expect(document.querySelector('.vm-sub')).toBeNull()
    expect(document.querySelector('.vm-action')).toBeNull()
  })

  it('draws an optional subtitle beside the title and an optional header action', () => {
    const children = createRawSnippet(() => ({ render: () => '<p>Modal body</p>' }))
    const headerAction = createRawSnippet(() => ({
      render: () => '<button class="vm-action" type="button">Refresh</button>',
    }))
    render(ViewModal, {
      props: {
        open: true,
        title: 'Usage limits',
        subtitle: 'Now',
        closeLabel: 'Close',
        children,
        headerAction,
      },
    })

    expect(screen.getByRole('heading', { name: 'Usage limits' })).toBeTruthy()
    expect(screen.getByText('Now')).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Refresh' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Close' })).toBeTruthy()
    expect(document.querySelector('.vm-head.with-sub')).toBeTruthy()
  })

  it('closes from its close control and reports the close', async () => {
    const onClose = vi.fn()
    render(ViewModalHost, { props: { onClose } })

    await fireEvent.click(screen.getByRole('button', { name: 'Close' }))

    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('closes on Escape and reports the close', async () => {
    const onClose = vi.fn()
    render(ViewModalHost, { props: { onClose } })

    await fireEvent.keyDown(document.body, { key: 'Escape' })

    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
    expect(onClose).toHaveBeenCalledTimes(1)
  })

  it('leaves Escape to a nested dialog or alertdialog without closing itself', async () => {
    const onClose = vi.fn()
    render(ViewModalHost, { props: { onClose } })
    const inner = document.createElement('div')
    inner.setAttribute('role', 'dialog')
    document.body.append(inner)
    try {
      await fireEvent.keyDown(inner, { key: 'Escape' })
      expect(screen.getByRole('dialog', { name: 'Usage' })).toBeTruthy()
      expect(onClose).not.toHaveBeenCalled()
    } finally {
      inner.remove()
    }

    const alert = document.createElement('div')
    alert.setAttribute('role', 'alertdialog')
    document.body.append(alert)
    try {
      await fireEvent.keyDown(alert, { key: 'Escape' })
      expect(screen.getByRole('dialog', { name: 'Usage' })).toBeTruthy()
      expect(onClose).not.toHaveBeenCalled()
    } finally {
      alert.remove()
    }

    // With the nested layer gone, Escape is the modal's own again.
    await fireEvent.keyDown(document.body, { key: 'Escape' })
    await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull())
  })

  it('leaves Escape to a text field inside it without closing itself', async () => {
    const onClose = vi.fn()
    render(ViewModalHost, { props: { onClose } })
    const dialog = screen.getByRole('dialog', { name: 'Usage' })
    const field = document.createElement('input')
    dialog.append(field)
    field.focus()
    try {
      await fireEvent.keyDown(field, { key: 'Escape' })
      expect(screen.getByRole('dialog', { name: 'Usage' })).toBeTruthy()
      expect(onClose).not.toHaveBeenCalled()
    } finally {
      field.remove()
    }
  })

  it('is wide, bounded to the window, and scrolls inside its body', () => {
    // The card stays within the window with its own scrolling body: `.dlg.wide`
    // gives it the 760px width, `.dlg.view-modal` bounds its height and removes
    // the transform so nested fixed dialogs stay positioned on the window.
    expect(ruleIn(APP_CSS, '.dlg.wide')).toContain('width: min(760px, calc(100vw - 48px))')
    const modal = ruleIn(APP_CSS, '.dlg.view-modal')
    expect(modal).toContain('max-height:')
    expect(modal).toContain('height:')
    expect(modal).toContain('transform: none')
    expect(modal).toContain('overflow: hidden')
    const body = ruleIn(APP_CSS, '.vm-body')
    expect(body).toContain('min-height: 0')
    expect(body).toContain('overflow: hidden')
    // The contents scroll inside that body (the Usage pane and the Profile tab).
    expect(ruleIn(APP_CSS, '.settings-pane')).toContain('overflow-y: auto')
  })

  it('styles the optional subtitle and header action without changing the plain header', () => {
    const head = ruleIn(APP_CSS, '.vm-head')
    expect(head).toContain('display: flex')
    expect(ruleIn(APP_CSS, '.vm-head .dt')).toContain('flex: 1')
    expect(ruleIn(APP_CSS, '.vm-sub')).toContain('color: var(--muted)')
    expect(ruleIn(APP_CSS, '.vm-head.with-sub .dt')).toContain('font-weight: 700')
  })
})
