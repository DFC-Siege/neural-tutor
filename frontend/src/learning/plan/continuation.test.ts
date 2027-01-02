import { expect, test } from 'vitest'
import { describeExtendedWish, describeNextWish } from './continuation'
import type { Chapter, LearningPlan } from './learning_plan'

function createChapter(title: string, state: Chapter['state'], has_lesson: boolean): Chapter {
  return { id: title, title, goal: '', state, has_lesson }
}

function createPlan(wish: string, chapters: Chapter[]): LearningPlan {
  return { wish, approach: '', chapters }
}

test('an extended plan keeps the earlier wish', () => {
  expect(describeExtendedWish('Read manga', 'Kanji')).toBe(
    'Read manga\n\nNext I want to learn: Kanji',
  )
  expect(describeExtendedWish('', 'Kanji')).toBe('Next I want to learn: Kanji')
  const longWish = describeExtendedWish('a'.repeat(4000), 'Kanji')
  expect(longWish).toHaveLength(4000)
  expect(longWish.endsWith('Next I want to learn: Kanji')).toBe(true)
})

test('a shortened wish never ends in half an emoji', () => {
  const plan = createPlan('🌸'.repeat(4000), [])
  for (const wish of [
    describeExtendedWish(plan.wish, 'Kanji'),
    describeNextWish('Manga', 'Kanji', plan),
  ]) {
    expect(Array.from(wish)).toHaveLength(4000)
    expect(wish).not.toMatch(/\p{Surrogate}/u)
  }
})

test('a next plan knows what was learned and leaves out unopened chapters', () => {
  const chapters = [
    createChapter('Hiragana', 'understood', true),
    createChapter('Katakana', 'open', true),
    createChapter('Slang', 'open', false),
  ]
  expect(describeNextWish('Reading manga', 'Kanji', createPlan('Read manga', chapters))).toBe(
    'I want to learn: Kanji\n\nI already learned in “Reading manga”:\n- Hiragana\n\n' +
      'I saw this, but may not know it well yet:\n- Katakana\n\nWhat I wrote for that plan: Read manga',
  )
  expect(describeNextWish('Reading manga', 'Kanji', createPlan('', []))).toBe(
    'I want to learn: Kanji',
  )
})

test('the wish of a next plan is never too long for the server', () => {
  const chapters = Array.from({ length: 50 }, () =>
    createChapter('a'.repeat(200), 'understood', true),
  )
  expect(describeNextWish('Reading manga', 'Kanji', createPlan('', chapters))).toHaveLength(4000)
})
