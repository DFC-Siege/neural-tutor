import { sendRequest } from '../server/request'

export type FoundSubject = { id: string; title: string; summary: string }

export type FoundLesson = {
  inquiry_id: string
  chapter_id: string | null
  subject_id: string
  subject_title: string
  question: string
  excerpt: string
}

export type SearchResults = { subjects: FoundSubject[]; lessons: FoundLesson[] }

export function searchLessons(text: string, cancellation: AbortSignal) {
  const request = new URLSearchParams({ text })
  return sendRequest<SearchResults>('GET', `/search?${request}`, undefined, cancellation)
}

export function locateLesson({ inquiry_id, chapter_id, subject_id }: FoundLesson) {
  const hash = `#${inquiry_id}`
  return chapter_id === null
    ? { name: 'subject', params: { subjectId: subject_id }, hash }
    : { name: 'chapter', params: { subjectId: subject_id, chapterId: chapter_id }, hash }
}
