import { sendRequest } from '../server/request'
import type { Exercise, ExerciseAnswer, Grade } from './exercise'

export type LessonExercise = {
  id: string
  exercise: Exercise
  latest_attempt: { answer: ExerciseAnswer; grade: Grade } | null
}

export function checkAnswer(exerciseId: string, answer: ExerciseAnswer, cancellation: AbortSignal) {
  const path = `/lesson-exercises/${exerciseId}/attempts`
  return sendRequest<Grade>('POST', path, { answer }, cancellation)
}
