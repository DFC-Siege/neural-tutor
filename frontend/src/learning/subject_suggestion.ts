import type { SubjectConnectionKind } from '../knowledge_graph/knowledge_overview'
import { sendRequest } from '../server/request'

export type SubjectSuggestion = {
  id: string
  title: string
  summary: string
  kind: SubjectConnectionKind
}

export async function openSuggestion(suggestionId: string) {
  const path = `/subject-suggestions/${suggestionId}/subject`
  return (await sendRequest<{ subject_id: string }>('POST', path)).subject_id
}

export async function matchSuggestions(cancellation: AbortSignal) {
  const path = '/subject-suggestions/matches'
  const response = await sendRequest<{ matched_count: number }>(
    'POST',
    path,
    undefined,
    cancellation,
  )
  return response.matched_count
}
