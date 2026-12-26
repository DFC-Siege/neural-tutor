import { computed, ref } from 'vue'
import type { MasteryLevel } from '../knowledge_graph/mastery'
import { sendRequest } from '../server/request'

export type PracticeCard = {
  id: string
  subject_id: string
  language_code: string | null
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

export const dueCards = computed(() =>
  practiceCards.value.filter(({ next_review_at }) => new Date(next_review_at) <= new Date()),
)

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

export function speak(text: string, languageCode: string) {
  const utterance = new SpeechSynthesisUtterance(text)
  utterance.lang = languageCode
  window.speechSynthesis.cancel()
  window.speechSynthesis.speak(utterance)
}
