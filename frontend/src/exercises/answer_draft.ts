import type { Exercise, ExerciseAnswer } from './exercise'

export type AnswerDraft =
  | { kind: 'multiple_choice'; selectedOption: number | undefined }
  | { kind: 'short_answer'; answer: string }
  | { kind: 'calculation'; value: string }
  | { kind: 'ordering'; items: string[] }
  | { kind: 'matching'; matches: (string | undefined)[] }
  | { kind: 'open'; answer: string }

export function createAnswerDraft(exercise: Exercise): AnswerDraft {
  switch (exercise.kind) {
    case 'multiple_choice':
      return { kind: 'multiple_choice', selectedOption: undefined }
    case 'calculation':
      return { kind: 'calculation', value: '' }
    case 'ordering':
      return { kind: 'ordering', items: exercise.items }
    case 'matching':
      return { kind: 'matching', matches: exercise.items.map(() => undefined) }
    case 'short_answer':
    case 'open':
      return { kind: exercise.kind, answer: '' }
  }
}

export function restoreAnswerDraft(answer: ExerciseAnswer): AnswerDraft {
  switch (answer.kind) {
    case 'multiple_choice':
      return { kind: 'multiple_choice', selectedOption: answer.selected_option }
    case 'calculation':
      return { kind: 'calculation', value: String(answer.value) }
    case 'matching':
      return { kind: 'matching', matches: answer.matches.map((match) => match || undefined) }
    default:
      return JSON.parse(JSON.stringify(answer))
  }
}

export function saveUnfinishedAnswer(draft: AnswerDraft): ExerciseAnswer | null {
  return draft.kind === 'matching'
    ? { kind: 'matching', matches: draft.matches.map((match) => match ?? '') }
    : (completeAnswer(draft) ?? null)
}

export function completeAnswer(draft: AnswerDraft): ExerciseAnswer | undefined {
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
