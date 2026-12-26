import { computed, ref } from 'vue'
import {
  findCategoryPath,
  type KnowledgeOverview,
  type SubjectOverview,
} from '../knowledge_graph/knowledge_overview'
import { sendRequest } from '../server/request'

export type Bookmark = { inquiry_id: string; subject_id: string; question: string }

export type BookmarkedSubject = { subject: SubjectOverview; bookmarks: Bookmark[] }

export type BookmarkedCategory = { categoryPath: string; subjects: BookmarkedSubject[] }

export const bookmarks = ref<Bookmark[]>([])

export const bookmarkedInquiryIds = computed(
  () => new Set(bookmarks.value.map(({ inquiry_id }) => inquiry_id)),
)

export const bookmarkedSubjectIds = computed(
  () => new Set(bookmarks.value.map(({ subject_id }) => subject_id)),
)

export async function reloadBookmarks() {
  bookmarks.value = await sendRequest<Bookmark[]>('GET', '/bookmarks')
}

export async function toggleBookmark(inquiryId: string) {
  const method = bookmarkedInquiryIds.value.has(inquiryId) ? 'DELETE' : 'PUT'
  await sendRequest<void>(method, `/inquiries/${inquiryId}/bookmark`)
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
        : findCategoryPath(overview, subject.category_id)
            .map(({ name }) => name)
            .join(' › ')
    const subjects = subjectsByCategory.get(categoryPath) ?? []
    subjectsByCategory.set(categoryPath, [...subjects, { subject, bookmarks: subjectBookmarks }])
  }
  return [...subjectsByCategory]
    .map(([categoryPath, subjects]) => ({ categoryPath, subjects }))
    .sort((first, second) => first.categoryPath.localeCompare(second.categoryPath))
}
