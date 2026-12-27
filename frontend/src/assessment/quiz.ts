import type { Exercise, ExerciseAnswer, Grade } from '../exercises/exercise'
import type { Mastery } from '../knowledge_graph/mastery'
import { sendRequest } from '../server/request'

export type ReferenceTest = { title: string; url: string }

export type Quiz = { id: string; questions: Exercise[]; reference_tests: ReferenceTest[] }

export type QuizResult = { grades: Grade[]; mastery: Mastery | null }

export function startQuiz(
  subjectId: string,
  chapterId: string | undefined,
  cancellation: AbortSignal,
) {
  const chapterPath = chapterId === undefined ? '' : `/chapters/${chapterId}`
  const path = `/subjects/${subjectId}${chapterPath}/quizzes`
  return sendRequest<Quiz>('POST', path, undefined, cancellation)
}

export function submitAnswers(
  quizId: string,
  answers: ExerciseAnswer[],
  cancellation: AbortSignal,
) {
  return sendRequest<QuizResult>('POST', `/quizzes/${quizId}/answers`, { answers }, cancellation)
}
