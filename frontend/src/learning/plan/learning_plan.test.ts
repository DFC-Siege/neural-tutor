import { expect, test } from 'vitest'
import { describeDifficulties, findNextChapter, moveChapter, type Chapter } from './learning_plan'

function createChapter(id: string, state: Chapter['state'] = 'open'): Chapter {
  return { id, title: id, goal: '', state, has_lesson: false }
}

test('the first chapter that is not understood comes next', () => {
  const chapters = [createChapter('mixing', 'understood'), createChapter('counting')]
  expect(findNextChapter(chapters)?.id).toBe('counting')
  expect(findNextChapter([createChapter('mixing', 'understood')])).toBeUndefined()
})

test('chapters move within the plan and never out of it', () => {
  const chapters = ['first', 'second', 'third'].map((id) => createChapter(id))
  const listIds = (moved: { id: string | null }[]) => moved.map(({ id }) => id)
  expect(listIds(moveChapter(chapters, 1, -1))).toEqual(['second', 'first', 'third'])
  expect(listIds(moveChapter(chapters, 0, -1))).toEqual(['first', 'second', 'third'])
  expect(listIds(moveChapter(chapters, 2, 1))).toEqual(['first', 'second', 'third'])
})

test('difficult questions are added to the wish', () => {
  expect(describeDifficulties('', ['Why?'])).toBe('I found these questions hard:\n- Why?')
})
