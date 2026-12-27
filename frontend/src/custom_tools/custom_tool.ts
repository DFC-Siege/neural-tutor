import { sendRequest } from '../server/request'
import { receiveProgress } from './progress/saved_progress'

export type ToolInput = { name: string; value: string }

export type UsableTool = {
  status: 'usable'
  version: number
  name: string
  code: string
  inputs: ToolInput[]
}

export type UnusableToolStatus =
  'waiting_for_model' | 'paused' | 'requested' | 'crashed' | 'changing' | 'broken'

export type ToolAvailability = UsableTool | { status: UnusableToolStatus }

export type CustomToolUse = {
  id: string
  inquiry_id: string
  tool_id: string
  can_be_restored: boolean
  subject_title: string
  question: string
  task: string
  progress: unknown
  progress_saved_at: string | null
  tool: ToolAvailability
}

export type ToolSharing = 'private' | 'offered' | 'shared'

export type OwnTool = {
  id: string
  purpose: string
  lesson_count: number
  sharing: ToolSharing
  can_be_restored: boolean
  failed_change: string | null
  progress: unknown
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
  return loadToolUses(`/subjects/${subjectId}/custom-tools`)
}

export function loadUsesOfTool(toolId: string) {
  return loadToolUses(`/custom-tools/${toolId}/uses`)
}

async function loadToolUses(path: string) {
  const toolUses = await sendRequest<CustomToolUse[]>('GET', path)
  for (const { id, progress } of toolUses) {
    receiveProgress(`/custom-tool-uses/${id}`, progress)
  }
  return toolUses
}

export async function loadToolOverview() {
  const overview = await sendRequest<ToolOverview>('GET', '/custom-tools')
  for (const { id, progress } of overview.own_tools) {
    receiveProgress(`/custom-tools/${id}`, progress)
  }
  return overview
}

export function reportCrash(useId: string, version: number, message: string) {
  return sendRequest<void>('POST', `/custom-tool-uses/${useId}/crashes`, { version, message })
}

export function makeTool(purpose: string) {
  return sendRequest<void>('POST', '/custom-tools', { purpose })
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

export function offerTool(toolId: string) {
  return sendRequest<void>('PUT', `/custom-tools/${toolId}/offer`)
}

export function withdrawTool(toolId: string) {
  return sendRequest<void>('DELETE', `/custom-tools/${toolId}/offer`)
}

export function removeTool(toolId: string) {
  return sendRequest<void>('DELETE', `/custom-tools/${toolId}`)
}

export function addSharedTool(sharedToolId: string) {
  return sendRequest<void>('POST', `/shared-tools/${sharedToolId}/copies`)
}

export function isBeingMade({ tool }: { tool: ToolAvailability }) {
  return ['paused', 'requested', 'crashed', 'changing'].includes(tool.status)
}
