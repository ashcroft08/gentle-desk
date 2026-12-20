// The effort picker's words (shell-rail-pickers-modal S1): its caption, each
// level's localized name, title and description, and the chat-thinking toggle
// pair, in both languages the app speaks.
export interface EffortCopy {
  effortCaption: string
  effortLevel: (level: string) => string
  effortTitle: (level: string) => string
  effortWhy: (level: string) => string
  thinkingInChat: string
  thinkingInChatWhy: string
  thinkingHide: string
  thinkingShow: string
  effortTitleLabel: string
}

export const EFFORT_EN: EffortCopy = {
  effortCaption: 'Effort',
  effortLevel: (level) => {
    switch (level) {
      case 'off':
        return 'Off'
      case 'minimal':
        return 'Minimal'
      case 'low':
        return 'Low'
      case 'medium':
        return 'Medium'
      case 'high':
        return 'High'
      case 'xhigh':
        return 'Extra high'
      case 'max':
        return 'Max'
      default:
        return level
    }
  },
  effortTitle: (level) => {
    switch (level) {
      case 'off':
        return 'Thinking off'
      case 'minimal':
      case 'low':
        return 'Light thinking'
      case 'medium':
        return 'Balanced thinking'
      case 'high':
        return 'Deep thinking'
      case 'xhigh':
      case 'max':
        return 'Maximum thinking'
      default:
        return 'Thinking'
    }
  },
  effortWhy: (level) => {
    switch (level) {
      case 'off':
        return 'Answers directly, without visible reasoning; uses the least of the limits.'
      case 'minimal':
      case 'low':
        return 'A short pass before answering; saves the limits for simple work.'
      case 'medium':
        return 'Balances depth and speed for everyday problems.'
      case 'high':
        return 'Better on hard problems; spends the limits faster.'
      case 'xhigh':
      case 'max':
        return 'Reasons deeply on the hardest problems; spends the limits fastest.'
      default:
        return 'Sets how much the model thinks before answering.'
    }
  },
  thinkingInChat: 'Thinking in the chat',
  thinkingInChatWhy: 'Only changes what you see; the effort stays.',
  thinkingHide: 'Hide',
  thinkingShow: 'Show',
  effortTitleLabel: 'Effort level',
}

export const EFFORT_ES: typeof EFFORT_EN = {
  effortCaption: 'Esfuerzo',
  effortLevel: (level) => {
    switch (level) {
      case 'off':
        return 'Apag'
      case 'minimal':
        return 'Mínimo'
      case 'low':
        return 'Bajo'
      case 'medium':
        return 'Medio'
      case 'high':
        return 'Alto'
      case 'xhigh':
        return 'Muy alto'
      case 'max':
        return 'Máx'
      default:
        return level
    }
  },
  effortTitle: (level) => {
    switch (level) {
      case 'off':
        return 'Pensamiento apagado'
      case 'minimal':
      case 'low':
        return 'Pensamiento bajo'
      case 'medium':
        return 'Pensamiento medio'
      case 'high':
        return 'Pensamiento profundo'
      case 'xhigh':
      case 'max':
        return 'Pensamiento máximo'
      default:
        return 'Pensamiento'
    }
  },
  effortWhy: (level) => {
    switch (level) {
      case 'off':
        return 'Responde directo, sin razonamiento visible; gasta menos los límites.'
      case 'minimal':
      case 'low':
        return 'Un repaso breve antes de responder; ahorra límites en lo simple.'
      case 'medium':
        return 'Equilibra profundidad y velocidad para el trabajo de todos los días.'
      case 'high':
        return 'Mejor en problemas difíciles; gasta los límites más rápido.'
      case 'xhigh':
      case 'max':
        return 'Razona a fondo en los problemas más difíciles; gasta los límites más rápido.'
      default:
        return 'Define cuánto piensa el modelo antes de responder.'
    }
  },
  thinkingInChat: 'Pensamiento en el chat',
  thinkingInChatWhy: 'Solo cambia lo que ves; el esfuerzo se mantiene.',
  thinkingHide: 'Ocultar',
  thinkingShow: 'Mostrar',
  effortTitleLabel: 'Nivel de esfuerzo',
}
