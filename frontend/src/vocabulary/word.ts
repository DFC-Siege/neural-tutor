import { computed, ref } from 'vue'
import type { MasteryLevel } from '../knowledge_graph/knowledge_overview'
import { sendRequest } from '../server/request'

export type Word = {
  id: string
  subject_id: string
  language_code: string
  term: string
  translation: string
  pronunciation: string
  example: string
  example_translation: string
  level: MasteryLevel
  next_review_at: string
}

export type Recall = 'remembered' | 'forgotten'

export const words = ref<Word[]>([])

export const dueWords = computed(() =>
  words.value.filter(({ next_review_at }) => new Date(next_review_at) <= new Date()),
)

export async function reloadWords() {
  words.value = await sendRequest<Word[]>('GET', '/vocabulary')
}

export async function reviewWord(wordId: string, recall: Recall) {
  await sendRequest<void>('POST', `/vocabulary/${wordId}/reviews`, { recall })
  await reloadWords()
}

export async function deleteWord(wordId: string) {
  await sendRequest<void>('DELETE', `/vocabulary/${wordId}`)
  await reloadWords()
}

export function speak(text: string, languageCode: string) {
  const utterance = new SpeechSynthesisUtterance(text)
  utterance.lang = languageCode
  window.speechSynthesis.cancel()
  window.speechSynthesis.speak(utterance)
}
