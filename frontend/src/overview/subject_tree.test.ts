import { expect, test } from 'vitest'
import type {
  KnowledgeOverview,
  SubjectOverview,
  SubjectProgress,
} from '../knowledge_graph/knowledge_overview'
import { buildSubjectTree, findDueSubjects } from './subject_tree'

function createSubject(
  title: string,
  categoryIds: string[],
  progress: SubjectProgress = { status: 'discovered' },
): SubjectOverview {
  return { id: title, title, summary: '', category_ids: categoryIds, scope: null, progress }
}

function createReviewedProgress(nextReviewAt: string): SubjectProgress {
  return {
    status: 'explored',
    inquiry_count: 1,
    mastery: { level: 'learning', next_review_at: nextReviewAt },
  }
}

const overview: KnowledgeOverview = {
  subjects: [
    createSubject('Heat', ['physics', 'cooking'], createReviewedProgress('2026-01-01T00:00:00Z')),
    createSubject('Entropy', ['physics'], createReviewedProgress('2026-03-01T00:00:00Z')),
    createSubject('Painting', []),
  ],
  connections: [],
  categories: [
    { id: 'science', parent_category_id: null, name: 'Science' },
    { id: 'physics', parent_category_id: 'science', name: 'Physics' },
    { id: 'cooking', parent_category_id: null, name: 'Cooking' },
    { id: 'empty', parent_category_id: null, name: 'Empty' },
  ],
}

test('subjects are listed under each of their categories without empty ones', () => {
  const tree = buildSubjectTree(overview, '')
  expect(tree.subjects.map(({ title }) => title)).toEqual(['Painting'])
  expect(tree.branches.map(({ category }) => category.name)).toEqual(['Science', 'Cooking'])
  const physics = tree.branches[0]?.branches[0]
  expect(physics?.subjects.map(({ title }) => title)).toEqual(['Entropy', 'Heat'])
  expect(tree.branches[1]?.subjects.map(({ title }) => title)).toEqual(['Heat'])
})

test('searching keeps only matching subjects and their categories', () => {
  const tree = buildSubjectTree(overview, 'paint')
  expect(tree.branches).toEqual([])
  expect(tree.subjects).toHaveLength(1)
})

test('subjects are due when their review date has passed or a card is due', () => {
  const dueSubjects = findDueSubjects(
    overview,
    new Set(['Painting']),
    new Date('2026-02-01T00:00:00Z'),
  )
  expect(dueSubjects.map(({ title }) => title)).toEqual(['Heat', 'Painting'])
})
