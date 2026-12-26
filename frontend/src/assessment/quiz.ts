import type { Mastery } from '../knowledge_graph/mastery'
import { sendRequest } from '../server/request'

export type QuizQuestion =
  | { kind: 'multiple_choice'; question: string; options: string[] }
  | { kind: 'short_answer'; question: string }
  | { kind: 'calculation'; question: string; unit: string }
  | { kind: 'ordering'; question: string; items: string[] }
  | { kind: 'matching'; question: string; items: string[]; matches: string[] }
  | { kind: 'open'; question: string }

export type ReferenceTest = { title: string; url: string }

export type Quiz = { id: string; questions: QuizQuestion[]; reference_tests: ReferenceTest[] }

export type QuizAnswer =
  | { kind: 'multiple_choice'; selected_option: number }
  | { kind: 'short_answer'; answer: string }
  | { kind: 'calculation'; value: number }
  | { kind: 'ordering'; items: string[] }
  | { kind: 'matching'; matches: string[] }
  | { kind: 'open'; answer: string }

export type Verdict = 'correct' | 'partly_correct' | 'incorrect'

export type QuizResult = { grades: { verdict: Verdict; feedback: string }[]; mastery: Mastery }

export function startQuiz(subjectId: string, cancellation: AbortSignal) {
  return sendRequest<Quiz>('POST', `/subjects/${subjectId}/quizzes`, undefined, cancellation)
}

export function submitAnswers(quizId: string, answers: QuizAnswer[], cancellation: AbortSignal) {
  return sendRequest<QuizResult>('POST', `/quizzes/${quizId}/answers`, { answers }, cancellation)
}
