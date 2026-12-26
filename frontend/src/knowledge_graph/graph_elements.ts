import type { ElementDefinition } from 'cytoscape'
import {
  findCategoryPath,
  type Category,
  type KnowledgeOverview,
  type SubjectOverview,
} from './knowledge_overview'

export type GraphMarks = {
  collapsedCategoryIds: ReadonlySet<string>
  favoriteSubjectIds: ReadonlySet<string>
}

type PlacedSubject = { subject: SubjectOverview; visiblePath: Category[]; visibleNodeId: string }

export function buildGraphElements(
  overview: KnowledgeOverview,
  marks: GraphMarks,
): ElementDefinition[] {
  const placedSubjects = overview.subjects.map((subject) =>
    placeSubject(overview, subject, marks.collapsedCategoryIds),
  )
  return [
    ...buildCategoryElements(placedSubjects, marks),
    ...placedSubjects
      .filter(({ subject, visibleNodeId }) => subject.id === visibleNodeId)
      .map(({ subject }) => buildSubjectElement(subject, marks)),
    ...buildConnectionElements(overview, placedSubjects),
  ]
}

function placeSubject(
  overview: KnowledgeOverview,
  subject: SubjectOverview,
  collapsedCategoryIds: ReadonlySet<string>,
): PlacedSubject {
  const path =
    subject.category_id === null ? [] : findCategoryPath(overview, subject.category_id)
  const collapsedIndex = path.findIndex(({ id }) => collapsedCategoryIds.has(id))
  const collapsedCategory = path[collapsedIndex]
  return collapsedCategory === undefined
    ? { subject, visiblePath: path, visibleNodeId: subject.id }
    : {
        subject,
        visiblePath: path.slice(0, collapsedIndex + 1),
        visibleNodeId: collapsedCategory.id,
      }
}

function buildCategoryElements(
  placedSubjects: PlacedSubject[],
  { collapsedCategoryIds, favoriteSubjectIds }: GraphMarks,
): ElementDefinition[] {
  const visibleCategories = new Map(
    placedSubjects.flatMap(({ visiblePath }) =>
      visiblePath.map((category) => [category.id, category]),
    ),
  )
  return [...visibleCategories.values()].map((category) => {
    const hiddenSubjects = placedSubjects.filter(
      ({ visibleNodeId }) => visibleNodeId === category.id,
    )
    const hasHiddenFavorite = hiddenSubjects.some(({ subject }) =>
      favoriteSubjectIds.has(subject.id),
    )
    const isCollapsed = collapsedCategoryIds.has(category.id)
    return {
      group: 'nodes',
      classes: ['category', isCollapsed && 'collapsed', hasHiddenFavorite && 'favorite']
        .filter(Boolean)
        .join(' '),
      data: {
        id: category.id,
        label: isCollapsed
          ? `▸ ${category.name} (${hiddenSubjects.length})`
          : `▾ ${category.name}`,
        ...(category.parent_category_id === null ? {} : { parent: category.parent_category_id }),
      },
    }
  })
}

function buildSubjectElement(
  subject: SubjectOverview,
  { favoriteSubjectIds }: GraphMarks,
): ElementDefinition {
  const isFavorite = favoriteSubjectIds.has(subject.id)
  return {
    group: 'nodes',
    classes: `subject ${subject.progress.status} ${isFavorite ? 'favorite' : ''}`,
    data: {
      id: subject.id,
      label: isFavorite ? `★ ${subject.title}` : subject.title,
      ...(subject.category_id === null ? {} : { parent: subject.category_id }),
    },
  }
}

function buildConnectionElements(
  overview: KnowledgeOverview,
  placedSubjects: PlacedSubject[],
): ElementDefinition[] {
  const visibleNodeIds = new Map(
    placedSubjects.map(({ subject, visibleNodeId }) => [subject.id, visibleNodeId]),
  )
  const connectionElements = overview.connections.flatMap((connection) => {
    const source = visibleNodeIds.get(connection.from_subject_id)
    const target = visibleNodeIds.get(connection.to_subject_id)
    if (source === undefined || target === undefined || source === target) {
      return []
    }
    const id = `${source}-${target}`
    const element: ElementDefinition = {
      group: 'edges',
      classes: connection.kind,
      data: { id, source, target },
    }
    return [[id, element] as const]
  })
  return [...new Map(connectionElements).values()]
}
