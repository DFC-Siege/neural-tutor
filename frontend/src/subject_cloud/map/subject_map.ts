import type {
  Category,
  KnowledgeOverview,
  SubjectConnection,
  SubjectOverview,
} from '../../knowledge_graph/knowledge_overview'
import { chooseGroupCategories } from './group_choice'
import { connectionPulls } from './relatedness'

export type Point = { x: number; y: number }

export type Breadth = 1 | 2 | 3

export type CloudTopic = {
  id: string
  name: string
  parent: CloudTopic | null
  members: CloudSubject[]
  mainMembers: CloudSubject[]
  anchor: Point
  radius: number
  center: Point
  links: SubjectPair[]
}

export type CloudSubject = {
  id: string
  overview: SubjectOverview
  breadth: Breadth
  mainTopic: CloudTopic
  topics: CloudTopic[]
  neighbors: Map<CloudSubject, number>
  home: Point
  position: Point
  velocity: Point
}

export type SubjectPair = [CloudSubject, CloudSubject]

export type CloudConnection = {
  from: CloudSubject
  to: CloudSubject
  kind: SubjectConnection['kind']
  crossesGroups: boolean
  bend: number
}

export type SubjectMap = {
  subjects: CloudSubject[]
  topics: CloudTopic[]
  groups: CloudTopic[]
  connections: CloudConnection[]
  isSmall: boolean
}

const smallMapSize = 40
const curveBend = 0.13
const breadths = { broad: 1, medium: 2, narrow: 3 } as const
const uncategorizedId = 'uncategorized'

export function buildSubjectMap(
  overview: KnowledgeOverview,
  uncategorizedName: string,
): SubjectMap {
  const findTopic = createTopicFinder(overview, uncategorizedName)
  const subjects = overview.subjects.map((subject) => createSubject(subject, findTopic))
  for (const subject of subjects) {
    subject.mainTopic.mainMembers.push(subject)
    subject.mainTopic.parent?.mainMembers.push(subject)
    for (const topic of new Set(subject.topics.flatMap(listWithGroup))) {
      topic.members.push(subject)
    }
  }
  const topics = [...new Set(subjects.flatMap(({ topics }) => topics.flatMap(listWithGroup)))].sort(
    (first, second) => (first.id < second.id ? -1 : 1),
  )
  return {
    subjects,
    topics,
    groups: topics.filter(({ parent }) => parent === null),
    connections: connectSubjects(overview.connections, subjects),
    isSmall: subjects.length < smallMapSize,
  }
}

export function findGroupOfTopic(topic: CloudTopic): CloudTopic {
  return topic.parent ?? topic
}

export function findGroup(subject: CloudSubject): CloudTopic {
  return findGroupOfTopic(subject.mainTopic)
}

export function shareTopic(first: CloudSubject, second: CloudSubject): boolean {
  return first.topics.some((topic) => second.topics.includes(topic))
}

export function measureDistance(first: Point, second: Point): number {
  return Math.hypot(first.x - second.x, first.y - second.y)
}

function listWithGroup(topic: CloudTopic): CloudTopic[] {
  return topic.parent === null ? [topic] : [topic.parent, topic]
}

function createTopicFinder(overview: KnowledgeOverview, uncategorizedName: string) {
  const categoriesById = new Map(overview.categories.map((category) => [category.id, category]))
  const groupIds = chooseGroupCategories(overview)
  const topicsById = new Map<string, CloudTopic>()

  function findOrCreateTopic(
    { id, name }: Pick<Category, 'id' | 'name'>,
    parent: CloudTopic | null,
  ) {
    const topic = topicsById.get(id) ?? createTopic(id, name, parent)
    topicsById.set(id, topic)
    return topic
  }

  return (categoryId: string | undefined): CloudTopic => {
    let category = categoryId === undefined ? undefined : categoriesById.get(categoryId)
    let subtopic: Category | undefined
    while (category && !groupIds.has(category.id) && category.parent_category_id !== null) {
      subtopic = category
      category = categoriesById.get(category.parent_category_id)
    }
    const uncategorized = { id: uncategorizedId, name: uncategorizedName }
    const group = findOrCreateTopic(category ?? uncategorized, null)
    return subtopic === undefined ? group : findOrCreateTopic(subtopic, group)
  }
}

function createTopic(id: string, name: string, parent: CloudTopic | null): CloudTopic {
  return {
    id,
    name,
    parent,
    members: [],
    mainMembers: [],
    anchor: { x: 0, y: 0 },
    radius: 0,
    center: { x: 0, y: 0 },
    links: [],
  }
}

function createSubject(
  overview: SubjectOverview,
  findTopic: (categoryId: string | undefined) => CloudTopic,
): CloudSubject {
  const mainTopic = findTopic(overview.category_ids[0])
  return {
    id: overview.id,
    overview,
    breadth: breadths[overview.scope ?? 'medium'],
    mainTopic,
    topics: [...new Set([mainTopic, ...overview.category_ids.slice(1).map(findTopic)])],
    neighbors: new Map(),
    home: { x: 0, y: 0 },
    position: { x: 0, y: 0 },
    velocity: { x: 0, y: 0 },
  }
}

function connectSubjects(
  connections: SubjectConnection[],
  subjects: CloudSubject[],
): CloudConnection[] {
  const subjectsById = new Map(subjects.map((subject) => [subject.id, subject]))
  return connections.flatMap(({ from_subject_id, to_subject_id, kind }) => {
    const from = subjectsById.get(from_subject_id)
    const to = subjectsById.get(to_subject_id)
    if (from === undefined || to === undefined || from === to) {
      return []
    }
    const pull = connectionPulls[kind]
    from.neighbors.set(to, (from.neighbors.get(to) ?? 0) + pull)
    to.neighbors.set(from, (to.neighbors.get(from) ?? 0) + pull)
    const crossesGroups = findGroup(from) !== findGroup(to)
    const bend = createFraction(from.id + to.id) < 0.5 ? curveBend : -curveBend
    return [{ from, to, kind, crossesGroups, bend }]
  })
}

export function createFraction(seed: string): number {
  let hash = 2166136261
  for (const character of seed) {
    hash = Math.imul(hash ^ character.charCodeAt(0), 16777619)
  }
  return ((hash >>> 0) % 10000) / 10000
}
