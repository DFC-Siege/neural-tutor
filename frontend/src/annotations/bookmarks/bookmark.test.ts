import { expect, test } from 'vitest'
import type { KnowledgeOverview, SubjectOverview } from '../../knowledge_graph/knowledge_overview'
import { groupBookmarksByCategory, type Bookmark } from './bookmark'

function createSubject(id: string, categoryIds: string[]): SubjectOverview {
  return {
    id,
    title: id,
    summary: '',
    category_ids: categoryIds,
    scope: null,
    progress: { status: 'discovered' },
  }
}

function createBookmark(id: string, subjectId: string): Bookmark {
  return {
    id,
    inquiry_id: id,
    subject_id: subjectId,
    start_position: 0,
    end_position: 5,
    quote: 'Quote',
  }
}

test('bookmarks are grouped by category and subject', () => {
  const overview: KnowledgeOverview = {
    subjects: [
      createSubject('entropy', ['physics', 'science']),
      createSubject('heat', ['physics']),
      createSubject('art', []),
    ],
    connections: [],
    categories: [
      { id: 'science', parent_category_id: null, name: 'Science' },
      { id: 'physics', parent_category_id: 'science', name: 'Physics' },
    ],
  }
  const bookmarks = [
    createBookmark('1', 'art'),
    createBookmark('2', 'entropy'),
    createBookmark('3', 'entropy'),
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
