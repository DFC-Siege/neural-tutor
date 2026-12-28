import { onBeforeUnmount, onMounted } from 'vue'
import { saveUnfinishedAnswer, type AnswerDraft } from '../exercises/answer_draft'
import { sendWhileLeaving } from '../server/request'

const pauseBeforeSavingInMilliseconds = 1_000

type UnsavedAnswers = { quizId: string; drafts: AnswerDraft[]; timer: number }

export function useAnswerSaving() {
  let unsavedAnswers: UnsavedAnswers | undefined

  function discardUnsavedAnswers() {
    window.clearTimeout(unsavedAnswers?.timer)
    unsavedAnswers = undefined
  }

  function saveNow() {
    if (unsavedAnswers !== undefined) {
      const { quizId, drafts } = unsavedAnswers
      const answers = drafts.map(saveUnfinishedAnswer)
      sendWhileLeaving('PUT', `/quizzes/${quizId}/answers`, { answers })
      discardUnsavedAnswers()
    }
  }

  function saveSoon(quizId: string, drafts: AnswerDraft[]) {
    discardUnsavedAnswers()
    const timer = window.setTimeout(saveNow, pauseBeforeSavingInMilliseconds)
    unsavedAnswers = { quizId, drafts, timer }
  }

  onMounted(() => window.addEventListener('pagehide', saveNow))
  onBeforeUnmount(() => {
    window.removeEventListener('pagehide', saveNow)
    saveNow()
  })

  return { saveSoon, saveNow, discardUnsavedAnswers }
}
