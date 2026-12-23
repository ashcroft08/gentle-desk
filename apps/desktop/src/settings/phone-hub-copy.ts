// The hub/agent section's words in Settings › Phone (phone-hub T5c, S1-S3):
// the agent pairing token, the hub path this machine publishes, the paired
// machine list and the Add machine form. Both columns are complete on their own,
// following the house dictionary shape (`agents-copy.ts`).
import type { LanguageView } from '../contract/bindings'

export interface PhoneHubCopy {
  agentTitle: string
  agentHint: string
  generateToken: string
  clearToken: string
  tokenHint: string
  clientTitle: string
  clientHint: string
  clientUrlLabel: string
  saveClient: string
  clearClient: string
  clientConnected: string
  clientDisconnected: string
  hubTitle: string
  hubHint: string
  emptyMachines: string
  online: string
  offline: string
  lastSeen: (age: string) => string
  neverSeen: string
  removeMachine: string
  addTitle: string
  nameLabel: string
  baseUrlLabel: string
  tokenLabel: string
  addMachine: string
}

const ENGLISH: PhoneHubCopy = {
  agentTitle: 'This computer as an agent',
  agentHint: 'To be paired from a hub, this computer publishes /hub/v1 with tailscale serve:',
  generateToken: 'Generate pairing token',
  clearToken: 'Clear',
  tokenHint: "Paste this token in the hub's Add machine form.",
  clientTitle: 'Report to a hub',
  clientHint:
    'When this computer is paired as an agent, save the hub events URL so finished replies reach the hub and its phone notifications.',
  clientUrlLabel: 'Hub events URL',
  saveClient: 'Save',
  clearClient: 'Clear',
  clientConnected: 'Connected to a hub',
  clientDisconnected: 'Not connected to a hub',
  hubTitle: 'Paired machines',
  hubHint:
    'This computer works as the hub for these machines and sends the phone notifications for their finished replies.',
  emptyMachines: 'No machines are paired yet.',
  online: 'Online',
  offline: 'Offline',
  lastSeen: (age) => `Last seen ${age} ago`,
  neverSeen: 'Never seen',
  removeMachine: 'Remove',
  addTitle: 'Add machine',
  nameLabel: 'Name',
  baseUrlLabel: 'Base URL',
  tokenLabel: 'Pairing token',
  addMachine: 'Add',
}

const SPANISH: typeof ENGLISH = {
  agentTitle: 'Esta computadora como agente',
  agentHint: 'Para emparejarla desde un hub, esta computadora publica /hub/v1 con tailscale serve:',
  generateToken: 'Generar token de emparejamiento',
  clearToken: 'Borrar',
  tokenHint: 'Pega este token en el formulario Agregar máquina del hub.',
  clientTitle: 'Informar a un hub',
  clientHint:
    'Cuando esta computadora está emparejada como agente, guarda la URL de eventos del hub para que sus respuestas terminadas lleguen al hub y a las notificaciones del teléfono.',
  clientUrlLabel: 'URL de eventos del hub',
  saveClient: 'Guardar',
  clearClient: 'Borrar',
  clientConnected: 'Conectada a un hub',
  clientDisconnected: 'Sin conexión con un hub',
  hubTitle: 'Máquinas emparejadas',
  hubHint:
    'Esta computadora funciona como hub para estas máquinas y envía las notificaciones del teléfono cuando terminan sus respuestas.',
  emptyMachines: 'Todavía no hay máquinas emparejadas.',
  online: 'En línea',
  offline: 'Sin conexión',
  lastSeen: (age) => `Visto hace ${age}`,
  neverSeen: 'Nunca vista',
  removeMachine: 'Quitar',
  addTitle: 'Agregar máquina',
  nameLabel: 'Nombre',
  baseUrlLabel: 'URL base',
  tokenLabel: 'Token de emparejamiento',
  addMachine: 'Agregar',
}

/** The section's words in `language`, the whole dictionary at once (D4). */
export function phoneHubCopy(language: LanguageView): PhoneHubCopy {
  return language === 'es' ? SPANISH : ENGLISH
}
