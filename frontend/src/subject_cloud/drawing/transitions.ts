import type { Highlight } from '../interaction/highlight'
import { rateEnergy } from '../map/knowledge'
import { findGroup, type CloudConnection, type CloudSubject } from '../map/subject_map'
import { rateProminence, type Scene } from './scene'

export type SubjectShine = { opacity: number; involvement: number; energy: number }

export type Transitions = {
  subjects: Map<CloudSubject, SubjectShine>
  connections: Map<CloudConnection, number>
  highlightShare: number
}

const changePerFrame = 0.32
const smallestChange = 0.015

export function createTransitions(): Transitions {
  return { subjects: new Map(), connections: new Map(), highlightShare: 0 }
}

export function findShine({ transitions }: Scene, subject: CloudSubject): SubjectShine {
  return transitions.subjects.get(subject) ?? { opacity: 1, involvement: 0, energy: 0 }
}

export function advanceTransitions(scene: Scene): boolean {
  const { map, highlight, transitions } = scene
  let isChanging = false

  function approach(current: number | undefined, target: number): number {
    if (current === undefined || Math.abs(target - current) < smallestChange) {
      return target
    }
    isChanging = true
    return current + (target - current) * changePerFrame
  }

  for (const subject of map.subjects) {
    const current = transitions.subjects.get(subject)
    const target = chooseShine(highlight, subject)
    transitions.subjects.set(subject, {
      opacity: approach(current?.opacity, target.opacity),
      involvement: approach(current?.involvement ?? 0, target.involvement),
      energy: approach(current?.energy, target.energy),
    })
  }
  for (const connection of map.connections) {
    const target = chooseConnectionOpacity(scene, connection)
    const opacity = approach(transitions.connections.get(connection), target)
    transitions.connections.set(connection, opacity)
  }
  transitions.highlightShare = approach(
    transitions.highlightShare,
    highlight.leadingGroup === null ? 0 : 1,
  )
  return isChanging
}

function chooseShine(highlight: Highlight, subject: CloudSubject): SubjectShine {
  const isInvolved = highlight.involvedSubjects.has(subject)
  const hasLead = highlight.leadingGroup !== null
  const restingEnergy = rateEnergy(subject.overview.progress)
  let opacity = !hasLead || isInvolved ? 1 : 0.4
  if (highlight.emphasis !== null) {
    opacity = highlight.emphasis.get(subject) ?? 0.16
  }
  let energy = restingEnergy
  if (subject === highlight.subject) {
    energy = 1
  } else if (highlight.subject?.neighbors.has(subject)) {
    energy = 0.85
  } else if (hasLead) {
    energy = isInvolved ? restingEnergy * 0.75 + 0.16 : restingEnergy * 0.22
  }
  return { opacity, involvement: isInvolved ? 1 : 0, energy }
}

function chooseConnectionOpacity(scene: Scene, connection: CloudConnection): number {
  const { subject, emphasis, leadingGroup } = scene.highlight
  const { from, to, crossesGroups } = connection
  if (subject !== null && (from === subject || to === subject)) {
    return 0.95
  }
  if (emphasis !== null) {
    const weakest = Math.min(emphasis.get(from) ?? 0.05, emphasis.get(to) ?? 0.05)
    return weakest * (crossesGroups ? 0.7 : 0.45)
  }
  if (crossesGroups && leadingGroup !== null) {
    return findGroup(from) === leadingGroup || findGroup(to) === leadingGroup ? 0.95 : 0.1
  }
  return crossesGroups
    ? 0.62
    : 0.07 + 0.2 * Math.min(rateProminence(scene, from), rateProminence(scene, to))
}
