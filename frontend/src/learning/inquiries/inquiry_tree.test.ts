import { expect, test } from 'vitest'
import { orderInquiriesByChain } from './inquiry_tree'
import type { Inquiry } from './inquiry'

function createInquiry(id: string, parentInquiryId: string | null): Inquiry {
  return {
    id,
    parent_inquiry_id: parentInquiryId,
    question: 'Why?',
    explanation: 'Because.',
    depth: 'goes_deeper',
    citations: [], tools: [],
  }
}

test('follow-up inquiries are placed below their parent', () => {
  const inquiries = [
    createInquiry('introduction', null),
    createInquiry('other question', null),
    createInquiry('why', 'introduction'),
    createInquiry('deeper why', 'why'),
  ]

  const order = orderInquiriesByChain(inquiries).map(({ inquiry, level }) => [inquiry.id, level])

  expect(order).toEqual([
    ['introduction', 0],
    ['why', 1],
    ['deeper why', 2],
    ['other question', 0],
  ])
})
