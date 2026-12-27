import type { Inquiry } from './inquiry'

export type LessonPart = { inquiry: Inquiry; earlierInquiry: Inquiry | undefined }

export function listLessonParts(inquiries: Inquiry[]): LessonPart[] {
  return inquiries.map((inquiry, index) => ({
    inquiry,
    earlierInquiry: inquiries
      .slice(0, Math.max(index - 1, 0))
      .find(({ id }) => id === inquiry.parent_inquiry_id),
  }))
}
