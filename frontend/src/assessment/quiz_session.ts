import { ref, shallowRef } from 'vue'
import {
  completeAnswer,
  createAnswerDraft,
  restoreAnswerDraft,
  saveUnfinishedAnswer,
  type AnswerDraft,
} from '../exercises/answer_draft'
import { translate } from '../localization/translate'
import { createDelayedSaving } from '../server/delayed_saving'
import { ReadableError, ServerError } from '../server/request'
import { useServerAction } from '../server/server_action'
import {
  loadQuizOverview,
  startQuiz,
  submitAnswers,
  type CompletedQuiz,
  type Quiz,
  type QuizResult,
} from './quiz'

type AnsweredQuiz = { quiz: Quiz; drafts: AnswerDraft[] }

type QuizProgress =
  | { status: 'not_started' }
  | { status: 'answering'; answeredQuiz: AnsweredQuiz }
  | { status: 'graded'; answeredQuiz: AnsweredQuiz; result: QuizResult }

type QuizSession = ReturnType<typeof createQuizSession>

const latestSessions = new Map<string, QuizSession>()

export function openQuizSession(quizzesPath: string): QuizSession {
  const latestSession = latestSessions.get(quizzesPath)
  if (latestSession?.state.value.status === 'running') {
    return latestSession
  }
  const session = createQuizSession(quizzesPath)
  latestSessions.set(quizzesPath, session)
  void session.load()
  return session
}

function createQuizSession(quizzesPath: string) {
  const { state, runAction, cancelAction } = useServerAction()
  const { state: loadingState, runAction: runLoading } = useServerAction()
  const progress = ref<QuizProgress>({ status: 'not_started' })
  const completedQuizzes = ref<CompletedQuiz[]>([])
  const answerSaving = shallowRef<ReturnType<typeof createDelayedSaving>>()

  function showQuiz(quiz: Quiz) {
    const drafts = quiz.questions.map((question, index) => {
      const answer = quiz.answers?.[index]
      return answer ? restoreAnswerDraft(answer) : createAnswerDraft(question)
    })
    const answeredQuiz = ref({ quiz, drafts })
    progress.value = { status: 'answering', answeredQuiz: answeredQuiz.value }
    answerSaving.value = createDelayedSaving(`/quizzes/${quiz.id}/answers`, () => ({
      answers: answeredQuiz.value.drafts.map(saveUnfinishedAnswer),
    }))
  }

  async function showOverview() {
    const { unfinished, completed } = await loadQuizOverview(quizzesPath)
    completedQuizzes.value = completed
    if (unfinished === null) {
      progress.value = { status: 'not_started' }
    } else {
      showQuiz(unfinished)
    }
  }

  function load() {
    return runLoading(showOverview)
  }

  async function start() {
    const outcome = await runAction(async (cancellation) => {
      showQuiz(await startQuiz(quizzesPath, cancellation))
    })
    if (outcome === 'succeeded') {
      await runLoading(async () => {
        completedQuizzes.value = (await loadQuizOverview(quizzesPath)).completed
      })
    }
  }

  function submit(answeredQuiz: AnsweredQuiz) {
    return runAction(async (cancellation) => {
      const answers = completeAnswers(answeredQuiz)
      try {
        const result = await submitAnswers(answeredQuiz.quiz.id, answers, cancellation)
        progress.value = { status: 'graded', answeredQuiz, result }
      } catch (error) {
        if (error instanceof ServerError && error.status === 422) {
          await showOverview()
        }
        throw error
      }
    })
  }

  function saveBeforeLeaving() {
    if (progress.value.status === 'answering') {
      answerSaving.value?.saveBeforeLeaving()
    }
  }

  return {
    state,
    loadingState,
    progress,
    completedQuizzes,
    answerSaving,
    load,
    start,
    submit,
    cancelAction,
    saveBeforeLeaving,
  }
}

function completeAnswers({ drafts }: AnsweredQuiz) {
  return drafts.map((draft, index) => {
    const answer = completeAnswer(draft)
    if (answer === undefined) {
      throw new ReadableError(
        translate('Question {number} has no complete answer', { number: index + 1 }),
      )
    }
    return answer
  })
}
