import { ref } from 'vue'
import { sendRequest } from '../server/request'
import type { Exercise, ExerciseAnswer, Grade } from './exercise'

export type ExerciseAttempt = { answer: ExerciseAnswer; grade: Grade }

export type LessonExercise = {
  id: string
  exercise: Exercise
  latest_attempt: ExerciseAttempt | null
}

const newAttempts = ref<Record<string, ExerciseAttempt>>({})

export function findLatestAttempt({ id, latest_attempt }: LessonExercise): ExerciseAttempt | null {
  return newAttempts.value[id] ?? latest_attempt
}

export function forgetNewAttempts(exercises: LessonExercise[]) {
  for (const { id } of exercises) {
    delete newAttempts.value[id]
  }
}

export async function checkAnswer(
  exerciseId: string,
  answer: ExerciseAnswer,
  cancellation: AbortSignal,
) {
  const path = `/lesson-exercises/${exerciseId}/attempts`
  const grade = await sendRequest<Grade>('POST', path, { answer }, cancellation)
  newAttempts.value[exerciseId] = { answer: JSON.parse(JSON.stringify(answer)), grade }
  return grade
}
