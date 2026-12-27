import { bookmarks } from '../bookmarks/bookmark'
import { hasPassage, subjectNotes } from '../notes/note'
import { describeMarkId } from '../passages/passage_marks'

export type LinkedPassage = { inquiryId: string; markId: string }

export function findLinkedPassage(
  hash: string,
  inquiryIds: string[],
): LinkedPassage | undefined {
  const linkedPassages = [
    ...inquiryIds.map((id) => ({ inquiryId: id, markId: id })),
    ...bookmarks.value.map(({ id, inquiry_id }) => ({
      inquiryId: inquiry_id,
      markId: describeMarkId('bookmark', id),
    })),
    ...subjectNotes.value.filter(hasPassage).map(({ id, passage }) => ({
      inquiryId: passage.inquiry_id,
      markId: describeMarkId('note', id),
    })),
  ]
  return linkedPassages.find(({ markId }) => hash === `#${markId}`)
}
