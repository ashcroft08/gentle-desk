// The right-edge vertical rail's words (shell-rail-pickers-modal T5): every
// entry's accessible name and tooltip, in both languages.
import type { LanguageView } from '../contract/bindings'

export interface RailCopy {
  label: string
  hidePanel: string
  showPanel: string
  files: string
  review: string
  tasks: string
  terminal: string
  agents: string
  usage: string
  profile: string
  engram: string
  settings: string
}

const ENGLISH: RailCopy = {
  label: 'Navigation',
  hidePanel: 'Hide panel',
  showPanel: 'Show panel',
  files: 'Files and changes',
  review: 'Review',
  tasks: 'Tasks',
  terminal: 'Terminal',
  agents: 'Agents',
  usage: 'Usage',
  profile: 'Profile',
  engram: 'Engram',
  settings: 'Settings',
}

const SPANISH: RailCopy = {
  label: 'Navegación',
  hidePanel: 'Ocultar panel',
  showPanel: 'Mostrar panel',
  files: 'Archivos y cambios',
  review: 'Revisión',
  tasks: 'Tareas',
  terminal: 'Terminal',
  agents: 'Agentes',
  usage: 'Uso',
  profile: 'Perfil',
  engram: 'Engram',
  settings: 'Ajustes',
}

export function railCopy(language: LanguageView): RailCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
