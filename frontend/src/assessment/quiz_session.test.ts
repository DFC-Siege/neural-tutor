import { afterEach, expect, test, vi } from 'vitest'
import type { Quiz } from './quiz'
import { openQuizSession } from './quiz_session'

const quiz: Quiz = {
  id: 'quiz',
  questions: [{ kind: 'open', question: 'Why?' }],
  answers: [{ kind: 'open', answer: 'Because' }],
  reference_tests: [],
}

afterEach(() => vi.unstubAllGlobals())

function answerRequests(answer: (method: string) => Response | Promise<Response>) {
  vi.stubGlobal('fetch', async (_: string, { method }: RequestInit) => answer(method ?? 'GET'))
}

async function openUnfinishedQuiz(path: string) {
  const session = openQuizSession(path)
  await vi.waitFor(() => expect(session.progress.value.status).toBe('answering'))
  const progress = session.progress.value
  if (progress.status !== 'answering') {
    throw new Error('The quiz is not shown')
  }
  return { session, answeredQuiz: progress.answeredQuiz }
}

test('a test that is being checked is still being checked after coming back', async () => {
  let finishChecking: (response: Response) => void = () => {}
  answerRequests((method) =>
    method === 'GET'
      ? Response.json({ unfinished: quiz, completed: [] })
      : new Promise((resolve) => (finishChecking = resolve)),
  )
  const { session, answeredQuiz } = await openUnfinishedQuiz('/checked')
  expect(answeredQuiz.drafts).toEqual([{ kind: 'open', answer: 'Because' }])
  const checking = session.submit(answeredQuiz)
  expect(openQuizSession('/checked')).toBe(session)

  finishChecking(Response.json({ grades: [], mastery: null }))
  await checking
  expect(session.progress.value.status).toBe('graded')
  expect(openQuizSession('/checked')).not.toBe(session)
})

test('a test that was completed elsewhere moves to the previous tests', async () => {
  const completed = { ...quiz, completed_at: '2026-12-28T12:00:00Z', grades: [] }
  let isCompleted = false
  answerRequests((method) => {
    if (method === 'GET') {
      return Response.json({
        unfinished: isCompleted ? null : quiz,
        completed: isCompleted ? [completed] : [],
      })
    }
    isCompleted = true
    return Response.json({ message: 'This quiz was already completed' }, { status: 422 })
  })
  const { session, answeredQuiz } = await openUnfinishedQuiz('/elsewhere')
  await session.submit(answeredQuiz)
  expect(session.state.value.status).toBe('failed')
  expect(session.progress.value.status).toBe('not_started')
  expect(session.completedQuizzes.value).toHaveLength(1)
})
