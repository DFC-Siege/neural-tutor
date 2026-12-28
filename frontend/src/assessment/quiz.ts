import type { Exercise, ExerciseAnswer, Grade } from '../exercises/exercise'
import type { Mastery } from '../knowledge_graph/mastery'
import { sendRequest } from '../server/request'

export type ReferenceTest = { title: string; url: string }

export type SavedAnswers = (ExerciseAnswer | null)[]

export type Quiz = {
  id: string
  questions: Exercise[]
  answers: SavedAnswers | null
  reference_tests: ReferenceTest[]
}

export type CompletedQuiz = {
  id: string
  completed_at: string
  questions: Exercise[]
  answers: SavedAnswers | null
  grades: Grade[]
}

export type QuizOverview = { unfinished: Quiz | null; completed: CompletedQuiz[] }

export type QuizResult = { grades: Grade[]; mastery: Mastery | null }

export function describeQuizzesPath(subjectId: string, chapterId: string | undefined) {
  const chapterPath = chapterId === undefined ? '' : `/chapters/${chapterId}`
  return `/subjects/${subjectId}${chapterPath}/quizzes`
}

export function loadQuizOverview(quizzesPath: string) {
  return sendRequest<QuizOverview>('GET', quizzesPath)
}

export function startQuiz(quizzesPath: string, cancellation: AbortSignal) {
  return sendRequest<Quiz>('POST', quizzesPath, undefined, cancellation)
}

export function submitAnswers(
  quizId: string,
  answers: ExerciseAnswer[],
  cancellation: AbortSignal,
) {
  return sendRequest<QuizResult>('POST', `/quizzes/${quizId}/answers`, { answers }, cancellation)
}
