import type { Inquiry } from '../subject'

export const WHY_QUESTION = 'Why is that?'

export type InquiryWithLevel = { inquiry: Inquiry; level: number }

export function orderInquiriesByChain(
  inquiries: Inquiry[],
  parentInquiryId: string | null = null,
  level = 0,
): InquiryWithLevel[] {
  return inquiries
    .filter((inquiry) => inquiry.parent_inquiry_id === parentInquiryId)
    .flatMap((inquiry) => [
      { inquiry, level },
      ...orderInquiriesByChain(inquiries, inquiry.id, level + 1),
    ])
}
