import { ref } from 'vue'
import { translate } from '../../localization/translate'
import {
  describeCategoryPath,
  findCategoryPath,
  type KnowledgeOverview,
  type SubjectOverview,
} from '../../knowledge_graph/knowledge_overview'
import { sendRequest } from '../../server/request'
import type { Passage } from '../passages/text_range'

export type Bookmark = Passage & { id: string; inquiry_id: string; subject_id: string }

export type BookmarkedSubject = { subject: SubjectOverview; bookmarks: Bookmark[] }

export type BookmarkedCategory = { categoryPath: string; subjects: BookmarkedSubject[] }

export const bookmarks = ref<Bookmark[]>([])

export async function reloadBookmarks() {
  bookmarks.value = await sendRequest<Bookmark[]>('GET', '/bookmarks')
}

export async function addBookmark(
  inquiryId: string,
  passage: Passage,
  replacedBookmarkIds: string[],
) {
  const request = { passage, replaced_bookmark_ids: replacedBookmarkIds }
  await sendRequest<void>('POST', `/inquiries/${inquiryId}/bookmarks`, request)
  await reloadBookmarks()
}

export async function deleteBookmark(bookmarkId: string) {
  await sendRequest<void>('DELETE', `/bookmarks/${bookmarkId}`)
  await reloadBookmarks()
}

export function groupBookmarksByCategory(
  overview: KnowledgeOverview,
  allBookmarks: Bookmark[],
): BookmarkedCategory[] {
  const subjectsByCategory = new Map<string, BookmarkedSubject[]>()
  for (const subject of overview.subjects) {
    const subjectBookmarks = allBookmarks.filter(({ subject_id }) => subject_id === subject.id)
    if (subjectBookmarks.length === 0) {
      continue
    }
    const [mainCategoryId] = subject.category_ids
    const categoryPath =
      mainCategoryId === undefined
        ? translate('Uncategorized')
        : describeCategoryPath(findCategoryPath(overview, mainCategoryId))
    const subjects = subjectsByCategory.get(categoryPath) ?? []
    subjectsByCategory.set(categoryPath, [...subjects, { subject, bookmarks: subjectBookmarks }])
  }
  return [...subjectsByCategory]
    .map(([categoryPath, subjects]) => ({ categoryPath, subjects }))
    .sort((first, second) => first.categoryPath.localeCompare(second.categoryPath))
}
