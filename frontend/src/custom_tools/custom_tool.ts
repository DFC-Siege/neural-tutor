import { sendRequest } from '../server/request'

export type ToolInput = { name: string; value: string }

export type UsableTool = {
  status: 'usable'
  version: number
  name: string
  code: string
  inputs: ToolInput[]
}

export type UnusableToolStatus =
  'waiting_for_model' | 'requested' | 'crashed' | 'changing' | 'broken'

export type ToolAvailability = UsableTool | { status: UnusableToolStatus }

export type CustomToolUse = {
  id: string
  inquiry_id: string
  tool_id: string
  can_be_restored: boolean
  task: string
  tool: ToolAvailability
}

export type OwnTool = {
  id: string
  purpose: string
  lesson_count: number
  is_shared: boolean
  can_be_restored: boolean
  failed_change: string | null
  tool: ToolAvailability
}

export type SharedTool = {
  id: string
  name: string
  description: string
  code: string
  inputs: ToolInput[]
}

export type ToolOverview = {
  own_tools: OwnTool[]
  shared_tools: SharedTool[]
  addable_ids: string[]
}

export function loadCustomTools(subjectId: string) {
  return sendRequest<CustomToolUse[]>('GET', `/subjects/${subjectId}/custom-tools`)
}

export function loadToolOverview() {
  return sendRequest<ToolOverview>('GET', '/custom-tools')
}

export function reportCrash(useId: string, version: number, message: string) {
  return sendRequest<void>('POST', `/custom-tool-uses/${useId}/crashes`, { version, message })
}

export function requestChange(toolId: string, request: string) {
  return sendRequest<void>('POST', `/custom-tools/${toolId}/changes`, { request })
}

export function cancelChange(toolId: string) {
  return sendRequest<void>('DELETE', `/custom-tools/${toolId}/changes`)
}

export function restoreTool(toolId: string) {
  return sendRequest<void>('POST', `/custom-tools/${toolId}/restoration`)
}

export function removeTool(toolId: string) {
  return sendRequest<void>('DELETE', `/custom-tools/${toolId}`)
}

export function addSharedTool(sharedToolId: string) {
  return sendRequest<void>('POST', `/shared-tools/${sharedToolId}/copies`)
}

export function isBeingMade({ tool }: { tool: ToolAvailability }) {
  return ['requested', 'crashed', 'changing'].includes(tool.status)
}
