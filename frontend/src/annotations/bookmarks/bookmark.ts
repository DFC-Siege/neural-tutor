import { computed, ref } from 'vue'
import {
  describeCategoryPath,
  findCategoryPath,
  type KnowledgeOverview,
  type SubjectOverview,
} from '../../knowledge_graph/knowledge_overview'
import { sendRequest } from '../../server/request'
import type { TextRange } from './text_range'

export type Highlight = TextRange & { quote: string }

export type Bookmark = Highlight & { id: string; inquiry_id: string; subject_id: string }

export type BookmarkedSubject = { subject: SubjectOverview; bookmarks: Bookmark[] }

export type BookmarkedCategory = { categoryPath: string; subjects: BookmarkedSubject[] }

export const bookmarks = ref<Bookmark[]>([])

export const bookmarkedSubjectIds = computed(
  () => new Set(bookmarks.value.map(({ subject_id }) => subject_id)),
)

export async function reloadBookmarks() {
  bookmarks.value = await sendRequest<Bookmark[]>('GET', '/bookmarks')
}

export async function addBookmark(inquiryId: string, highlight: Highlight) {
  await sendRequest<void>('POST', `/inquiries/${inquiryId}/bookmarks`, highlight)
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
    const categoryPath =
      subject.category_id === null
        ? 'Uncategorized'
        : describeCategoryPath(findCategoryPath(overview, subject.category_id))
    const subjects = subjectsByCategory.get(categoryPath) ?? []
    subjectsByCategory.set(categoryPath, [...subjects, { subject, bookmarks: subjectBookmarks }])
  }
  return [...subjectsByCategory]
    .map(([categoryPath, subjects]) => ({ categoryPath, subjects }))
    .sort((first, second) => first.categoryPath.localeCompare(second.categoryPath))
}
