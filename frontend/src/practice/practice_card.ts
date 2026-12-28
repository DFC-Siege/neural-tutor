import { computed, ref } from 'vue'
import type { MasteryLevel } from '../knowledge_graph/mastery'
import { sendRequest } from '../server/request'
import { shuffle } from './shuffle'

export type PracticeCard = {
  id: string
  subject_id: string
  language_code: string | null
  category: string
  front: string
  back: string
  pronunciation: string
  example: string
  example_translation: string
  level: MasteryLevel
  next_review_at: string
}

export type Recall = 'remembered' | 'forgotten'

export const practiceCards = ref<PracticeCard[]>([])

export const dueCards = computed(() => practiceCards.value.filter(isDue))

export function isDue({ next_review_at }: PracticeCard): boolean {
  return new Date(next_review_at) <= new Date()
}

const levelsFromWeakToStrong: MasteryLevel[] = [
  'unfamiliar',
  'learning',
  'familiar',
  'proficient',
  'mastered',
]

export function orderExtraCards(cards: PracticeCard[]): PracticeCard[] {
  return levelsFromWeakToStrong.flatMap((level) =>
    shuffle(cards.filter((card) => card.level === level)),
  )
}

export function splitCategory(category: string): { kind: string; group: string | undefined } {
  const [kind = '', group] = category.split(' > ')
  return { kind, group }
}

export function groupCards(cards: PracticeCard[]): Map<string, PracticeCard[]> {
  const categories = [...new Set(cards.map(({ category }) => category))]
  return new Map(
    categories.map((name) => [name, cards.filter(({ category }) => category === name)]),
  )
}

export function findTaughtLanguages(subjectId: string): string[] {
  const languageCodes = practiceCards.value
    .filter(({ subject_id }) => subject_id === subjectId)
    .flatMap(({ language_code }) => (language_code === null ? [] : [language_code]))
  return [...new Set(languageCodes)]
}

export function findSpokenFront({ front, pronunciation }: PracticeCard): string {
  const kanaReading = pronunciation.match(/^[\p{Script=Hiragana}\p{Script=Katakana}ー]+/u)?.[0]
  return kanaReading !== undefined && /^\p{Script=Han}+$/u.test(front) ? kanaReading : front
}

export async function reloadPracticeCards() {
  practiceCards.value = await sendRequest<PracticeCard[]>('GET', '/practice-cards')
}

export async function reviewCard(cardId: string, recall: Recall) {
  await sendRequest<void>('POST', `/practice-cards/${cardId}/reviews`, { recall })
  await reloadPracticeCards()
}

export async function deleteCard(cardId: string) {
  await sendRequest<void>('DELETE', `/practice-cards/${cardId}`)
  await reloadPracticeCards()
}

export async function makeGroups(subjectId: string, cancellation: AbortSignal) {
  const path = `/subjects/${subjectId}/practice-card-groups`
  try {
    await sendRequest<void>('POST', path, undefined, cancellation)
  } finally {
    await reloadPracticeCards()
  }
}
