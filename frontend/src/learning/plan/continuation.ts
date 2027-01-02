import { translate } from '../../localization/translate'
import { sendRequest } from '../../server/request'
import type { Chapter, LearningPlan } from './learning_plan'

const maximumWishLength = 4000

export type NextDirection = { title: string; reason: string }

export function suggestNextDirections(subjectId: string, cancellation: AbortSignal) {
  const path = `/subjects/${subjectId}/learning-plan/next-directions`
  return sendRequest<NextDirection[]>('POST', path, undefined, cancellation)
}

export function extendPlan(
  subjectId: string,
  title: string,
  plan: LearningPlan,
  cancellation: AbortSignal,
) {
  const path = `/subjects/${subjectId}/learning-plan/chapters`
  const wish = describeExtendedWish(plan.wish, title)
  return sendRequest<void>('POST', path, { title, wish }, cancellation)
}

export function startNextPlan(
  earlierSubject: { id: string; title: string },
  title: string,
  plan: LearningPlan,
  cancellation: AbortSignal,
) {
  const path = `/subjects/${earlierSubject.id}/learning-plan/continuations`
  const wish = describeNextWish(earlierSubject.title, title, plan)
  return sendRequest<{ subject_id: string }>('POST', path, { title, wish }, cancellation)
}

export function describeExtendedWish(wish: string, title: string): string {
  const addition = `\n\n${translate('Next I want to learn: {title}', { title })}`
  const earlierWish = shorten(wish, maximumWishLength - addition.length)
  return `${earlierWish}${addition}`.trim()
}

export function describeNextWish(
  earlierTitle: string,
  title: string,
  { wish, chapters }: LearningPlan,
): string {
  const understood = chapters.filter(({ state }) => state === 'understood')
  const onlyOpened = chapters.filter(({ state, has_lesson }) => state === 'open' && has_lesson)
  const parts = [
    translate('I want to learn: {title}', { title }),
    listChapters(translate('I already learned in “{title}”:', { title: earlierTitle }), understood),
    listChapters(translate('I saw this, but may not know it well yet:'), onlyOpened),
    wish === '' ? '' : translate('What I wrote for that plan: {wish}', { wish }),
  ]
  return shorten(parts.filter((part) => part !== '').join('\n\n'), maximumWishLength)
}

function shorten(text: string, maximumCharacters: number): string {
  return Array.from(text).slice(0, maximumCharacters).join('')
}

function listChapters(heading: string, chapters: Chapter[]): string {
  return chapters.length === 0
    ? ''
    : [heading, ...chapters.map(({ title }) => `- ${title}`)].join('\n')
}
