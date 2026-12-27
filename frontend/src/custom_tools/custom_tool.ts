import { sendRequest } from '../server/request'

export type ToolRevision = 'built' | 'repaired'

export type ToolInput = { name: string; value: string }

export type UsableTool = {
  status: 'usable'
  revision: ToolRevision
  name: string
  code: string
  inputs: ToolInput[]
}

export type CustomToolUse = {
  id: string
  inquiry_id: string
  task: string
  tool:
    | { status: 'waiting_for_model' }
    | { status: 'requested' }
    | UsableTool
    | { status: 'crashed' }
    | { status: 'broken' }
}

export function loadCustomTools(subjectId: string) {
  return sendRequest<CustomToolUse[]>('GET', `/subjects/${subjectId}/custom-tools`)
}

export function reportCrash(useId: string, revision: ToolRevision, message: string) {
  return sendRequest<void>('POST', `/custom-tool-uses/${useId}/crashes`, { revision, message })
}

export function isBeingMade({ tool }: CustomToolUse) {
  return tool.status === 'requested' || tool.status === 'crashed'
}
