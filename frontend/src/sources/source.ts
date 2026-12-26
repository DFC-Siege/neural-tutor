import { sendRequest } from '../server/request'

export type SourceOrigin =
  | { kind: 'wikipedia'; url: string }
  | { kind: 'webpage'; url: string }
  | { kind: 'text' }

export type SourcePurpose = 'explanation' | 'practice_test' | 'curriculum'

export type Source = { id: string; title: string; origin: SourceOrigin; purpose: SourcePurpose }

export type NewSource =
  | { kind: 'webpage'; url: string }
  | { kind: 'text'; title: string; content: string }

export type Citation = {
  number: number
  quote: string
  source_title: string
  source_origin: SourceOrigin
}

export function loadSources(subjectId: string) {
  return sendRequest<Source[]>('GET', `/subjects/${subjectId}/sources`)
}

export function addSource(subjectId: string, source: NewSource) {
  return sendRequest<void>('POST', `/subjects/${subjectId}/sources`, source)
}

export function searchSources(
  subjectId: string,
  purpose: SourcePurpose,
  cancellation: AbortSignal,
) {
  return sendRequest<{ found_count: number }>(
    'POST',
    `/subjects/${subjectId}/source-searches`,
    { purpose },
    cancellation,
  )
}

export function removeSource(subjectId: string, sourceId: string) {
  return sendRequest<void>('DELETE', `/subjects/${subjectId}/sources/${sourceId}`)
}
