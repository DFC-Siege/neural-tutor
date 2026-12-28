import { expect, test } from 'vitest'
import { locateTeachingPlace } from './lesson_location'
import { findRelatedSubjects, type KnowledgeOverview } from './knowledge_overview'

const overview: KnowledgeOverview = {
  subjects: [
    {
      id: 'entropy',
      title: 'Entropy',
      summary: '',
      category_ids: ['physics'],
      scope: null,
      progress: { status: 'explored', inquiry_count: 1, mastery: null },
    },
    {
      id: 'probability',
      title: 'Probability',
      summary: '',
      category_ids: [],
      scope: null,
      progress: { status: 'discovered' },
    },
  ],
  connections: [{ from_subject_id: 'entropy', to_subject_id: 'probability', kind: 'explained_by' }],
  categories: [
    { id: 'science', parent_category_id: null, name: 'Science' },
    { id: 'physics', parent_category_id: 'science', name: 'Physics' },
    { id: 'art', parent_category_id: null, name: 'Art' },
  ],
}

test('relations are described from the side of the selected subject', () => {
  expect(findRelatedSubjects(overview, 'entropy')[0]?.relation).toBe('Explained by')
  expect(findRelatedSubjects(overview, 'probability')[0]?.relation).toBe('Helps explain')
})

test('a teaching place opens its chapter or its lesson', () => {
  const chapter = { kind: 'chapter', subject_id: 'manga', chapter_id: 'hiragana' } as const
  expect(locateTeachingPlace(chapter)).toEqual({
    name: 'chapter',
    params: { subjectId: 'manga', chapterId: 'hiragana' },
  })
  const lesson = {
    kind: 'lesson',
    subject_id: 'physics',
    chapter_id: null,
    inquiry_id: 'locality',
  } as const
  expect(locateTeachingPlace(lesson)).toMatchObject({ name: 'subject', hash: '#locality' })
})
