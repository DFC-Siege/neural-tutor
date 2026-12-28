import { expect, test } from 'vitest'
import type { MasteryLevel } from '../knowledge_graph/mastery'
import { chooseExtraRound, type PracticeCard } from './practice_card'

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
  const round = chooseExtraRound([
    createCard('ka', 'mastered'),
    createCard('ha', 'unfamiliar'),
    createCard('na', 'familiar'),
  ])
  expect(round).toEqual(['ha', 'na', 'ka'])
})
