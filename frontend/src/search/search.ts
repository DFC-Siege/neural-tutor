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
  const request = new URLSearchParams({ text })
  return sendRequest<SearchResults>('GET', `/search?${request}`, undefined, cancellation)
}

export function removeLinks(markdown: string): string {
  return markdown.replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
}
