import { expect, test } from 'vitest'
import type { Inquiry } from './inquiry'
import { findInquiryPath, orderVisibleInquiries } from './inquiry_tree'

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

const inquiries = [
  createInquiry('introduction', null),
  createInquiry('other question', null),
  createInquiry('why', 'introduction'),
  createInquiry('deeper why', 'why'),
]

function listVisible(openInquiryIds: string[]) {
  return orderVisibleInquiries(inquiries, new Set(openInquiryIds)).map(({ inquiry, level }) => [
    inquiry.id,
    level,
  ])
}

test('follow-up inquiries are placed below their opened parent', () => {
  expect(listVisible(['introduction', 'why'])).toEqual([
    ['introduction', 0],
    ['why', 1],
    ['deeper why', 2],
    ['other question', 0],
  ])
})

test('a closed inquiry hides what was asked below it', () => {
  expect(listVisible(['introduction'])).toEqual([
    ['introduction', 0],
    ['why', 1],
    ['other question', 0],
  ])
})

test('the path to an inquiry starts at its first question', () => {
  expect(findInquiryPath(inquiries, 'deeper why')).toEqual(['introduction', 'why', 'deeper why'])
})
