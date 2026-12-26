import type { QuizAnswer, QuizQuestion } from '../quiz'

export type AnswerDraft =
  | { kind: 'multiple_choice'; selectedOption: number | undefined }
  | { kind: 'short_answer'; answer: string }
  | { kind: 'calculation'; value: string }
  | { kind: 'ordering'; items: string[] }
  | { kind: 'matching'; matches: (string | undefined)[] }
  | { kind: 'open'; answer: string }

export function createAnswerDraft(question: QuizQuestion): AnswerDraft {
  switch (question.kind) {
    case 'multiple_choice':
      return { kind: 'multiple_choice', selectedOption: undefined }
    case 'calculation':
      return { kind: 'calculation', value: '' }
    case 'ordering':
      return { kind: 'ordering', items: question.items }
    case 'matching':
      return { kind: 'matching', matches: question.items.map(() => undefined) }
    case 'short_answer':
    case 'open':
      return { kind: question.kind, answer: '' }
  }
}

export function completeAnswer(draft: AnswerDraft): QuizAnswer | undefined {
  switch (draft.kind) {
    case 'multiple_choice':
      return draft.selectedOption === undefined
        ? undefined
        : { kind: 'multiple_choice', selected_option: draft.selectedOption }
    case 'calculation': {
      const value = parseNumber(draft.value)
      return value === undefined ? undefined : { kind: 'calculation', value }
    }
    case 'matching': {
      const matches = draft.matches.filter((match) => match !== undefined)
      return matches.length === draft.matches.length ? { kind: 'matching', matches } : undefined
    }
    case 'ordering':
      return draft
    case 'short_answer':
    case 'open':
      return draft.answer.trim() === '' ? undefined : draft
  }
}

function parseNumber(text: string): number | undefined {
  const value = Number(text.trim().replace(',', '.'))
  return text.trim() === '' || Number.isNaN(value) ? undefined : value
}
