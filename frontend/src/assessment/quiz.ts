import type { Mastery } from '../knowledge_graph/knowledge_overview'
import { sendRequest } from '../server/request'

export type QuizQuestion =
  | { kind: 'multiple_choice'; question: string; options: string[] }
  | { kind: 'open'; question: string }

export type Quiz = { id: string; questions: QuizQuestion[] }

export type QuizAnswer =
  | { kind: 'multiple_choice'; selected_option: number }
  | { kind: 'open'; answer: string }

export type Verdict = 'correct' | 'partly_correct' | 'incorrect'

export type QuizResult = { grades: { verdict: Verdict; feedback: string }[]; mastery: Mastery }

export function startQuiz(subjectId: string, cancellation: AbortSignal) {
  return sendRequest<Quiz>('POST', `/subjects/${subjectId}/quizzes`, undefined, cancellation)
}

export function submitAnswers(quizId: string, answers: QuizAnswer[], cancellation: AbortSignal) {
  return sendRequest<QuizResult>('POST', `/quizzes/${quizId}/answers`, { answers }, cancellation)
}
