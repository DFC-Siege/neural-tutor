import type { Inquiry } from './inquiry'

export type InquiryWithLevel = { inquiry: Inquiry; level: number }

export function orderVisibleInquiries(
  inquiries: Inquiry[],
  openInquiryIds: ReadonlySet<string>,
  parentInquiryId: string | null = null,
  level = 0,
): InquiryWithLevel[] {
  return inquiries
    .filter((inquiry) => inquiry.parent_inquiry_id === parentInquiryId)
    .flatMap((inquiry) => [
      { inquiry, level },
      ...(openInquiryIds.has(inquiry.id)
        ? orderVisibleInquiries(inquiries, openInquiryIds, inquiry.id, level + 1)
        : []),
    ])
}

export function findInquiryPath(inquiries: Inquiry[], inquiryId: string): string[] {
  const inquiry = inquiries.find(({ id }) => id === inquiryId)
  if (inquiry === undefined) {
    return []
  }
  return inquiry.parent_inquiry_id === null
    ? [inquiryId]
    : [...findInquiryPath(inquiries, inquiry.parent_inquiry_id), inquiryId]
}
