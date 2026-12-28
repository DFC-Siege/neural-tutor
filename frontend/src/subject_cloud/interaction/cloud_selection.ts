import type { CloudSubject, CloudTopic, SubjectMap } from '../map/subject_map'

export type CloudSelection =
  | { kind: 'nothing' }
  | { kind: 'subject'; subject: CloudSubject }
  | { kind: 'topic'; topic: CloudTopic }

export const nothing: CloudSelection = { kind: 'nothing' }

export function isSameSelection(first: CloudSelection, second: CloudSelection): boolean {
  switch (first.kind) {
    case 'nothing':
      return second.kind === 'nothing'
    case 'subject':
      return second.kind === 'subject' && first.subject === second.subject
    case 'topic':
      return second.kind === 'topic' && first.topic === second.topic
  }
}

export function chooseVisibleSelection(
  hovered: CloudSelection,
  selected: CloudSelection,
): CloudSelection {
  const hasNarrowSelection =
    selected.kind === 'subject' || (selected.kind === 'topic' && selected.topic.parent !== null)
  return hovered.kind === 'subject' || (hovered.kind === 'topic' && !hasNarrowSelection)
    ? hovered
    : selected
}

export function selectSubject(map: SubjectMap, subjectId: string | null): CloudSelection {
  const subject = map.subjects.find(({ id }) => id === subjectId)
  return subject === undefined ? nothing : { kind: 'subject', subject }
}

export function findInMap(map: SubjectMap, selection: CloudSelection): CloudSelection {
  switch (selection.kind) {
    case 'nothing':
      return nothing
    case 'subject':
      return selectSubject(map, selection.subject.id)
    case 'topic': {
      const topic = map.topics.find(({ id }) => id === selection.topic.id)
      return topic === undefined ? nothing : { kind: 'topic', topic }
    }
  }
}
