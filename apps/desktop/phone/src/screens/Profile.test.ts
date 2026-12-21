// The Profile tab (pwa-parity S11, T13c): read-only bound/default profiles,
// definitions and pins; refresh once per chat open, apply with busy disable and
// the child's answer rendered only from the snapshot, and the tokenless
// confirmation prompt.

import '../../../src/test-support/dom-env'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/svelte'
import { tick } from 'svelte'
import { afterEach, describe, expect, it } from 'vitest'
import type { PhoneProfileView_Serialize as ProfileView } from '../../../src/phone/contract'
import { chat, detail } from '../../../src/test-support/phone'
import type { Act, ActOutcome, ActRequest } from '../act'
import { profileCopy } from '../profile/copy'
import { phoneProfile } from '../test-support/profile'
import Profile from './Profile.svelte'

const ES = profileCopy('es')
const EN = profileCopy('en')
const ROW = chat('chat-one', { title: 'Perfil del chat' })
const OK: ActOutcome = { ok: true, queued: false, stopped: false }
const CONFIRMATION = {
  profile: 'team',
  mode: 'default' as const,
  title: '¿Hacer predeterminado team?',
  message: 'Se cambiará el perfil predeterminado del espacio de trabajo.',
}

function recorder(outcome: ActOutcome = OK) {
  const seen: ActRequest[] = []
  const act: Act = async (request) => {
    seen.push(request)
    return outcome
  }
  return { act, seen }
}

function pending() {
  const seen: ActRequest[] = []
  const waiting: ((outcome: ActOutcome) => void)[] = []
  const act: Act = (request) => {
    seen.push(request)
    return new Promise<ActOutcome>((resolve) => {
      waiting.push(resolve)
    })
  }
  return {
    act,
    seen,
    finish: (index: number, outcome: ActOutcome = OK) => waiting[index](outcome),
  }
}

async function settle(): Promise<void> {
  for (let turn = 0; turn < 4; turn += 1) {
    await Promise.resolve()
    await new Promise((resolve) => setTimeout(resolve, 0))
    await tick()
  }
}

type Props = {
  profile?: ProfileView | null
  row?: ReturnType<typeof chat>
  active?: boolean
  act?: Act
  language?: 'es' | 'en'
}

function viewProps({ profile = null, row = ROW, active = true, act = recorder().act, language = 'es' }: Props = {}) {
  return {
    detail: detail(row, { profile: profile ?? undefined }),
    language,
    active,
    act,
  }
}

function page(props: Props = {}) {
  return render(Profile, viewProps(props))
}

afterEach(cleanup)

describe('the Profile tab activation', () => {
  it('sends profileRefresh once when the tab becomes active and on a chat switch, never on snapshot pushes', async () => {
    const calls = recorder()
    const view = render(Profile, viewProps({ active: false, act: calls.act }))
    await settle()
    expect(calls.seen).toEqual([])

    await view.rerender(viewProps({ active: true, act: calls.act }))
    await settle()
    expect(calls.seen).toEqual([{ kind: 'profileRefresh', chat: 'chat-one' }])

    await view.rerender(viewProps({ active: true, act: calls.act, profile: phoneProfile() }))
    await settle()
    expect(calls.seen).toHaveLength(1)

    const other = chat('chat-two', { title: 'Otro chat' })
    await view.rerender(
      viewProps({
        active: true,
        act: calls.act,
        row: other,
        profile: phoneProfile({ chat_id: 'chat-two' }),
      }),
    )
    await settle()
    expect(calls.seen).toEqual([
      { kind: 'profileRefresh', chat: 'chat-one' },
      { kind: 'profileRefresh', chat: 'chat-two' },
    ])
  })

  it('ignores a stale refresh answer after switching chat', async () => {
    const calls = pending()
    const view = render(Profile, viewProps({ act: calls.act }))
    await settle()
    expect(calls.seen).toEqual([{ kind: 'profileRefresh', chat: 'chat-one' }])

    const other = chat('chat-two')
    await view.rerender(viewProps({ act: calls.act, row: other }))
    await settle()
    expect(calls.seen).toEqual([
      { kind: 'profileRefresh', chat: 'chat-one' },
      { kind: 'profileRefresh', chat: 'chat-two' },
    ])

    calls.finish(0, { ok: false, failure: 'network', status: null })
    await settle()
    expect(screen.queryByRole('alert')).toBeNull()
    calls.finish(1)
    await settle()
    expect(screen.queryByRole('alert')).toBeNull()
  })
})

describe('the Profile tab read-only content', () => {
  it('draws the bound profile, definitions summary and pins without edit or save controls', async () => {
    page({ profile: phoneProfile(), act: recorder().act })
    await settle()

    expect(screen.getByRole('heading', { name: ES.sections.thisChat })).toBeTruthy()
    expect(screen.getByRole('heading', { name: ES.sections.profiles })).toBeTruthy()
    expect(screen.getByRole('heading', { name: ES.sections.pins })).toBeTruthy()
    expect(screen.getAllByText('fast').length).toBeGreaterThan(0)
    expect(screen.getByText(ES.bound.fromSession('session'))).toBeTruthy()
    expect(screen.getByText(ES.bound.defaultProfile('team'))).toBeTruthy()

    expect(screen.getAllByText(ES.profiles.modes['full-delegation']).length).toBe(1)
    expect(screen.getByText(ES.profiles.modes.organic)).toBeTruthy()
    expect(screen.getByText(ES.profiles.controlledOn)).toBeTruthy()
    expect(screen.getByText(ES.profiles.controlledOff)).toBeTruthy()
    expect(screen.getByText(ES.profiles.agentCount(2))).toBeTruthy()
    expect(screen.getByText(ES.profiles.agentCount(1))).toBeTruthy()
    expect(screen.getAllByText(ES.profiles.chainCount(1))).toHaveLength(2)
    const details = [...document.querySelectorAll<HTMLDetailsElement>('.pwa-profile-detail')]
    expect(details).toHaveLength(2)
    expect(details[0].open).toBe(false)
    expect(within(details[0]).getByText(ES.profiles.details)).toBeTruthy()
    expect(within(details[0]).getByText(ES.profiles.agents(['orchestrator', 'worker']))).toBeTruthy()
    expect(within(details[0]).getByText(ES.profiles.chains(['*']))).toBeTruthy()
    expect(within(details[1]).getByText(ES.profiles.chains(['worker']))).toBeTruthy()
    await fireEvent.click(within(details[0]).getByText(ES.profiles.details))
    await tick()
    expect(details[0].open).toBe(true)
    expect(screen.getByRole('button', { name: ES.refresh }).getAttribute('title')).toBe(ES.refresh)

    expect(screen.getByText(ES.pins.layer('repo'))).toBeTruthy()
    expect(screen.getByText(ES.pins.layer('local'))).toBeTruthy()
    expect(screen.getByText(ES.pins.marks.winner)).toBeTruthy()
    expect(screen.getAllByText(ES.pins.none).length).toBeGreaterThan(0)
    expect(screen.getByText(ES.editNote)).toBeTruthy()

    const editOnly = /Guardar|Save|Crear|Create|Nuevo|New|Renombrar|Rename|Borrar|Delete|Duplicar|Duplicate|Eliminar/i
    for (const button of screen.queryAllByRole('button')) {
      expect(button.textContent?.trim() ?? '').not.toMatch(editOnly)
    }
    expect(screen.queryByRole('textbox')).toBeNull()
    expect(screen.getAllByRole('combobox')).toHaveLength(1)
  })

  it('says the chat uses the default profile, or has none, and notes failed stores', async () => {
    const view = page({
      profile: phoneProfile({
        bound: null,
        bound_from_session_file: false,
        bound_origin: null,
        default_profile: 'team',
      }),
      act: recorder().act,
    })
    await settle()
    expect(screen.getByText(ES.bound.usingDefault)).toBeTruthy()

    await view.rerender(
      viewProps({
        profile: phoneProfile({
          bound: null,
          bound_from_session_file: false,
          bound_origin: null,
          default_profile: null,
          stores: { profiles: 'read', fallbacks: 'read', pins: 'unavailable' },
          pin_failed: true,
        }),
        act: recorder().act,
      }),
    )
    await settle()
    expect(screen.getByText(ES.bound.none)).toBeTruthy()
    expect(screen.getByText(ES.stores.missing('pins'))).toBeTruthy()
    expect(screen.getByText(ES.unsavedNote)).toBeTruthy()
  })

  it('speaks English for the section headings and the apply action', async () => {
    page({ profile: phoneProfile(), act: recorder().act, language: 'en' })
    await settle()

    expect(screen.getByRole('heading', { name: EN.sections.thisChat })).toBeTruthy()
    expect(screen.getByRole('button', { name: EN.applyAction })).toBeTruthy()
    expect(screen.getByText(EN.editNote)).toBeTruthy()
  })
})

describe('the Profile tab apply flow', () => {
  it('preselects the bound profile and sends profileApply with the picked profile and mode', async () => {
    const calls = recorder()
    page({ profile: phoneProfile(), act: calls.act })
    await settle()
    expect(calls.seen).toEqual([{ kind: 'profileRefresh', chat: 'chat-one' }])

    const picker = screen.getByRole('combobox', { name: ES.chooseProfile }) as HTMLSelectElement
    expect(picker.value).toBe('fast')
    expect(screen.getAllByRole('radio')).toHaveLength(2)
    expect(screen.getByRole('radio', { name: ES.apply.useInChat }).getAttribute('aria-checked')).toBe('true')
    expect(screen.getByRole('radio', { name: ES.apply.makeDefault }).getAttribute('aria-checked')).toBe('false')
    expect(screen.getByText(ES.apply.useInChatNote)).toBeTruthy()

    await fireEvent.change(picker, { target: { value: 'team' } })
    await fireEvent.click(screen.getByRole('radio', { name: ES.apply.makeDefault }))
    await tick()
    expect(screen.getByText(ES.apply.makeDefaultNote)).toBeTruthy()
    await fireEvent.click(screen.getByRole('button', { name: ES.applyAction }))
    await settle()

    expect(calls.seen).toEqual([
      { kind: 'profileRefresh', chat: 'chat-one' },
      { kind: 'profileApply', chat: 'chat-one', profile: 'team', mode: 'default' },
      { kind: 'profileRefresh', chat: 'chat-one' },
    ])
  })

  it('disables every apply control while the apply runs and until the re-read returns', async () => {
    const calls = pending()
    page({ profile: phoneProfile(), act: calls.act })
    await settle()
    calls.finish(0)
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.applyAction }))
    await settle()
    expect(calls.seen[1]).toEqual({
      kind: 'profileApply',
      chat: 'chat-one',
      profile: 'fast',
      mode: 'session',
    })
    for (const radio of screen.getAllByRole('radio')) {
      expect((radio as HTMLButtonElement).disabled).toBe(true)
    }
    expect(
      (screen.getByRole('combobox', { name: ES.chooseProfile }) as HTMLSelectElement).disabled,
    ).toBe(true)
    expect(
      (screen.getByRole('button', { name: ES.applying }) as HTMLButtonElement).disabled,
    ).toBe(true)

    calls.finish(1)
    await settle()
    expect(calls.seen[2]).toEqual({ kind: 'profileRefresh', chat: 'chat-one' })
    expect(
      (screen.getByRole('button', { name: ES.applying }) as HTMLButtonElement).disabled,
    ).toBe(true)

    calls.finish(2)
    await settle()
    expect((screen.getByRole('button', { name: ES.applyAction }) as HTMLButtonElement).disabled).toBe(false)
    expect(
      (screen.getByRole('combobox', { name: ES.chooseProfile }) as HTMLSelectElement).disabled,
    ).toBe(false)
  })

  it('shows the child answer and notice only from the snapshot, verbatim or localized', async () => {
    const calls = recorder()
    const view = page({ profile: phoneProfile(), act: calls.act })
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.applyAction }))
    await settle()
    expect(screen.queryByText('el Gentleman applied profile fast')).toBeNull()
    expect(screen.queryByText(ES.apply.notices.unknown_profile)).toBeNull()

    const note = 'el Gentleman applied profile fast\nsegunda línea'
    await view.rerender(
      viewProps({
        profile: phoneProfile({ apply_answer: { notes: [note] } }),
        act: calls.act,
      }),
    )
    await settle()
    expect(screen.getByText(/el Gentleman applied profile fast/)).toBeTruthy()
    expect(document.querySelector('.pwa-profile-answer')?.textContent).toContain('segunda línea')

    await view.rerender(
      viewProps({
        profile: phoneProfile({ apply_notice: 'busy' }),
        act: calls.act,
      }),
    )
    await settle()
    expect(screen.getByText(ES.apply.notices.busy)).toBeTruthy()
  })

  it('shows a refusal sentence when the apply action itself is refused', async () => {
    let call = 0
    const act: Act = async (request) => {
      call += 1
      if (request.kind === 'profileRefresh') return OK
      return { ok: false, failure: 'refused', status: 400 }
    }
    page({ profile: phoneProfile(), act })
    await settle()
    expect(call).toBe(1)

    await fireEvent.click(screen.getByRole('button', { name: ES.applyAction }))
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(ES.failures.refused)
  })
})

describe('the Profile tab confirmation', () => {
  it('draws the tokenless alertdialog, sends profileConfirm on Confirm and hides on Cancel', async () => {
    const calls = recorder()
    page({
      profile: phoneProfile({ apply_confirmation: CONFIRMATION }),
      act: calls.act,
    })
    await settle()
    calls.seen.length = 0

    const dialog = screen.getByRole('alertdialog', { name: CONFIRMATION.title })
    expect(within(dialog).getByText(CONFIRMATION.title)).toBeTruthy()
    expect(within(dialog).getByText(CONFIRMATION.message)).toBeTruthy()
    expect(document.body.textContent ?? '').not.toMatch(/token/i)
    expect(within(dialog).getByRole('button', { name: ES.apply.confirmAccept }).className).toContain(
      'pwa-profile-primary',
    )
    expect(within(dialog).getByRole('button', { name: ES.apply.confirmCancel }).className).toContain(
      'pwa-profile-quietbtn',
    )

    await fireEvent.click(within(dialog).getByRole('button', { name: ES.apply.confirmAccept }))
    await settle()
    expect(calls.seen).toEqual([{ kind: 'profileConfirm', chat: 'chat-one' }])
    expect(JSON.stringify(calls.seen)).not.toContain('token')
  })

  it('Cancel closes the prompt locally keyed to that confirmation and sends nothing', async () => {
    const calls = recorder()
    const view = page({
      profile: phoneProfile({ apply_confirmation: CONFIRMATION }),
      act: calls.act,
    })
    await settle()
    calls.seen.length = 0

    await fireEvent.click(
      within(screen.getByRole('alertdialog')).getByRole('button', {
        name: ES.apply.confirmCancel,
      }),
    )
    await settle()
    expect(screen.queryByRole('alertdialog')).toBeNull()
    expect(calls.seen).toEqual([])

    await view.rerender(
      viewProps({ profile: phoneProfile({ apply_confirmation: CONFIRMATION }), act: calls.act }),
    )
    await settle()
    expect(screen.queryByRole('alertdialog')).toBeNull()

    await view.rerender(
      viewProps({
        profile: phoneProfile({
          apply_confirmation: { ...CONFIRMATION, title: '¿Otra confirmación?' },
        }),
        act: calls.act,
      }),
    )
    await settle()
    expect(screen.getByRole('alertdialog', { name: '¿Otra confirmación?' })).toBeTruthy()
  })

  it('disables Confirm and Cancel while profileConfirm is in flight', async () => {
    const calls = pending()
    page({ profile: phoneProfile({ apply_confirmation: CONFIRMATION }), act: calls.act })
    await settle()
    calls.finish(0)
    await settle()

    const dialog = screen.getByRole('alertdialog')
    await fireEvent.click(
      within(dialog).getByRole('button', { name: ES.apply.confirmAccept }),
    )
    await settle()
    for (const button of within(dialog).getAllByRole('button')) {
      expect((button as HTMLButtonElement).disabled).toBe(true)
    }
    calls.finish(1)
    await settle()
  })
})

describe('the Profile tab loading, empty and retry states', () => {
  it('shows loading with a disabled refresh button, then the empty state and retries after a failure', async () => {
    const calls = pending()
    page({ act: calls.act })
    await settle()
    expect(screen.getByRole('status').textContent).toBe(ES.loading)
    expect(
      (screen.getByRole('button', { name: ES.refreshing }) as HTMLButtonElement).disabled,
    ).toBe(true)

    calls.finish(0, { ok: false, failure: 'network', status: null })
    await settle()
    expect(screen.getByRole('alert').textContent).toBe(ES.failures.network)
    const retry = screen.getByRole('button', { name: ES.refresh }) as HTMLButtonElement
    expect(retry.disabled).toBe(false)
    expect(retry.getAttribute('title')).toBe(ES.refresh)

    await fireEvent.click(retry)
    await settle()
    expect(calls.seen).toEqual([
      { kind: 'profileRefresh', chat: 'chat-one' },
      { kind: 'profileRefresh', chat: 'chat-one' },
    ])
    calls.finish(1)
    await settle()
    expect(screen.getByRole('status').textContent).toBe(ES.empty)
    expect((screen.getByRole('button', { name: ES.refresh }) as HTMLButtonElement).disabled).toBe(false)
  })
})

describe('the Profile tab confirmation and answer regressions', () => {
  it('shows a new confirmation again after Cancel even when the prompt text is identical', async () => {
    const calls = recorder()
    const view = page({ profile: phoneProfile({ apply_confirmation: CONFIRMATION }), act: calls.act })
    await settle()
    await fireEvent.click(
      within(screen.getByRole('alertdialog')).getByRole('button', { name: ES.apply.confirmCancel }),
    )
    await settle()
    expect(screen.queryByRole('alertdialog')).toBeNull()
    await fireEvent.click(screen.getByRole('button', { name: ES.applyAction }))
    await settle()
    await view.rerender(
      viewProps({ profile: phoneProfile({ apply_confirmation: CONFIRMATION }), act: calls.act }),
    )
    await settle()
    expect(screen.getByRole('alertdialog', { name: CONFIRMATION.title })).toBeTruthy()
  })

  it('renders child answer notes alongside a not_applied notice', async () => {
    page({
      profile: phoneProfile({
        apply_notice: 'not_applied',
        apply_answer: { notes: ['why it rolled back'] },
      }),
      act: recorder().act,
    })
    await settle()
    expect(screen.getByText(ES.apply.notices.not_applied)).toBeTruthy()
    expect(screen.getByText('why it rolled back')).toBeTruthy()
  })
})

describe('the Profile tab stale-guard busy recovery', () => {
  it('re-enables Apply when Refresh is clicked while an apply is in flight', async () => {
    const calls = pending()
    page({ profile: phoneProfile(), act: calls.act })
    await settle()
    calls.finish(0)
    await settle()

    await fireEvent.click(screen.getByRole('button', { name: ES.applyAction }))
    await settle()
    expect(
      (screen.getByRole('button', { name: ES.applying }) as HTMLButtonElement).disabled,
    ).toBe(true)
    await fireEvent.click(screen.getByRole('button', { name: ES.refresh }))
    await settle()
    calls.finish(2)
    await settle()
    calls.finish(1)
    await settle()

    const apply = screen.getByRole('button', { name: ES.applyAction }) as HTMLButtonElement
    expect(apply.disabled).toBe(false)
  })

  it('re-enables the confirmation buttons when Refresh is clicked while Confirm is in flight', async () => {
    const calls = pending()
    page({ profile: phoneProfile({ apply_confirmation: CONFIRMATION }), act: calls.act })
    await settle()
    calls.finish(0)
    await settle()

    const dialog = screen.getByRole('alertdialog')
    await fireEvent.click(
      within(dialog).getByRole('button', { name: ES.apply.confirmAccept }),
    )
    await settle()
    await fireEvent.click(screen.getByRole('button', { name: ES.refresh }))
    await settle()
    calls.finish(2)
    await settle()
    calls.finish(1)
    await settle()

    expect(screen.queryByRole('alertdialog')).toBeNull()
    for (const button of screen.getAllByRole('button')) {
      expect((button as HTMLButtonElement).disabled).toBe(false)
    }
  })
})
