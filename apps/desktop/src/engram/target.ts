/** What a delete dialog is confirming: one project cascade or one memory. */
export type DeleteTarget =
  | {
      kind: 'project'
      name: string
      observations: number
      prompts: number
      sessions: number
    }
  | { kind: 'observation'; id: number; title: string }
