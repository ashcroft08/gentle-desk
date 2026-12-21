// The phone diagram card's words (pwa-parity S12, T14), in both languages the
// app writes in: the quiet states, the one sentence each refusal is shown with
// and the retry action.

import type { LanguageView } from '../../../src/phone/contract'
import type { Failure } from '../act'

export interface DiagramCopy {
  /** The card's tag, matching the desktop diagram card. */
  tag: string
  /** The quiet line while the computer draws the diagram. */
  loading: string
  /** 424: the computer has no D2 CLI installed. */
  notInstalled: string
  /** 422: the source could not be rendered. */
  renderFailed: string
  /** 503/429: the phone cannot draw another diagram right now. */
  busy: string
  /** The phone is out of its tailnet or the computer is off. */
  network: string
  retry: string
}

const ENGLISH: DiagramCopy = {
  tag: 'D2',
  loading: 'Drawing diagram…',
  notInstalled: 'Install D2 on the computer from Settings › General.',
  renderFailed: 'The diagram could not be drawn.',
  busy: 'The phone cannot draw another diagram right now; try again in a moment.',
  network: 'Could not reach the computer. Check the connection.',
  retry: 'Retry',
}

const SPANISH: DiagramCopy = {
  tag: 'D2',
  loading: 'Dibujando el diagrama…',
  notInstalled: 'Instala D2 en la computadora desde Ajustes › General.',
  renderFailed: 'No se pudo dibujar el diagrama.',
  busy: 'El teléfono no puede dibujar otro diagrama ahora mismo; inténtalo de nuevo en un momento.',
  network: 'No se pudo conectar con la computadora. Revisa la conexión.',
  retry: 'Reintentar',
}

/** The diagram card's words in `language`, the whole dictionary at once. */
export function diagramCopy(language: LanguageView): DiagramCopy {
  return language === 'es' ? SPANISH : ENGLISH
}

/** The one sentence one refused diagram is shown with. */
export function diagramFailureText(copy: DiagramCopy, failure: Failure | null): string {
  switch (failure) {
    case 'unavailable':
      return copy.notInstalled
    case 'busy':
    case 'tooMany':
      return copy.busy
    case 'network':
      return copy.network
    default:
      return copy.renderFailed
  }
}
