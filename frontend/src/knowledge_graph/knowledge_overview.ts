import { ref } from 'vue'
import { sendRequest } from '../server/request'

export type SubjectConnectionKind = 'prerequisite' | 'explained_by' | 'part_of' | 'related_to'

export type MasteryLevel = 'unfamiliar' | 'learning' | 'familiar' | 'proficient' | 'mastered'

export type Mastery = { level: MasteryLevel; next_review_at: string }

export type SubjectProgress =
  | { status: 'discovered' }
  | { status: 'explored'; inquiry_count: number; mastery: Mastery | null }

export type SubjectOverview = {
  id: string
  title: string
  summary: string
  category_id: string | null
  progress: SubjectProgress
}

export type SubjectConnection = {
  from_subject_id: string
  to_subject_id: string
  kind: SubjectConnectionKind
}

export type Category = { id: string; parent_category_id: string | null; name: string }

export type KnowledgeOverview = {
  subjects: SubjectOverview[]
  connections: SubjectConnection[]
  categories: Category[]
}

export type RelatedSubject = { subject: SubjectOverview; relation: string }

const outgoingRelations: Record<SubjectConnectionKind, string> = {
  prerequisite: 'Understand first',
  explained_by: 'Explained by',
  part_of: 'Part of',
  related_to: 'Related to',
}

const incomingRelations: Record<SubjectConnectionKind, string> = {
  prerequisite: 'Prepares you for',
  explained_by: 'Helps explain',
  part_of: 'Contains',
  related_to: 'Related to',
}

export const masteryDescriptions: Record<MasteryLevel, string> = {
  unfamiliar: 'Unfamiliar',
  learning: 'Learning',
  familiar: 'Familiar',
  proficient: 'Proficient',
  mastered: 'Mastered',
}

export const knowledgeOverview = ref<KnowledgeOverview>()

export async function reloadKnowledgeOverview() {
  knowledgeOverview.value = await sendRequest<KnowledgeOverview>('GET', '/knowledge-overview')
}

export function findCategoryPath(overview: KnowledgeOverview, categoryId: string): Category[] {
  const category = overview.categories.find(({ id }) => id === categoryId)
  if (category === undefined) {
    return []
  }
  return category.parent_category_id === null
    ? [category]
    : [...findCategoryPath(overview, category.parent_category_id), category]
}

export function findRelatedSubjects(
  overview: KnowledgeOverview,
  subjectId: string,
): RelatedSubject[] {
  const subjectsById = new Map(overview.subjects.map((subject) => [subject.id, subject]))
  return overview.connections.flatMap(({ from_subject_id, to_subject_id, kind }) => {
    if (from_subject_id === subjectId) {
      const subject = subjectsById.get(to_subject_id)
      return subject ? [{ subject, relation: outgoingRelations[kind] }] : []
    }
    if (to_subject_id === subjectId) {
      const subject = subjectsById.get(from_subject_id)
      return subject ? [{ subject, relation: incomingRelations[kind] }] : []
    }
    return []
  })
}
