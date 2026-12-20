// The Settings search's control index (settings-improvements S2): the individual
// controls a query reaches, the "Section › Control" line a result draws, and the
// bilingual words that let a Spanish query find a control while the dialog draws
// English - and the other way round.
import { describe, expect, it } from 'vitest'
import { CONTROL_INDEX, controlResultLabel, matchingControls } from './control-index'
import { settingsCopy } from './copy'

const EN = settingsCopy('en').titles
const ES = settingsCopy('es').titles

describe('the settings control index', () => {
  it('answers nothing while the field is empty', () => {
    expect(matchingControls('', EN)).toEqual([])
    expect(matchingControls('   ', EN)).toEqual([])
  })

  it('finds a control by its own word, in the drawn language or the other one', () => {
    const en = matchingControls('failure sound', EN)
    expect(en.map((entry) => entry.id)).toContain('sound-failure')

    // Spanish query, English dialog: the index carries both columns at once.
    const es = matchingControls('sonido de fallo', EN)
    expect(es.map((entry) => entry.id)).toContain('sound-failure')

    // English query, Spanish dialog.
    const drawnEs = matchingControls('markdown preview', ES)
    expect(drawnEs.map((entry) => entry.id)).toContain('files-markdown')
  })

  it('needs every term to land on the same control, and folds case and accents', () => {
    expect(matchingControls('terminal font', EN).map((entry) => entry.id)).toContain(
      'terminal-font',
    )
    // "terminal" is not a word of the editor's font control.
    expect(matchingControls('terminal font', EN).map((entry) => entry.id)).not.toContain(
      'files-font',
    )
    expect(matchingControls('TAMAÑO DE LETRA', ES).map((entry) => entry.id)).toEqual(
      expect.arrayContaining(['terminal-font', 'files-font']),
    )
  })

  it('names a result with its section, then its control', () => {
    const entry = CONTROL_INDEX.find((candidate) => candidate.id === 'sound-failure')
    expect(entry).toBeDefined()
    expect(controlResultLabel(entry!, EN, 'en')).toBe('Notifications › Failure sound')
    expect(controlResultLabel(entry!, ES, 'es')).toBe('Notificaciones › Sonido de fallo')
  })

  it('indexes the controls the panes draw, each with a DOM id', () => {
    const targets = new Set(CONTROL_INDEX.map((entry) => entry.targetId))
    for (const id of [
      'settings-control-theme',
      'settings-control-font-size',
      'settings-control-language',
      'settings-control-notifications-mode',
      'settings-control-sound-failure',
      'settings-control-phone-switch',
      'settings-control-updates-check',
      'settings-control-packages-install',
      'settings-control-account-refresh',
      'settings-control-general-recheck',
      'settings-control-terminal-shell',
      'settings-control-files-markdown',
      'settings-control-data-clear',
    ]) {
      expect(targets, id).toContain(id)
    }
  })
})
