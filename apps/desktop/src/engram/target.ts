/** What a delete dialog is confirming: one project cascade. */
export type DeleteTarget = {
  kind: 'project'
  name: string
  observations: number
  prompts: number
  sessions: number
}
