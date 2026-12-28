import { expect, test } from 'vitest'
import type { Category } from '../../knowledge_graph/knowledge_overview'
import { createSubject } from '../test_overview'
import { buildSubjectMap, findGroup } from './subject_map'

function createCategory(id: string, parent: string | null = null): Category {
  return { id, parent_category_id: parent, name: id }
}

test('a subject belongs to all of its topics and its first topic leads', () => {
  const map = buildSubjectMap(
    {
      subjects: [
        createSubject('hiragana', ['reading', 'writing']),
        createSubject('kanji', ['writing']),
        createSubject('loose', []),
      ],
      connections: [
        { from_subject_id: 'hiragana', to_subject_id: 'loose', kind: 'part_of' },
        { from_subject_id: 'hiragana', to_subject_id: 'unknown', kind: 'part_of' },
      ],
      categories: [
        createCategory('japanese'),
        createCategory('reading', 'japanese'),
        createCategory('writing', 'japanese'),
      ],
    },
    'Uncategorized',
  )
  expect(map.groups.map(({ name }) => name)).toEqual(['japanese', 'Uncategorized'])
  const [hiragana] = map.subjects
  expect(hiragana?.mainTopic.name).toBe('reading')
  expect(hiragana?.topics.map(({ name }) => name)).toEqual(['reading', 'writing'])
  const writing = map.topics.find(({ name }) => name === 'writing')
  expect(writing?.members).toHaveLength(2)
  expect(writing?.mainMembers).toHaveLength(1)
  expect(map.connections.map(({ crossesGroups }) => crossesGroups)).toEqual([true])
})

test('a dominant category with several fields is split into those fields', () => {
  const categories = [
    createCategory('science'),
    createCategory('physics', 'science'),
    createCategory('heat', 'physics'),
    createCategory('biology', 'science'),
    createCategory('cells', 'biology'),
    createCategory('languages'),
    createCategory('japanese', 'languages'),
  ]
  const subjects = [
    ...Array.from({ length: 7 }, (_, index) => createSubject(`heat ${index}`, ['heat'])),
    ...Array.from({ length: 7 }, (_, index) => createSubject(`cell ${index}`, ['cells'])),
    createSubject('kanji', ['japanese']),
  ]
  const map = buildSubjectMap({ subjects, connections: [], categories }, 'Uncategorized')
  expect(new Set(map.subjects.map((subject) => findGroup(subject).name))).toEqual(
    new Set(['heat', 'cells', 'japanese']),
  )

  const someSubjects = [...subjects.slice(0, 2), ...subjects.slice(-1)]
  const smallMap = buildSubjectMap(
    { subjects: [...someSubjects, createSubject('cell', ['cells'])], connections: [], categories },
    'Uncategorized',
  )
  expect(new Set(smallMap.groups.map(({ name }) => name))).toEqual(new Set(['science', 'japanese']))
})
