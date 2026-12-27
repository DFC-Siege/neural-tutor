import { expect, test } from 'vitest'
import type { Inquiry } from './inquiry'
import { listLessonParts } from './lesson_parts'

function createInquiry(id: string, parentInquiryId: string | null): Inquiry {
  return {
    id,
    parent_inquiry_id: parentInquiryId,
    chapter_id: null,
    question: 'Why?',
    explanation: 'Because.',
    depth: 'goes_deeper',
    citations: [],
    exercises: [],
    tools: [],
  }
}

function listEarlierInquiries(inquiries: Inquiry[]) {
  return listLessonParts(inquiries).map(({ inquiry, earlierInquiry }) => [
    inquiry.id,
    earlierInquiry?.id,
  ])
}

test('parts keep the order in which they were asked', () => {
  const inquiries = [
    createInquiry('introduction', null),
    createInquiry('why', 'introduction'),
    createInquiry('deeper why', 'why'),
  ]

  expect(listEarlierInquiries(inquiries)).toEqual([
    ['introduction', undefined],
    ['why', undefined],
    ['deeper why', undefined],
  ])
})

test('a part names the earlier part it follows when another part is in between', () => {
  const inquiries = [
    createInquiry('introduction', null),
    createInquiry('why', 'introduction'),
    createInquiry('side question', 'introduction'),
    createInquiry('new start', null),
  ]

  expect(listEarlierInquiries(inquiries)).toEqual([
    ['introduction', undefined],
    ['why', undefined],
    ['side question', 'introduction'],
    ['new start', undefined],
  ])
})
