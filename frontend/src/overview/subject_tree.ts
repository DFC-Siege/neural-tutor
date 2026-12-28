import type {
  Category,
  KnowledgeOverview,
  SubjectOverview,
} from '../knowledge_graph/knowledge_overview'

export type CategoryBranch = {
  category: Category
  branches: CategoryBranch[]
  subjects: SubjectOverview[]
}

export type SubjectTree = { branches: CategoryBranch[]; subjects: SubjectOverview[] }

export function buildSubjectTree(
  overview: KnowledgeOverview,
  searchText: string,
  parentCategoryId: string | null = null,
): SubjectTree {
  const branches = overview.categories
    .filter(({ parent_category_id }) => parent_category_id === parentCategoryId)
    .map((category) => ({ category, ...buildSubjectTree(overview, searchText, category.id) }))
    .filter(({ branches, subjects }) => branches.length + subjects.length > 0)
  const subjects = overview.subjects
    .filter(({ category_ids }) =>
      parentCategoryId === null
        ? category_ids.length === 0
        : category_ids.includes(parentCategoryId),
    )
    .filter(({ title }) => title.toLowerCase().includes(searchText.trim().toLowerCase()))
    .sort((first, second) => first.title.localeCompare(second.title))
  return { branches, subjects }
}

export function findDueSubjects(
  overview: KnowledgeOverview,
  subjectIdsWithDueCards: ReadonlySet<string>,
  now: Date,
): SubjectOverview[] {
  return overview.subjects.filter(
    ({ id, progress }) =>
      subjectIdsWithDueCards.has(id) ||
      (progress.status === 'explored' &&
        progress.mastery !== null &&
        new Date(progress.mastery.next_review_at) <= now),
  )
}
