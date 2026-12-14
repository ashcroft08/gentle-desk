// The phone section's words (phone-access T1b, S2, S3, S7, S8), from the approved
// artboard `design/phone-access/01-settings.html`: the switch, what it means on
// and off, the three states the section can be in, the two copyable lines, the
// two actions and the known limits. The limits name what 0.10.0 added (T4, S7):
// the phone also lists the stored sessions, reads them, and resumes one, in the
// background and against the computer's own live-chat limit.
//
// The Spanish column quotes the artboard. The artboard writes in voseo («Mirá»,
// «Abrilo», «Instalá»); the house's copy is neutral Spanish with no regionalisms
// and keeps its accents (`notifications-copy.ts` records the same rule), so the
// second person is kept and the voseo forms are spelled neutral: the words are
// the artboard's, the register is the app's. The English column says the same
// thing and nothing more.
//
// One object per language and a builder that answers the whole object, the
// house's dictionary shape: every entry stays a plain string (or the one function
// that carries a fact the shell sends), so no string-keyed lookup appears.
import type { LanguageView } from '../contract/bindings'

/** Where the user guide lives, in the repository. T-docs creates the page; the
 *  address is the constant this section and the README both point at (S8). */
export const GUIDE_URL = 'https://github.com/ashcroft08/gentle-desk/blob/main/docs/phone-access.md'

/** The line that takes the access off the tailnet, shown as code (S8). */
export const REVOKE_COMMAND = 'tailscale serve --https=443 off'

/** The Phone section's own words for one language. */
export interface PhoneCopy {
  /** The switch's label, which is also the row's only bold run. */
  switchLabel: string
  /** What the switch means while it is off: nothing opens, nothing runs. */
  offSub: string
  /** The same while it is on: the loopback addresses actually bound. */
  listening: (addresses: string) => string
  /** Why nothing is listening although the switch is on (a start that failed). */
  startFailed: (reason: string) => string
  /** The status line of a machine whose facts were read. */
  ready: (machine: string) => string
  /** The warning line of a machine with no Tailscale to read (artboard C). */
  unavailable: string
  /** What to do about it, and what the server does meanwhile. */
  unavailableNote: string
  /** The published line: the access is on the tailnet already (artboard B2). */
  published: string
  /** The folded setup, and what it says it ran (L7). */
  howSummary: string
  howBody: (command: string) => string
  /** The two numbered steps of the first time (artboard B). */
  stepPublish: string
  stepPublishHint: string
  stepOpen: string
  stepOpenHint: string
  /** The one word on both copy buttons. */
  copy: string
  /** The secret's action, in every state where the secret exists: the secret is a
   *  KEY (a path in Tailscale's serve config), never part of the address, so the
   *  action no longer speaks of an address. */
  rotate: string
  /** The re-read of a machine that had no Tailscale. */
  recheck: string
  /** The known limits (S7): what the phone can do, what it needs to do it, and
   *  the limit resuming a stored session counts against. Then the command that
   *  revokes the access, and the guide. */
  limits: string
  revoke: string
  rotateWarns: string
  guide: string
}

/** English. */
const ENGLISH: PhoneCopy = {
  switchLabel: 'Allow access from the phone',
  offSub: 'Off: no port is opened and nothing runs.',
  listening: (addresses) => `Listening on this computer only (${addresses}).`,
  startFailed: (reason) => `The server could not start. ${reason}`,
  ready: (machine) => `Tailscale ready \u00b7 ${machine} \u00b7 owner account verified`,
  unavailable: 'We could not find Tailscale on this computer.',
  unavailableNote:
    'Install Tailscale and sign in; until then the server refuses every request.',
  published: 'Published on your network. Open it on the phone:',
  howSummary: 'See how it was set up',
  howBody: (command) =>
    `It was published once with ${command}; Tailscale remembers it. The app only reads \`tailscale serve status\`, and changes nothing.`,
  stepPublish: 'Publish the access on your network',
  stepPublishHint:
    '(one time). The first time Tailscale may ask you to enable HTTPS with a link: accept it and repeat.',
  stepOpen: 'Open it on the phone',
  stepOpenHint: 'with the Tailscale app connected, and add it to the home screen:',
  copy: 'Copy',
  rotate: 'Change the secret key',
  recheck: 'Check again',
  limits:
    'Works only while this app is open on this computer: the phone sees the open chats and the stored sessions, reads one, and resumes it in the background; the phone must be on the same tailnet, with the same account, and resuming a session takes one of the 6 live chats the computer allows.',
  revoke: 'To take it off your network:',
  rotateWarns: 'Changing the secret key invalidates the previous one: the setup steps come back.',
  guide: 'See the guide',
}

/** Neutral Spanish: the artboard's words, no voseo, no regionalisms. */
const SPANISH: typeof ENGLISH = {
  switchLabel: 'Permitir el acceso desde el celular',
  offSub: 'Apagado: no se abre ningún puerto ni corre nada.',
  listening: (addresses) => `Escuchando solo en esta computadora (${addresses}).`,
  startFailed: (reason) => `El servidor no pudo arrancar. ${reason}`,
  ready: (machine) => `Tailscale listo \u00b7 ${machine} \u00b7 cuenta del dueño verificada`,
  unavailable: 'No encontramos Tailscale en esta computadora.',
  unavailableNote:
    'Instala Tailscale e inicia sesión; mientras tanto el servidor rechaza todos los pedidos.',
  published: 'Publicado en tu red. Ábrelo en el celular:',
  howSummary: 'Ver cómo se configuró',
  howBody: (command) =>
    `Se publicó una vez con ${command}; Tailscale lo recuerda. La app solo lee \`tailscale serve status\` y no cambia nada.`,
  stepPublish: 'Publica el acceso en tu red',
  stepPublishHint:
    '(una sola vez). La primera vez Tailscale puede pedirte habilitar HTTPS con un enlace: acéptalo y repite.',
  stepOpen: 'Ábrelo en el celular',
  stepOpenHint: 'con la app de Tailscale conectada, y agrégalo a la pantalla de inicio:',
  copy: 'Copiar',
  rotate: 'Cambiar la clave secreta',
  recheck: 'Volver a comprobar',
  limits:
    'Solo funciona mientras esta app está abierta en esta computadora: el celular ve los chats abiertos y las sesiones guardadas, lee una y la retoma en segundo plano; el celular debe estar en la misma red de Tailscale, con la misma cuenta, y retomar una sesión ocupa uno de los 6 chats en vivo que permite la computadora.',
  revoke: 'Para quitarlo de tu red:',
  rotateWarns:
    'Cambiar la clave secreta invalida la anterior en el celular: vuelven a aparecer los pasos para publicarla.',
  guide: 'Ver la guía',
}

/** The section's own words in `language`, the whole dictionary at once (D4). */
export function phoneCopy(language: LanguageView): PhoneCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
