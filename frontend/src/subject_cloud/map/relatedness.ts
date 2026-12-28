import type { SubjectConnectionKind } from '../../knowledge_graph/knowledge_overview'
import type { CloudSubject, CloudTopic } from './subject_map'

export const connectionPulls: Record<SubjectConnectionKind, number> = {
  prerequisite: 0.8,
  explained_by: 1.2,
  part_of: 1.5,
  related_to: 0.8,
}

export function rateLikeness(first: CloudSubject, second: CloudSubject): number {
  const fromTopics = first.topics
    .filter((topic) => second.topics.includes(topic))
    .reduce((sum, { members }) => sum + 1.3 / Math.log2(1 + members.length), 0)
  let commonNeighbors = 0
  for (const neighbor of first.neighbors.keys()) {
    commonNeighbors += second.neighbors.has(neighbor) ? 1 : 0
  }
  return fromTopics + (first.neighbors.get(second) ?? 0) + Math.min(3, commonNeighbors) * 0.25
}

export function rateBond(first: CloudTopic, second: CloudTopic): number {
  const firstMembers = new Set(first.members)
  const secondMembers = new Set(second.members)
  let bond = 0
  for (const subject of first.members) {
    if (secondMembers.has(subject)) {
      bond += 1
      continue
    }
    for (const [neighbor, pull] of subject.neighbors) {
      bond += secondMembers.has(neighbor) && !firstMembers.has(neighbor) ? pull * 0.8 : 0
    }
  }
  return bond
}
