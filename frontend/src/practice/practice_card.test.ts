import { expect, test } from 'vitest'
import type { MasteryLevel } from '../knowledge_graph/mastery'
import { orderExtraCards, type PracticeCard } from './practice_card'
import { continueRound, keepCards, orderDueCards, startRound } from './practice_round'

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
  expect([...(round.steps[0] ?? [])].sort()).toEqual(['a', 'e', 'i', 'o', 'u'])
  round = continueRound(round, 'a', 'forgotten')
  for (const name of ['i', 'u', 'e', 'o']) {
    round = continueRound(round, name, 'remembered')
  }
  expect(round.steps[0]).toEqual(['a'])
  round = continueRound(round, 'a', 'remembered')
  expect([...(round.steps[0] ?? [])].sort()).toEqual(['ka', 'ki'])
  expect(round.steps).toHaveLength(1)
  expect(round.forgottenCards).toEqual(['a'])
})

test('a removed card does not hold up its step', () => {
  const cards = ['a', 'i', 'u', 'e', 'o', 'ka'].map((name) => createCard(name, 'unfamiliar'))
  const round = keepCards(startRound('due', cards), cards.slice(5))
  expect(round.steps).toEqual([['ka']])
  expect(continueRound(round, 'ka', 'remembered').steps).toEqual([])
})
