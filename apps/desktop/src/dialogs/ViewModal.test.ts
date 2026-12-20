// The shared view modal (modals-views T1, S2): Uso and Perfil open over the chat
// as modal dialogs with a title and a close control, bounded to the window with
// an internal scroll, closing on Escape and on that control. Escape yields first
// to a nested dialog, a popover, or a field that owns the keyboard.
import '../test-support/dom-env'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte'
import { createRawSnippet } from 'svelte'
import { APP_CSS } from '../styles/sheet'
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
    // The default (non-bare) header carries no subtitle, no extra action, no
    // title emphasis and no content-fit variant.
    expect(document.querySelector('.vm-sub')).toBeNull()
    expect(document.querySelector('.vm-head.title-large')).toBeNull()
    expect(document.querySelector('.dlg.view-modal.fit')).toBeNull()
    expect(document.querySelector('.vm-action')).toBeNull()
    expect(document.querySelector('.dlg.view-modal.profile-wide')).toBeNull()
  })

  it('emphasizes the title and fits its content only when asked, with an optional header action', () => {
    const children = createRawSnippet(() => ({ render: () => '<p>Modal body</p>' }))
    const headerAction = createRawSnippet(() => ({
      render: () => '<button class="vm-action" type="button">Refresh</button>',
    }))
    render(ViewModal, {
      props: {
        open: true,
        title: 'Usage limits',
        titleLarge: true,
        fit: true,
        closeLabel: 'Close',
        children,
        headerAction,
      },
    })

    expect(screen.getByRole('heading', { name: 'Usage limits' })).toBeTruthy()
    expect(screen.queryByText('Now')).toBeNull()
    expect(screen.queryByText('Ahora')).toBeNull()
    expect(screen.getByRole('button', { name: 'Refresh' })).toBeTruthy()
    expect(screen.getByRole('button', { name: 'Close' })).toBeTruthy()
    expect(document.querySelector('.vm-head.title-large')).toBeTruthy()
    expect(document.querySelector('.dlg.view-modal.fit')).toBeTruthy()
    expect(document.querySelector('.vm-sub')).toBeNull()
    expect(document.querySelector('.vm-head.with-sub')).toBeNull()
  })

  it('draws a bare header with only a visually hidden accessible title and no shared title row', () => {
    const children = createRawSnippet(() => ({ render: () => '<p>Profile body</p>' }))
    render(ViewModal, {
      props: {
        open: true,
        title: 'Profile',
        titleName: 'Profile',
        bare: true,
        closeLabel: 'Close',
        children,
      },
    })

    expect(screen.getByRole('dialog', { name: 'Profile' })).toBeTruthy()
    expect(screen.getByRole('heading', { name: 'Profile' })).toBeTruthy()
    expect(screen.getByText('Profile body')).toBeTruthy()
    expect(document.querySelector('.vm-head')).toBeNull()
    expect(document.querySelector('.vm-sr')).toBeTruthy()
    // The view draws its own close control in the bare layout.
    expect(screen.queryByRole('button', { name: 'Close' })).toBeNull()
    expect(document.querySelector('.dlg.view-modal.profile-wide')).toBeNull()
  })

  it('marks the wide Perfil card only when asked, leaving the Usage modal at the shared width', () => {
    const children = createRawSnippet(() => ({ render: () => '<p>Profile body</p>' }))
    render(ViewModal, {
      props: {
        open: true,
        title: 'Profile',
        titleName: 'Profile',
        bare: true,
        profileWide: true,
        closeLabel: 'Close',
        children,
      },
    })

    expect(document.querySelector('.dlg.view-modal.profile-wide')).toBeTruthy()
    expect(document.querySelector('.dlg.view-modal.fit')).toBeNull()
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

  it('styles the emphasized title and the content-fit variant without changing the plain header', () => {
    const head = ruleIn(APP_CSS, '.vm-head')
    expect(head).toContain('display: flex')
    expect(ruleIn(APP_CSS, '.vm-head .dt')).toContain('flex: 1')
    const large = ruleIn(APP_CSS, '.vm-head.title-large .dt')
    expect(large).toContain('font-size: 20px')
    expect(large).toContain('font-weight: 700')
    expect(large).toContain('line-height: 1.2')
    expect(ruleIn(APP_CSS, '.vm-sub')).toBe('')
    expect(ruleIn(APP_CSS, '.vm-head.with-sub .dt')).toBe('')
    const fit = ruleIn(APP_CSS, '.dlg.view-modal.fit')
    expect(fit).toContain('height: auto')
    expect(fit).toContain('max-height: calc(100vh - 48px)')
    expect(ruleIn(APP_CSS, '.dlg.view-modal.fit .vm-body')).toContain('flex: 1 1 auto')
    const sr = ruleIn(APP_CSS, '.vm-sr')
    expect(sr).toContain('position: absolute')
    expect(sr).toContain('width: 1px')
    expect(sr).toContain('clip: rect(0 0 0 0)')
  })
})
