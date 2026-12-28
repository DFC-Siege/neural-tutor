import {
  findGroup,
  findGroupOfTopic,
  shareTopic,
  type CloudSubject,
  type CloudTopic,
  type SubjectMap,
} from '../map/subject_map'

export type CloudSelection =
  | { kind: 'nothing' }
  | { kind: 'subject'; subject: CloudSubject }
  | { kind: 'topic'; topic: CloudTopic }

export type Highlight = {
  subject: CloudSubject | null
  topic: CloudTopic | null
  leadingGroup: CloudTopic | null
  involvedSubjects: ReadonlySet<CloudSubject>
  involvedGroups: ReadonlySet<CloudTopic>
  emphasis: ReadonlyMap<CloudSubject, number> | null
}

const topicEmphasis = 0.62
const secondStepEmphasis = 0.36

export function describeHighlight(
  map: SubjectMap,
  selection: CloudSelection,
  searchText: string,
): Highlight {
  const matching = searchText === '' ? null : findMatchingSubjects(map, searchText)
  switch (selection.kind) {
    case 'nothing':
      return {
        subject: null,
        topic: null,
        leadingGroup: null,
        involvedSubjects: new Set(),
        involvedGroups: new Set(),
        emphasis: matching,
      }
    case 'subject':
      return highlightSubject(map, selection.subject)
    case 'topic': {
      const highlight = highlightTopic(map, selection.topic)
      return matching === null ? highlight : { ...highlight, emphasis: matching }
    }
  }
}

function highlightSubject(map: SubjectMap, subject: CloudSubject): Highlight {
  const leadingGroup = findGroup(subject)
  const involved = map.subjects.filter(
    (other) => other === subject || subject.neighbors.has(other) || shareTopic(other, subject),
  )
  const emphasis = new Map<CloudSubject, number>()
  for (const neighbor of subject.neighbors.keys()) {
    for (const secondStep of neighbor.neighbors.keys()) {
      emphasis.set(secondStep, secondStepEmphasis)
    }
  }
  for (const other of map.subjects) {
    if (shareTopic(other, subject)) {
      emphasis.set(other, topicEmphasis)
    }
  }
  for (const other of [subject, ...subject.neighbors.keys()]) {
    emphasis.set(other, 1)
  }
  return {
    subject,
    topic: null,
    leadingGroup,
    involvedSubjects: new Set(involved),
    involvedGroups: new Set([leadingGroup, ...involved.map(findGroup)]),
    emphasis,
  }
}

function highlightTopic(map: SubjectMap, topic: CloudTopic): Highlight {
  const leadingGroup = findGroupOfTopic(topic)
  const members = new Set(topic.members)
  const involved =
    topic.parent === null
      ? map.subjects.filter(
          (subject) =>
            members.has(subject) ||
            [...subject.neighbors.keys()].some((neighbor) => findGroup(neighbor) === topic),
        )
      : topic.members
  return {
    subject: null,
    topic,
    leadingGroup,
    involvedSubjects: new Set(involved),
    involvedGroups: new Set([leadingGroup, ...involved.map(findGroup)]),
    emphasis: topic.parent === null ? null : new Map(topic.members.map((member) => [member, 1])),
  }
}

function findMatchingSubjects(map: SubjectMap, searchText: string): Map<CloudSubject, number> {
  return new Map(
    map.subjects
      .filter(({ overview }) => overview.title.toLowerCase().includes(searchText))
      .map((subject) => [subject, 1]),
  )
}
