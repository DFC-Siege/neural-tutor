import { ref } from 'vue'
import type { LessonLocation } from '../knowledge_graph/lesson_location'
import { sendRequest } from '../server/request'

export type CorrectedMistake = { quote: string; replacement: string; reason: string }

export type ReviewOutcome = 'no_mistakes' | 'corrected' | 'failed'

export type LessonCorrection = LessonLocation & {
  subject_title: string
  question: string
  corrected_mistakes: CorrectedMistake[]
  is_seen: boolean
}

export const lessonCorrections = ref<LessonCorrection[]>([])

let latestRequestNumber = 0

export async function reloadLessonCorrections() {
  const requestNumber = ++latestRequestNumber
  const corrections = await sendRequest<LessonCorrection[]>('GET', '/lesson-corrections')
  if (requestNumber === latestRequestNumber) {
    lessonCorrections.value = corrections
  }
}

export async function markCorrectionsSeen(corrections: LessonCorrection[]) {
  await Promise.all(
    corrections.map(({ inquiry_id }) =>
      sendRequest<void>('PUT', `/lesson-corrections/${inquiry_id}/seen`),
    ),
  )
  await reloadLessonCorrections()
}

export async function checkLesson(inquiryId: string) {
  const outcome = await sendRequest<ReviewOutcome>('POST', `/lesson-reviews/${inquiryId}`)
  if (outcome === 'corrected') {
    await sendRequest<void>('PUT', `/lesson-corrections/${inquiryId}/seen`)
    await reloadLessonCorrections()
  }
  return outcome
}

export async function undoCorrection(inquiryId: string) {
  await sendRequest<void>('DELETE', `/lesson-corrections/${inquiryId}`)
  await reloadLessonCorrections()
}
