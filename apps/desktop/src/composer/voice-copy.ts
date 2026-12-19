// The microphone's own words, in both languages (voice-dictation T2, S1, S3-S5).
//
// A dictionary of its own rather than more keys in `./copy`: that file is the
// composer's box and its row and sits at the house lint's line cap, and this is a
// whole screen's worth of words - four mic names, two cards, a recording strip, two
// quiet notes and ONE SENTENCE PER ERROR CODE. The composer reaches it as
// `copy.voice`.
//
// The English column is the artboard's own text (design/voice-dictation/
// 01-composer-voice.html); the Spanish one is neutral, like the composer's - no
// voseo, no regionalisms - and keeps its accents. `Ctrl+Shift+M` is the keyboard's
// own name and is never translated.
//
// `voiceError` takes `windows` because the Microsoft Visual C++ runtime is the one
// cause a person can fix and the only fix this text may name: an unsupported
// platform hides the button instead (S4).
import type { VoiceErrorView } from '../contract/bindings'

/** The microphone's words for one language. */
export type VoiceCopy = {
  /** The mic's accessible name in each state (S4). */
  micIdle: string
  micStop: string
  micInstalling: string
  micTranscribing: string
  /** The install card (sheet B). The size is the artboard's approximation: before an
   * install starts the child publishes no total (S3/L5). */
  voiceOfferTitle: string
  voiceOfferBody: string
  voiceOfferAccept: string
  voiceOfferDecline: string
  /** The install's progress (sheet C), from the child's own bytes. */
  voiceInstallingTitle: string
  voiceBytes: (done: string, total: string) => string
  voicePercent: (percent: number) => string
  voiceCancel: string
  /** The × button's title while recording, with its Escape shortcut. */
  voiceCancelTitle: string
  /** The floating pill's stop button (sheet D). */
  voiceStopLabel: string
  /** The recording pill (sheet D) and the box's own spinner (sheet E). */
  voiceRecordingLabel: (elapsed: string) => string
  /** The one quiet hint under the pill. */
  voiceEscHint: string
  voiceTranscribing: string
  /** What a landed dictation says (sheet F), and the note a cut one adds (S5). */
  voiceInserted: string
  voiceTruncated: string
  /** The failure card's two buttons (sheets G, H). */
  voiceRetry: string
  voiceOpenDownload: string
  voiceError: (code: VoiceErrorView, windows: boolean) => { title: string; body: string }
}

/** English: the artboard's own words. */
export const VOICE_EN: VoiceCopy = {
  micIdle: 'Dictate (Ctrl+Shift+M)',
  micStop: 'Finish dictating',
  micInstalling: 'Dictate (installing)',
  micTranscribing: 'Dictate (transcribing)',
  voiceOfferTitle: 'Dictation, without internet',
  voiceOfferBody:
    'Speak and the text appears in the box for you to review; it is never sent on its own. ' +
    'It needs a one-time download of about 670 MB. Your audio never leaves your computer.',
  voiceOfferAccept: 'Download and install',
  voiceOfferDecline: 'Not now',
  voiceInstallingTitle: 'Installing dictation...',
  voiceBytes: (done, total) => `${done} of ${total}`,
  voicePercent: (percent) => `${percent}%`,
  voiceCancel: 'Cancel',
  voiceCancelTitle: 'Cancel (Esc)',
  voiceStopLabel: 'Stop and transcribe',
  voiceRecordingLabel: (elapsed) => `Recording, ${elapsed}`,
  voiceEscHint: 'Esc cancels',
  voiceTranscribing: 'Turning your voice into text...',
  voiceInserted: 'Dictation added. Review it before sending.',
  voiceTruncated: 'The dictation was cut off at the end; check the last part.',
  voiceRetry: 'Try again',
  voiceOpenDownload: 'Open the download',
  voiceError: (code, windows) => {
    switch (code) {
      case 'install-failed':
        return {
          title: 'The dictation model could not be installed',
          body: 'Check the connection and try again; the download picks up where it can.',
        }
      case 'unavailable':
        return windows
          ? {
              title: 'A Windows component is missing',
              body:
                'Dictation needs the Microsoft Visual C++ Redistributable (x64). ' +
                'Install it from the Microsoft page and try again.',
            }
          : {
              title: 'Dictation is not available on this system',
              body: 'The local model cannot run on this platform.',
            }
      case 'not-installed':
        return {
          title: 'The dictation model is not installed',
          body: 'Download it once to dictate without internet.',
        }
      case 'already-installed':
        return {
          title: 'The dictation model is already installed',
          body: 'Nothing else is needed.',
        }
      case 'already-installing':
        return {
          title: 'The dictation model is already being installed',
          body: 'Wait for it to finish, or cancel it.',
        }
      case 'already-recording':
        return {
          title: 'A dictation is already recording',
          body: 'Finish it before starting another.',
        }
      case 'not-recording':
        return { title: 'No dictation was recording', body: 'Start one with the microphone.' }
      case 'capture-failed':
        return {
          title: 'No microphone was found',
          body:
            'Connect one, or check in Windows that the app is allowed to use the microphone ' +
            '(Settings, Privacy, Microphone).',
        }
      case 'no-speech':
        return { title: 'Nothing was heard', body: 'Try again a little closer to the microphone.' }
      case 'decode-failed':
        return {
          title: 'The recording could not be turned into text',
          body: 'Try again; if it keeps failing, reinstall the dictation model.',
        }
      default:
        return { title: 'Dictation could not run this time', body: 'Try again in a moment.' }
    }
  },
}

/** Neutral Spanish: no voseo, no regionalisms, nothing left in English. */
export const VOICE_ES: typeof VOICE_EN = {
  micIdle: 'Dictar (Ctrl+Shift+M)',
  micStop: 'Terminar de dictar',
  micInstalling: 'Dictar (instalando)',
  micTranscribing: 'Dictar (transcribiendo)',
  voiceOfferTitle: 'Dictado por voz, sin internet',
  voiceOfferBody:
    'Hablas y el texto aparece en el cuadro para que lo revises; nunca se envía solo. ' +
    'Necesita descargar un modelo de unos 670 MB una sola vez. El audio no sale de tu computadora.',
  voiceOfferAccept: 'Descargar e instalar',
  voiceOfferDecline: 'Ahora no',
  voiceInstallingTitle: 'Instalando el dictado por voz...',
  voiceBytes: (done, total) => `${done} de ${total}`,
  voicePercent: (percent) => `${percent} %`,
  voiceCancel: 'Cancelar',
  voiceCancelTitle: 'Cancelar (Esc)',
  voiceStopLabel: 'Detener y transcribir',
  voiceRecordingLabel: (elapsed) => `Grabando, ${elapsed}`,
  voiceEscHint: 'Esc cancela',
  voiceTranscribing: 'Pasando tu voz a texto...',
  voiceInserted: 'Dictado agregado. Revísalo antes de enviar.',
  voiceTruncated: 'El dictado se cortó al final; revisa la última parte.',
  voiceRetry: 'Volver a probar',
  voiceOpenDownload: 'Abrir la descarga',
  voiceError: (code, windows) => {
    switch (code) {
      case 'install-failed':
        return {
          title: 'No se pudo instalar el modelo de dictado',
          body: 'Revisa la conexión y vuelve a intentarlo; la descarga retoma donde puede.',
        }
      case 'unavailable':
        return windows
          ? {
              title: 'Falta un componente de Windows',
              body:
                'El dictado necesita el Microsoft Visual C++ Redistributable (x64). ' +
                'Instálalo desde la página de Microsoft y vuelve a probar.',
            }
          : {
              title: 'El dictado no está disponible en este sistema',
              body: 'El modelo local no puede ejecutarse en esta plataforma.',
            }
      case 'not-installed':
        return {
          title: 'El modelo de dictado no está instalado',
          body: 'Descárgalo una vez para dictar sin internet.',
        }
      case 'already-installed':
        return {
          title: 'El modelo de dictado ya está instalado',
          body: 'No hace falta nada más.',
        }
      case 'already-installing':
        return {
          title: 'El modelo de dictado ya se está instalando',
          body: 'Espera a que termine o cancélalo.',
        }
      case 'already-recording':
        return { title: 'Ya hay un dictado grabando', body: 'Termínalo antes de empezar otro.' }
      case 'not-recording':
        return { title: 'No había ningún dictado grabando', body: 'Empieza uno con el micrófono.' }
      case 'capture-failed':
        return {
          title: 'No encontramos el micrófono',
          body:
            'Conecta uno o revisa en Windows que la app tenga permiso de micrófono ' +
            '(Configuración, Privacidad, Micrófono).',
        }
      case 'no-speech':
        return { title: 'No se escuchó nada', body: 'Vuelve a probar un poco más cerca del micrófono.' }
      case 'decode-failed':
        return {
          title: 'No se pudo convertir la grabación en texto',
          body: 'Vuelve a probar; si sigue fallando, reinstala el modelo de dictado.',
        }
      default:
        return {
          title: 'El dictado no pudo ejecutarse esta vez',
          body: 'Vuelve a probarlo en un momento.',
        }
    }
  },
}
