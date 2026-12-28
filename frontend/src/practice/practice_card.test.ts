import { expect, test } from 'vitest'
import type { MasteryLevel } from '../knowledge_graph/mastery'
import { orderExtraCards, type PracticeCard } from './practice_card'
import { continueRound, listRemainingCards, orderDueCards, startRound } from './practice_round'
import { isTypedAnswerCorrect } from './typed_answer'

function createCard(id: string, level: MasteryLevel): PracticeCard {
  return {
    id,
    level,
    subject_id: 'japanese',
    language_code: 'ja-JP',
    category: 'Characters',
    front: id,
    back: id,
    pronunciation: '',
    example: '',
    example_translation: '',
    next_review_at: '2030-01-01T00:00:00Z',
  }
}

test('an extra round holds every card, the weakest first', () => {
  const round = orderExtraCards([
    createCard('ka', 'mastered'),
    createCard('ha', 'unfamiliar'),
    createCard('na', 'familiar'),
  ])
  expect(round.map(({ id }) => id)).toEqual(['ha', 'na', 'ka'])
})

test('known cards come before new ones, and new ones stay with their group', () => {
  const inGroup = (id: string, category: string) => ({ ...createCard(id, 'unfamiliar'), category })
  const cards = orderDueCards([
    inGroup('ka', 'K-row'),
    inGroup('a', 'Vowels'),
    createCard('wa', 'learning'),
    inGroup('ki', 'K-row'),
  ])
  expect(cards.map(({ id }) => id)).toEqual(['wa', 'ka', 'ki', 'a'])
})

test('the next step starts when every card of this one is known', () => {
  const names = ['a', 'i', 'u', 'e', 'o', 'ka', 'ki']
  let round = startRound(
    'due',
    names.map((name) => createCard(name, 'unfamiliar')),
  )
  expect([...round.currentStep].sort()).toEqual(['a', 'e', 'i', 'o', 'u'])
  round = continueRound(round, 'a', 'forgotten')
  for (const name of ['i', 'u', 'e', 'o']) {
    round = continueRound(round, name, 'remembered')
  }
  expect(round.currentStep).toEqual(['a'])
  round = continueRound(round, 'a', 'remembered')
  expect([...round.currentStep].sort()).toEqual(['ka', 'ki'])
  expect(listRemainingCards(round)).toHaveLength(2)
  expect(round.forgottenCards).toEqual(['a'])
})

test('typed answers may leave out remarks, accents and articles', () => {
  const card = { ...createCard('house', 'unfamiliar'), back: 'the house / café (building)' }
  for (const answer of ['House', ' cafe ', 'the house']) {
    expect(isTypedAnswerCorrect(card, answer)).toBe(true)
  }
  for (const answer of ['', 'building', 'hous']) {
    expect(isTypedAnswerCorrect(card, answer)).toBe(false)
  }
  const kana = { ...createCard('ga', 'unfamiliar'), back: 'が' }
  expect(isTypedAnswerCorrect(kana, 'か')).toBe(false)
})
