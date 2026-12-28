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

function describePath(subjectId: string, chapterId: string | undefined) {
  const chapterPath = chapterId === undefined ? '' : `/chapters/${chapterId}`
  return `/subjects/${subjectId}${chapterPath}/quizzes`
}

export function loadQuizOverview(subjectId: string, chapterId: string | undefined) {
  return sendRequest<QuizOverview>('GET', describePath(subjectId, chapterId))
}

export function startQuiz(
  subjectId: string,
  chapterId: string | undefined,
  cancellation: AbortSignal,
) {
  return sendRequest<Quiz>('POST', describePath(subjectId, chapterId), undefined, cancellation)
}

export function submitAnswers(
  quizId: string,
  answers: ExerciseAnswer[],
  cancellation: AbortSignal,
) {
  return sendRequest<QuizResult>('POST', `/quizzes/${quizId}/answers`, { answers }, cancellation)
}
