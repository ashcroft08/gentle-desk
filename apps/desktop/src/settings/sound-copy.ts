// The Notifications section's shared Gentle Shell sounds card
// (notification-sounds T3): the master switch, the three gentle-desk alerts,
// the bundled tone names, Test outcomes and the shared-file notes, in both
// languages the app speaks. Neutral Spanish, no voseo.
import type { NotificationAlert, NotificationTestView, LanguageView } from '../contract/bindings'

export interface SoundCopy {
  title: string
  master: string
  hint: string
  loading: string
  loadFailed: string
  saveFailed: (reason: string) => string
  invalid: (file: string) => string
  unreadable: (file: string) => string
  missing: (file: string) => string
  file: string
  sharedNote: string
  alerts: { reply: string; 'needs-you': string; failure: string }
  sound: string
  tone: string
  toneOff: string
  toneCustom: string
  chooseFile: string
  chooseFileShort: string
  chooseFailed: (reason: string) => string
  toneSuccess: string
  toneError: string
  toneAttention: string
  test: string
  testing: string
  testPlayed: string
  testFileMissing: (file: string) => string
  testFileInvalid: (file: string) => string
  testFileUnreadable: (file: string) => string
  testSoundsOff: string
  testAlertOff: string
  testBusy: string
  testCacheUnavailable: string
  testCacheWrite: (detail: string) => string
  testNoPlayer: string
  testStartFailed: (detail: string) => string
  testExited: (detail: string) => string
  testTimedOut: string
  testWaitFailed: (detail: string) => string
}

const ENGLISH: SoundCopy = {
  title: 'Sounds',
  master: 'Play notification sounds',
  hint: 'Master switch for Gentle Shell sounds; off by default. Each alert picks its own tone below.',
  loading: 'Reading notification sounds…',
  loadFailed: 'Could not read notification sounds',
  saveFailed: (reason) => `Could not save the sound setting: ${reason}`,
  invalid: (file) => `${file} is not valid for Gentle Shell, so sounds stay off. Any change here replaces it with the default preset.`,
  unreadable: (file) => `${file} cannot be read, so sounds stay off. Any change here rewrites it with the default preset.`,
  missing: (file) => `${file} does not exist yet; changing a setting here creates it.`,
  file: 'File',
  sharedNote: 'The same notifications.json file Gentle Shell and its GPUI app use: a sound chosen here also plays there.',
  alerts: { reply: 'Reply finished', 'needs-you': 'Needs you', failure: 'Something failed' },
  sound: 'Sound',
  tone: 'Tone',
  toneOff: 'Off',
  toneCustom: 'Custom',
  chooseFile: 'Choose a custom sound file',
  chooseFileShort: 'File…',
  chooseFailed: (reason) => `Could not choose the sound: ${reason}`,
  toneSuccess: 'Success',
  toneError: 'Error',
  toneAttention: 'Attention',
  test: 'Test',
  testing: 'Testing…',
  testPlayed: 'Sound played.',
  testFileMissing: (file) => `No sound: ${file} does not exist yet.`,
  testFileInvalid: (file) => `No sound: ${file} is not valid for Gentle Shell.`,
  testFileUnreadable: (file) => `No sound: ${file} cannot be read.`,
  testSoundsOff: 'No sound: the Sounds master switch is off.',
  testAlertOff: 'No sound: this alert has no sound.',
  testBusy: 'No sound: another sound is still playing.',
  testCacheUnavailable: 'No sound: the bundled tone cache is unavailable.',
  testCacheWrite: (detail) => `No sound: the bundled tone could not be written (${detail}).`,
  testNoPlayer: 'No sound: no supported audio player was found.',
  testStartFailed: (detail) => `No sound: the audio player could not start (${detail}).`,
  testExited: (detail) => `No sound: the audio player exited (${detail}).`,
  testTimedOut: 'No sound: the audio player did not finish in time.',
  testWaitFailed: (detail) => `No sound: the audio player could not be checked (${detail}).`,
}

const SPANISH: SoundCopy = {
  title: 'Sonidos',
  master: 'Reproducir sonidos de notificación',
  hint: 'Interruptor general de los sonidos de Gentle Shell; apagado por defecto. Cada aviso elige su tono abajo.',
  loading: 'Leyendo los sonidos de notificación…',
  loadFailed: 'No se pudieron leer los sonidos de notificación',
  saveFailed: (reason) => `No se pudo guardar el ajuste de sonido: ${reason}`,
  invalid: (file) => `${file} no es válido para Gentle Shell, así que los sonidos siguen apagados. Cualquier cambio aquí lo reemplaza por el preset por defecto.`,
  unreadable: (file) => `${file} no se puede leer, así que los sonidos siguen apagados. Cualquier cambio aquí lo reescribe con el preset por defecto.`,
  missing: (file) => `${file} todavía no existe; cambiar un ajuste aquí lo crea.`,
  file: 'Archivo',
  sharedNote: 'Es el mismo notifications.json que usan Gentle Shell y su app GPUI: un sonido elegido aquí también suena allí.',
  alerts: { reply: 'Respuesta terminada', 'needs-you': 'Te necesita', failure: 'Algo falló' },
  sound: 'Sonido',
  tone: 'Tono',
  toneOff: 'Desactivado',
  toneCustom: 'Personalizado',
  chooseFile: 'Elegir un archivo de sonido personalizado',
  chooseFileShort: 'Archivo…',
  chooseFailed: (reason) => `No se pudo elegir el sonido: ${reason}`,
  toneSuccess: 'Éxito',
  toneError: 'Error',
  toneAttention: 'Atención',
  test: 'Probar',
  testing: 'Probando…',
  testPlayed: 'Sonó.',
  testFileMissing: (file) => `No sonó: ${file} todavía no existe.`,
  testFileInvalid: (file) => `No sonó: ${file} no es válido para Gentle Shell.`,
  testFileUnreadable: (file) => `No sonó: ${file} no se puede leer.`,
  testSoundsOff: 'No sonó: el interruptor general de Sonidos está apagado.',
  testAlertOff: 'No sonó: este aviso no tiene sonido.',
  testBusy: 'No sonó: todavía se está reproduciendo otro sonido.',
  testCacheUnavailable: 'No sonó: la caché de tonos incluidos no está disponible.',
  testCacheWrite: (detail) => `No sonó: no se pudo escribir el tono incluido (${detail}).`,
  testNoPlayer: 'No sonó: no se encontró un reproductor de audio compatible.',
  testStartFailed: (detail) => `No sonó: el reproductor de audio no pudo iniciarse (${detail}).`,
  testExited: (detail) => `No sonó: el reproductor de audio terminó (${detail}).`,
  testTimedOut: 'No sonó: el reproductor de audio no terminó a tiempo.',
  testWaitFailed: (detail) => `No sonó: no se pudo verificar el reproductor de audio (${detail}).`,
}

export function soundCopy(language: LanguageView): SoundCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

/** The label of one gentle-desk alert in `words`. */
export function soundAlertLabel(alert: NotificationAlert, words: SoundCopy): string {
  return words.alerts[alert]
}

/** The one line a Test outcome draws, in `words`, with `file` named when the
 * shared file itself is the reason. */
export function soundOutcomeText(
  result: NotificationTestView,
  file: string,
  words: SoundCopy,
): string {
  const detail = result.detail ?? ''
  switch (result.outcome) {
    case 'played':
      return words.testPlayed
    case 'file-missing':
      return words.testFileMissing(file)
    case 'file-invalid':
      return words.testFileInvalid(file)
    case 'file-unreadable':
      return words.testFileUnreadable(file)
    case 'sounds-off':
      return words.testSoundsOff
    case 'alert-off':
      return words.testAlertOff
    case 'busy':
      return words.testBusy
    case 'cache-unavailable':
      return words.testCacheUnavailable
    case 'cache-write':
      return words.testCacheWrite(detail)
    case 'no-player':
      return words.testNoPlayer
    case 'start-failed':
      return words.testStartFailed(detail)
    case 'exited':
      return words.testExited(detail)
    case 'timed-out':
      return words.testTimedOut
    default:
      return words.testWaitFailed(detail)
  }
}
