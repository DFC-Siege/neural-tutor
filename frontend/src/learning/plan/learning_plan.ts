import { translate } from '../../localization/translate'
import { sendRequest } from '../../server/request'
import type { NewLesson } from '../inquiries/inquiry'

export type Chapter = {
  id: string
  title: string
  goal: string
  state: 'open' | 'understood'
  has_lesson: boolean
}

export type LearningPlan = { wish: string; approach: string; chapters: Chapter[] }

export type EditedChapter = Pick<Chapter, 'title' | 'goal' | 'state'> & { id: string | null }

export function planSubject(title: string, wish: string, cancellation: AbortSignal) {
  return sendRequest<{ subject_id: string }>(
    'POST',
    '/learning-plans',
    { title, wish },
    cancellation,
  )
}

export function changePlan(subjectId: string, wish: string, cancellation: AbortSignal) {
  const path = `/subjects/${subjectId}/learning-plan`
  return sendRequest<void>('PUT', path, { wish }, cancellation)
}

export function changeChapterState(chapterId: string, state: Chapter['state']) {
  return sendRequest<void>('PUT', `/chapters/${chapterId}/state`, { state })
}

export function saveChapters(subjectId: string, chapters: EditedChapter[]) {
  return sendRequest<void>('PUT', `/subjects/${subjectId}/learning-plan/chapters`, { chapters })
}

export function removePlan(subjectId: string) {
  return sendRequest<void>('DELETE', `/subjects/${subjectId}/learning-plan`)
}

export function openChapter(subjectId: string, chapterId: string, cancellation: AbortSignal) {
  const path = `/subjects/${subjectId}/chapters/${chapterId}/lesson`
  return sendRequest<NewLesson>('POST', path, undefined, cancellation)
}

export function findNextChapter(chapters: Chapter[]): Chapter | undefined {
  return chapters.find(({ state }) => state === 'open')
}

export function moveChapter(
  chapters: EditedChapter[],
  index: number,
  offset: -1 | 1,
): EditedChapter[] {
  const chapter = chapters[index]
  const neighbor = chapters[index + offset]
  if (chapter === undefined || neighbor === undefined) {
    return chapters
  }
  return chapters.with(index, neighbor).with(index + offset, chapter)
}

export function describeDifficulties(wish: string, difficultQuestions: string[]): string {
  const difficulties = difficultQuestions.map((question) => `- ${question}`).join('\n')
  return `${wish}\n\n${translate('I found these questions hard:')}\n${difficulties}`.trim()
}
