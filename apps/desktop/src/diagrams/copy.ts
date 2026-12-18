// The diagram viewer's own words, in both languages (odd/tasks/diagram-tool.md,
// T2). Neutral Spanish, matching the other dictionaries of the app.
import type { LanguageView } from '../contract/bindings'

export interface DiagramCopy {
  /** The modal's title. */
  title: string
  /** The inline card's tag. */
  tag: string
  /** The inline card's open-viewer action and its accessible name. */
  expand: string
  /** The viewer's close control. */
  close: string
  /** The copy-source action (D2 source text). */
  copySource: string
  /** Download the rendered diagram as SVG. */
  download: string
  /** Download the rendered diagram as PNG. */
  downloadPng: string
  /** Zoom actions. */
  zoomIn: string
  zoomOut: string
  fit: string
  actualSize: string
  /** Quiet line while the compiler runs. */
  loading: string
  /** The error line when the compiler refuses the source. */
  renderError: string
  /** The error line when a PNG export could not be produced. */
  pngError: string
  /** The accessible name of the diagram itself. */
  diagram: string
}

const ENGLISH: DiagramCopy = {
  title: 'Diagram',
  tag: 'D2',
  expand: 'Expand diagram',
  close: 'Close',
  copySource: 'Copy source',
  download: 'Download SVG',
  downloadPng: 'Download PNG',
  zoomIn: 'Zoom in',
  zoomOut: 'Zoom out',
  fit: 'Fit',
  actualSize: '100%',
  loading: 'Rendering diagram...',
  renderError: 'The diagram could not be rendered.',
  pngError: 'The PNG could not be saved.',
  diagram: 'D2 diagram',
}

const SPANISH: DiagramCopy = {
  title: 'Diagrama',
  tag: 'D2',
  expand: 'Ampliar diagrama',
  close: 'Cerrar',
  copySource: 'Copiar código',
  download: 'Descargar SVG',
  downloadPng: 'Descargar PNG',
  zoomIn: 'Acercar',
  zoomOut: 'Alejar',
  fit: 'Encajar',
  actualSize: '100%',
  loading: 'Renderizando diagrama...',
  renderError: 'No se pudo renderizar el diagrama.',
  pngError: 'No se pudo guardar el PNG.',
  diagram: 'Diagrama D2',
}

export function diagramCopy(language: LanguageView): DiagramCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
