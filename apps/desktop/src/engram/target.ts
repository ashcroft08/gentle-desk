/** What a delete dialog is confirming: one project cascade or one session. */
export type DeleteTarget =
  | {
      kind: 'project'
      name: string
      observations: number
      prompts: number
      sessions: number
    }
  | { kind: 'session'; id: string }
