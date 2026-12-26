import { expect, test } from 'vitest'
import { completeAnswer, createAnswerDraft } from './answer_draft'

test('an untouched question is unanswered, except for an ordering', () => {
  const matching = createAnswerDraft({ kind: 'matching', question: '', items: ['か'], matches: ['ka'] })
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
