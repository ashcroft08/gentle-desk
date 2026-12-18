// The Perfil modal's typography, fixed header/footer and wide model columns
// (profile-master-detail, S4-S9): the sizes are raised to the app's own scale
// (profile name 22px, left heading 16px, list rows 15px/13px, Pin 14px, section
// labels 12px, values 13.5px, footer 13px), the editor header and footer stay put
// while only the body scrolls, every row carries its kebab at the right, and the
// model columns take the room the fixed columns leave. jsdom lays nothing out, so
// the rules are read as TEXT from each component's own `<style>` block, the way
// `ProfileTip.test.ts` reads its own.
import { describe, expect, it } from 'vitest'
import APP_CSS from '../app.css?raw'
import EDITOR from './ProfileEditor.svelte?raw'
import EDITOR_HEAD from './ProfileEditorHead.svelte?raw'
import FOOT from './ProfileFoot.svelte?raw'
import LIST from './ProfileList.svelte?raw'
import HEADER from './ProfilesHeader.svelte?raw'
import AGENTS from './ProfileAgents.svelte?raw'
import PICKER from './AgentRoutePicker.svelte?raw'
import FALLBACK from './ProfileFallback.svelte?raw'
import FALLBACK_STEP from './FallbackStep.svelte?raw'
import ORCHESTRATOR from './ProfileOrchestrator.svelte?raw'
import SUBAGENTS from './ProfileSubagents.svelte?raw'
import MODE from './ProfileMode.svelte?raw'
import CONTROLLED from './ProfileControlled.svelte?raw'
import PINS_VIEW from './ProfilePinsView.svelte?raw'
import PINS from './ProfilePins.svelte?raw'
import PIN_EDITOR from './PinEditor.svelte?raw'
import MISSING from './ProfileMissingView.svelte?raw'

/** The component's own sheet, without the prose that explains it. */
function sheetOf(source: string): string {
  return source
    .slice(source.indexOf('<style>'), source.indexOf('</style>'))
    .replace(/\/\*[\s\S]*?\*\//g, '')
}

/** The body of the rule whose selector is exactly `selector`. */
function ruleIn(sheet: string, selector: string): string {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const match = sheet.match(new RegExp(`(?:^|[}\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`))
  return match?.[1] ?? ''
}

const SHEETS = {
  editor: sheetOf(EDITOR),
  head: sheetOf(EDITOR_HEAD),
  foot: sheetOf(FOOT),
  list: sheetOf(LIST),
  header: sheetOf(HEADER),
  agents: sheetOf(AGENTS),
  picker: sheetOf(PICKER),
  fallback: sheetOf(FALLBACK),
  step: sheetOf(FALLBACK_STEP),
  orchestrator: sheetOf(ORCHESTRATOR),
  subagents: sheetOf(SUBAGENTS),
  mode: sheetOf(MODE),
  controlled: sheetOf(CONTROLLED),
  pinsView: sheetOf(PINS_VIEW),
  pins: sheetOf(PINS),
  pinEditor: sheetOf(PIN_EDITOR),
  missing: sheetOf(MISSING),
}

describe('the Perfil modal typography stays coherent with the app scale', () => {
  it('draws the selected profile name large and the sub-line at the body scale', () => {
    expect(ruleIn(SHEETS.head, '.pvename')).toContain('font-size: 22px')
    expect(ruleIn(SHEETS.head, '.pvename')).toContain('font-weight: 700')
    expect(ruleIn(SHEETS.head, '.pvpill, .pvdef')).toContain('font-size: 12px')
    expect(ruleIn(SHEETS.editor, '.pvesub')).toContain('font-size: 13px')
    expect(ruleIn(SHEETS.missing, '.pvename')).toContain('font-size: 22px')
    expect(ruleIn(SHEETS.pinsView, '.pvpinstitle')).toContain('font-size: 22px')
  })

  it('draws the left list header, + New, rows, secondary line and Pin row at the raised scale', () => {
    expect(ruleIn(SHEETS.header, '.pvheadname')).toContain('font-size: 16px')
    expect(ruleIn(SHEETS.header, '.pvheadname')).toContain('font-weight: 600')
    expect(ruleIn(SHEETS.header, '.pvcount')).toContain('font-size: 13px')
    expect(ruleIn(SHEETS.header, '.pvnew')).toContain('font-size: 14px')
    expect(ruleIn(SHEETS.list, '.pvproname')).toContain('font-size: 15px')
    expect(ruleIn(SHEETS.list, '.pvproname')).toContain('font-weight: 600')
    expect(ruleIn(SHEETS.list, '.pvprosub')).toContain('font-size: 13px')
    expect(ruleIn(SHEETS.list, '.pvpinrow')).toContain('font-size: 14px')
  })

  it('places each row kebab at the right of the row beside the selection dot', () => {
    expect(ruleIn(SHEETS.list, '.pvleft')).toContain('width: 260px')
    expect(ruleIn(SHEETS.list, '.pvrow')).toContain('position: relative')
    expect(ruleIn(SHEETS.list, '.pvrowmenu')).toContain('position: absolute')
    expect(ruleIn(SHEETS.list, '.pvrowmenu')).toContain('right: 6px')
    expect(ruleIn(SHEETS.list, '.pvdot')).toContain('right: 36px')
  })

  it('marks the active Pin row so the toggle state is visible', () => {
    const active = ruleIn(SHEETS.list, ".pvpinrow[aria-pressed='true']")

    expect(active).toContain('border-color: var(--accent)')
    expect(active).toContain('background: var(--tint)')
    expect(active).toContain('color: var(--accent)')
  })

  it('draws every section heading and field label at the 12px uppercase scale', () => {
    expect(ruleIn(SHEETS.mode, ':global(.pvmodesec h4)')).toContain('font-size: 12px')
    expect(ruleIn(SHEETS.controlled, ':global(.pvcontrolledsec h4)')).toContain('font-size: 12px')
    expect(ruleIn(SHEETS.orchestrator, ':global(.pvsechead h4)')).toContain('font-size: 12px')
    expect(ruleIn(SHEETS.fallback, ':global(.pvsechead h4)')).toContain('font-size: 12px')
    expect(ruleIn(SHEETS.subagents, ':global(.pvsechead h4)')).toContain('font-size: 12px')
    expect(ruleIn(SHEETS.orchestrator, '.pvplab')).toContain('font-size: 12px')
    expect(ruleIn(SHEETS.pins, '.plab')).toContain('font-size: 12px')
    expect(ruleIn(SHEETS.mode, ".pvseg [role='radio']")).toContain('font-size: 13.5px')
    expect(ruleIn(SHEETS.controlled, ".pvseg [role='radio']")).toContain('font-size: 13.5px')
  })

  it('draws picker values, table text and fallback or pin rows at the body scale', () => {
    expect(ruleIn(SHEETS.picker, '.field')).toContain('font-size: 13.5px')
    expect(ruleIn(SHEETS.picker, '.mono')).toContain('font-size: 13px')
    expect(ruleIn(SHEETS.agents, '.agents')).toContain('font-size: 13.5px')
    expect(ruleIn(SHEETS.agents, 'tbody th')).toContain('font-size: 13.5px')
    expect(ruleIn(SHEETS.agents, '.mono')).toContain('font-size: 13px')
    expect(ruleIn(SHEETS.step, '.pvstepn')).toContain('font-size: 12px')
    expect(ruleIn(SHEETS.pins, 'dd')).toContain('font-size: 13.5px')
    expect(ruleIn(SHEETS.pins, '.mono')).toContain('font-size: 13px')
    expect(ruleIn(SHEETS.pinEditor, '.pick')).toContain('font-size: 13px')
  })

  it('draws the footer note and actions at the body scale', () => {
    expect(ruleIn(SHEETS.foot, '.pvon')).toContain('font-size: 13px')
    expect(ruleIn(SHEETS.foot, '.pvcmp')).toContain('font-size: 13px')
  })
})

describe('the editor header and footer stay fixed while the body scrolls', () => {
  it('keeps the editor column bounded and scrolls only the middle body', () => {
    expect(ruleIn(SHEETS.editor, '.pve')).toContain('flex-direction: column')
    expect(ruleIn(SHEETS.editor, '.pve')).toContain('overflow: hidden')
    expect(ruleIn(SHEETS.editor, '.pvefixed')).toContain('flex: none')
    expect(ruleIn(SHEETS.editor, '.pvescroll')).toContain('flex: 1 1 auto')
    expect(ruleIn(SHEETS.editor, '.pvescroll')).toContain('min-height: 0')
    expect(ruleIn(SHEETS.editor, '.pvescroll')).toContain('overflow-y: auto')
    expect(ruleIn(SHEETS.foot, '.pvfoot')).toContain('flex: none')
  })
})

describe('the wider Perfil modal gives the model names room', () => {
  it('uses the profile-wide width without changing the shared view modal', () => {
    const wide = ruleIn(APP_CSS, '.dlg.view-modal.profile-wide')

    expect(wide).toContain('width: min(1080px, calc(100vw - 48px))')
    expect(ruleIn(APP_CSS, '.dlg.wide')).toContain('width: min(760px, calc(100vw - 48px))')
  })

  it('fixes the thinking column and lets the model take the remaining room in fallback rows', () => {
    expect(ruleIn(SHEETS.step, '.pvmodel')).toContain('flex: 1 1 0')
    expect(ruleIn(SHEETS.step, '.pvmodel')).toContain('min-width: 0')
    expect(ruleIn(SHEETS.step, '.pvthink')).toContain('flex: 0 0 112px')
  })

  it('gives the orchestrator model pair the growth and keeps thinking a narrow fixed pair', () => {
    expect(ruleIn(SHEETS.orchestrator, '.pvmodelpair')).toContain('flex: 1 1 320px')
    expect(ruleIn(SHEETS.orchestrator, '.pvthinkpair')).toContain('flex: 0 0 190px')
  })
})
