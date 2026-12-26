import type { ElementDefinition } from 'cytoscape'
import { findCategoryPath, type KnowledgeOverview, type SubjectOverview } from './knowledge_overview'

export function buildGraphElements(overview: KnowledgeOverview): ElementDefinition[] {
  const visibleCategories = new Map(
    overview.subjects
      .flatMap(({ category_id }) =>
        category_id === null ? [] : findCategoryPath(overview, category_id),
      )
      .map((category) => [category.id, category]),
  )

  const categoryElements = [...visibleCategories.values()].map((category) => ({
    group: 'nodes' as const,
    classes: 'category',
    data: {
      id: category.id,
      label: category.name,
      ...(category.parent_category_id === null ? {} : { parent: category.parent_category_id }),
    },
  }))
  const connectionElements = overview.connections.map((connection) => ({
    group: 'edges' as const,
    classes: connection.kind,
    data: {
      id: `${connection.from_subject_id}-${connection.to_subject_id}`,
      source: connection.from_subject_id,
      target: connection.to_subject_id,
    },
  }))
  return [...categoryElements, ...overview.subjects.map(buildSubjectElement), ...connectionElements]
}

function buildSubjectElement(subject: SubjectOverview): ElementDefinition {
  return {
    group: 'nodes',
    classes: `subject ${subject.progress.status}`,
    data: {
      id: subject.id,
      label: subject.title,
      ...(subject.category_id === null ? {} : { parent: subject.category_id }),
    },
  }
}
