import { ref } from 'vue'
import { sendRequest } from '../server/request'
import type { TranslationKey } from '../localization/translate'
import type { TeachingPlace } from './lesson_location'
import type { Mastery } from './mastery'

export type SubjectConnectionKind = 'prerequisite' | 'explained_by' | 'part_of' | 'related_to'

export type SubjectScope = 'broad' | 'medium' | 'narrow'

export type SubjectProgress =
  | { status: 'discovered' }
  | { status: 'taught_elsewhere'; place: TeachingPlace }
  | { status: 'explored'; inquiry_count: number; mastery: Mastery | null }

export type SubjectOverview = {
  id: string
  title: string
  summary: string
  category_ids: string[]
  scope: SubjectScope | null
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

export type RelatedSubject = { subject: SubjectOverview; relation: TranslationKey }

export const outgoingRelations: Record<SubjectConnectionKind, TranslationKey> = {
  prerequisite: 'Understand first',
  explained_by: 'Explained by',
  part_of: 'Part of',
  related_to: 'Related to',
}

const incomingRelations: Record<SubjectConnectionKind, TranslationKey> = {
  prerequisite: 'Prepares you for',
  explained_by: 'Helps explain',
  part_of: 'Contains',
  related_to: 'Related to',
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

export function describeCategoryPath(path: Category[]): string {
  return path.map(({ name }) => name).join(' › ')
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
