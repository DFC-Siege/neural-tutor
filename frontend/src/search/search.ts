import type { LessonLocation } from '../knowledge_graph/lesson_location'
import { sendRequest } from '../server/request'

export type FoundSubject = { id: string; title: string; summary: string }

export type FoundLesson = LessonLocation & {
  subject_title: string
  question: string
  excerpt: string
}

export type SearchResults = { subjects: FoundSubject[]; lessons: FoundLesson[] }

export function searchLessons(text: string, cancellation: AbortSignal) {
  return sendRequest<SearchResults>('POST', '/search', { text }, cancellation)
}

export function removeLinks(markdown: string): string {
  return markdown.replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
}
