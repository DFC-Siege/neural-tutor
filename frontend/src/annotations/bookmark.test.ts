import { expect, test } from 'vitest'
import type { KnowledgeOverview, SubjectOverview } from '../knowledge_graph/knowledge_overview'
import { groupBookmarksByCategory } from './bookmark'

function createSubject(id: string, categoryId: string | null): SubjectOverview {
  return { id, title: id, summary: '', category_id: categoryId, progress: { status: 'discovered' } }
}

test('bookmarks are grouped by category and subject', () => {
  const overview: KnowledgeOverview = {
    subjects: [createSubject('entropy', 'physics'), createSubject('heat', 'physics'), createSubject('art', null)],
    connections: [],
    categories: [
      { id: 'science', parent_category_id: null, name: 'Science' },
      { id: 'physics', parent_category_id: 'science', name: 'Physics' },
    ],
  }
  const bookmarks = [
    { inquiry_id: '1', subject_id: 'art', question: 'What?' },
    { inquiry_id: '2', subject_id: 'entropy', question: 'Why?' },
    { inquiry_id: '3', subject_id: 'entropy', question: 'How?' },
  ]

  const groups = groupBookmarksByCategory(overview, bookmarks).map(({ categoryPath, subjects }) => [
    categoryPath,
    subjects.map(({ subject, bookmarks }) => [subject.id, bookmarks.length]),
  ])

  expect(groups).toEqual([
    ['Science › Physics', [['entropy', 2]]],
    ['Uncategorized', [['art', 1]]],
  ])
})
