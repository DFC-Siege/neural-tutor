import { expect, test } from 'vitest'
import {
  completeAnswer,
  createAnswerDraft,
  restoreAnswerDraft,
  saveUnfinishedAnswer,
} from './answer_draft'
import type { ExerciseAnswer } from './exercise'

test('an untouched question is unanswered, except for an ordering', () => {
  const matching = createAnswerDraft({
    kind: 'matching',
    question: '',
    items: ['か'],
    matches: ['ka'],
  })
  const ordering = createAnswerDraft({ kind: 'ordering', question: '', items: ['b', 'a'] })
  expect(completeAnswer(matching)).toBeUndefined()
  expect(completeAnswer(ordering)).toEqual({ kind: 'ordering', items: ['b', 'a'] })
})

test('numbers may use a decimal comma or point', () => {
  expect(completeAnswer({ kind: 'calculation', value: '18,02' })).toEqual({
    kind: 'calculation',
    value: 18.02,
  })
  expect(completeAnswer({ kind: 'calculation', value: 'many' })).toBeUndefined()
})

test('an earlier answer can be shown and given again', () => {
  const answers = [
    { kind: 'multiple_choice', selected_option: 2 },
    { kind: 'calculation', value: 0.5 },
    { kind: 'matching', matches: ['ka'] },
    { kind: 'open', answer: 'Because' },
  ] as const
  for (const answer of answers) {
    const copy = structuredClone(answer) as ExerciseAnswer
    expect(completeAnswer(restoreAnswerDraft(copy))).toEqual(answer)
  }
})

test('a half finished matching is kept, and an empty answer is not', () => {
  const matching = { kind: 'matching' as const, matches: ['ka', undefined] }
  const saved = saveUnfinishedAnswer(matching)
  expect(saved && restoreAnswerDraft(saved)).toEqual(matching)
  expect(saveUnfinishedAnswer({ kind: 'open', answer: ' ' })).toBeNull()
})
