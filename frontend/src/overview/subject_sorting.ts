import type { KnowledgeOverview } from '../knowledge_graph/knowledge_overview'
import { sendRequest } from '../server/request'

const fewestUnsortedSubjects = 3

export function needsSorting(overview: KnowledgeOverview): boolean {
  return overview.subjects.filter(({ scope }) => scope === null).length >= fewestUnsortedSubjects
}

export async function sortSubjects(cancellation: AbortSignal) {
  await sendRequest<{ sorted_count: number }>(
    'POST',
    '/subjects/classifications',
    undefined,
    cancellation,
  )
}
