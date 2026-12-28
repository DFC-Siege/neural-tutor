import { expect, test } from 'vitest'
import { buildSubjectMap } from '../map/subject_map'
import { createOverview } from '../test_overview'
import { describeHighlight } from './highlight'

const map = buildSubjectMap(createOverview(), 'Uncategorized')
const subject = map.subjects.find(({ id }) => id === 'maths 1')!
const neighbor = map.subjects.find(({ id }) => id === 'physics 1')!
const stranger = map.subjects.find(({ id }) => id === 'music 1')!
const sibling = map.subjects.find(({ id }) => id === 'maths 2')!

test('a subject lights up its connections first and its topic softer', () => {
  const highlight = describeHighlight(map, { kind: 'subject', subject }, '')
  expect(highlight.emphasis?.get(neighbor)).toBe(1)
  expect(highlight.emphasis?.get(sibling)).toBeLessThan(1)
  expect(highlight.emphasis?.has(stranger)).toBe(false)
  expect(highlight.involvedSubjects.has(neighbor)).toBe(true)
  expect(highlight.involvedSubjects.has(stranger)).toBe(false)
})

test('a group lights up with everything that is tied to it', () => {
  const highlight = describeHighlight(map, { kind: 'topic', topic: subject.mainTopic }, '')
  expect(highlight.involvedSubjects.size).toBe(18)
  expect([...highlight.involvedGroups].map(({ name }) => name)).toEqual(['maths', 'physics'])
})

test('searching keeps only matching subjects bright', () => {
  const highlight = describeHighlight(map, { kind: 'nothing' }, 'music')
  expect(highlight.emphasis?.size).toBe(9)
})
