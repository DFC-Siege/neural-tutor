import type { SharedTool } from '../src/custom_tools/custom_tool'
import { sendRequest } from '../src/server/request'

export type WaitingTool = SharedTool & { version: number; original_id: string | null }

export type ManagedTools = { waiting_tools: WaitingTool[]; shared_tools: SharedTool[] }

export type ReviewDecision = 'add_shared' | 'replace_original' | 'keep_private'

export function loadManagedTools() {
  return sendRequest<ManagedTools>('GET', '/tools')
}

export function reviewTool({ id, version }: WaitingTool, decision: ReviewDecision) {
  return sendRequest<void>('POST', `/tools/${id}/reviews`, { version, decision })
}

export function deleteSharedTool(sharedToolId: string) {
  return sendRequest<void>('DELETE', `/shared-tools/${sharedToolId}`)
}
