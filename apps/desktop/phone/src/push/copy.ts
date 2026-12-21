// The phone's Web Push words (web-push T5): the notification offer card and the
// notification words of the three moments, in both languages the app writes in.
//
// One dictionary per language and a builder that answers the whole block, the
// convention every dictionary of this repo follows (0.2.0, S3/D4). The rest of
// the phone's words stay in `../copy.ts` and compose this block.
import type { LanguageView } from '../../../src/phone/contract'

/** The push offer's words for one language. */
export interface PushCopy {
  /** State D: the app is not installed, so notifications are not offered. */
  pushInstallTitle: string
  pushInstallBody: string
  pushInstallSteps: readonly string[]
  /** State E: installed and ready to ask for the permission. */
  pushOfferTitle: string
  pushOfferBody: string
  pushActivate: string
  pushOfferNote: string
  /** State F: active, permission denied, and the refusals of the server. */
  pushActiveTitle: string
  pushActiveBody: string
  pushActiveNote: string
  pushDeactivate: string
  pushDeniedTitle: string
  pushDeniedBody: string
  pushRetry: string
  pushTooMany: string
  pushUnavailable: string
  pushNetwork: string
  pushRefused: string
  /** T9: the header bell's accessible name; only active has the green dot. */
  pushBellOn: string
  pushBellOff: string
}

/** English: the artboard's words, in the app's own voice. */
const ENGLISH: PushCopy = {
  pushInstallTitle: 'Notifications with the app closed',
  pushInstallBody: 'To receive them, first install this app on your home screen.',
  pushInstallSteps: [
    'Tap the browser menu \u22ee (on iPhone, Share).',
    'Choose Add to Home screen.',
    'Open it from that icon and turn on notifications.',
  ],
  pushOfferTitle: 'Notifications with the app closed',
  pushOfferBody:
    'It notifies you when an agent needs you, a question is pending, or a reply finished. Only while the computer has gentle-desk open.',
  pushActivate: 'Turn on notifications',
  pushOfferNote:
    'The phone will ask for permission. You can turn them off anytime from here, from Settings in this app, or from Settings on the computer.',
  pushActiveTitle: 'Notifications active on this phone',
  pushActiveBody:
    'They arrive even when the app is closed, while the computer has gentle-desk open and internet access.',
  pushActiveNote:
    'If you change the secret key on the computer, notifications turn off and you have to turn them on again.',
  pushDeactivate: 'Turn off notifications',
  pushDeniedTitle: 'The phone does not allow notifications',
  pushDeniedBody:
    'You denied the permission. Enable it in the phone settings for this app and tap Turn on again.',
  pushRetry: 'Try again',
  pushTooMany: 'The computer refused the request for too many attempts. Wait a moment and try again.',
  pushUnavailable: 'Notifications are not available on the computer right now.',
  pushNetwork: 'Could not reach the computer. Check the connection and try again.',
  pushRefused: 'The computer refused the notification subscription.',
  pushBellOn: 'Notifications: active',
  pushBellOff: 'Notifications: off',
}

/** Neutral Spanish: no voseo, no regionalisms, accents kept. */
const SPANISH: typeof ENGLISH = {
  pushInstallTitle: 'Avisos con la app cerrada',
  pushInstallBody: 'Para recibirlos, primero instala esta app en la pantalla de inicio.',
  pushInstallSteps: [
    'Toca el menú del navegador \u22ee (en iPhone, Compartir).',
    'Elige Agregar a la pantalla de inicio.',
    'Ábrela desde ese ícono y activa los avisos.',
  ],
  pushOfferTitle: 'Avisos con la app cerrada',
  pushOfferBody:
    'Te avisa cuando un agente te necesita, hay una pregunta pendiente o terminó una respuesta. Solo mientras la computadora tiene gentle-desk abierto.',
  pushActivate: 'Activar avisos',
  pushOfferNote:
    'El celular te va a pedir permiso. Puedes quitarlo cuando quieras desde aquí, desde Ajustes en esta app o desde Ajustes en la computadora.',
  pushActiveTitle: 'Avisos activos en este celular',
  pushActiveBody:
    'Llegan aunque cierres la app, mientras la computadora tenga gentle-desk abierto y salida a internet.',
  pushActiveNote:
    'Si cambiás la clave secreta en la computadora, los avisos se apagan y tenés que activarlos de nuevo.',
  pushDeactivate: 'Desactivar avisos',
  pushDeniedTitle: 'El celular no deja notificar',
  pushDeniedBody:
    'Negaste el permiso. Habilítalo en los ajustes del celular para esta app y vuelve a tocar Activar.',
  pushRetry: 'Volver a intentar',
  pushTooMany: 'La computadora rechazó el pedido por demasiados intentos. Espera un momento y prueba de nuevo.',
  pushUnavailable: 'Los avisos no están disponibles en la computadora ahora mismo.',
  pushNetwork: 'No se pudo hablar con la computadora. Revisa la conexión e inténtalo de nuevo.',
  pushRefused: 'La computadora rechazó la suscripción a los avisos.',
  pushBellOn: 'Avisos: activos',
  pushBellOff: 'Avisos: apagados',
}

/** The push offer's words in `language`, the whole block at once (D4). */
export function pushCopy(language: LanguageView): PushCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

/** The three S2 moments, named exactly as the encrypted payload carries them. */
export type NotificationKind = 'needs-you' | 'question' | 'done'

/** The notification words of one moment, per language (artboard G). */
export function notificationCopy(
  kind: NotificationKind,
  language: 'es' | 'en',
): { titlePrefix: string; body: string } {
  const words = COPY[language][kind]
  return { titlePrefix: words.label, body: words.body }
}

const COPY: Record<'es' | 'en', Record<NotificationKind, { label: string; body: string }>> = {
  es: {
    'needs-you': { label: 'Te necesita', body: 'Un agente espera que confirmes algo.' },
    question: {
      label: 'Pregunta pendiente',
      body: 'Hay una pregunta esperando tu respuesta.',
    },
    done: { label: 'Terminó', body: 'Terminó una respuesta.' },
  },
  en: {
    'needs-you': {
      label: 'Needs you',
      body: 'An agent is waiting for you to confirm something.',
    },
    question: {
      label: 'Question pending',
      body: 'There is a question waiting for your answer.',
    },
    done: { label: 'Done', body: 'A reply finished.' },
  },
}
