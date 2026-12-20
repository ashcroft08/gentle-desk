// The status row chips' status tones (shell-rail-pickers-modal S1): the shared
// class names the helpers and jobs cards colour their dot and status word with.
import type {
  HelperRowView_Serialize as HelperRow,
  PanelJobView_Serialize as Job,
} from '../contract/bindings'

export type ChipTone = 'done' | 'failed' | 'running' | 'waiting'

export function helperTone(status: HelperRow['status']): ChipTone {
  if (status === 'Done') return 'done'
  if (status === 'Failed' || status === 'Cancelled') return 'failed'
  if (status === 'Running') return 'running'
  return 'waiting'
}

export function jobTone(status: Job['status']): ChipTone {
  if (status === 'running') return 'running'
  if (status === 'failed') return 'failed'
  return 'done'
}
