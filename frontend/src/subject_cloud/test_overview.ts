import type {
  Category,
  KnowledgeOverview,
  SubjectOverview,
} from '../knowledge_graph/knowledge_overview'

const groupNames = ['maths', 'physics', 'music', 'cooking']
const subjectsPerGroup = 9

export function createSubject(id: string, categoryIds: string[]): SubjectOverview {
  return {
    id,
    title: id,
    summary: '',
    category_ids: categoryIds,
    scope: 'medium',
    progress: { status: 'discovered' },
  }
}

export function createOverview(): KnowledgeOverview {
  const categories = groupNames.map((name): Category => ({
    id: name,
    parent_category_id: null,
    name,
  }))
  const subjects = groupNames.flatMap((name) =>
    Array.from({ length: subjectsPerGroup }, (_, index) =>
      createSubject(`${name} ${index}`, [name]),
    ),
  )
  const connections = Array.from({ length: subjectsPerGroup }, (_, index) => ({
    from_subject_id: `maths ${index}`,
    to_subject_id: `physics ${index}`,
    kind: 'explained_by' as const,
  }))
  return { subjects, connections, categories }
}
