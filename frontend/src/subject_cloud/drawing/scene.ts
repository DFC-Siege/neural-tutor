import type { Camera } from '../interaction/camera'
import type { Highlight } from '../interaction/highlight'
import type { CloudConnection, CloudSubject, CloudTopic, SubjectMap } from '../map/subject_map'
import type { CloudForces } from '../settings/cloud_forces'
import type { CloudColors, TopicColor } from './cloud_colors'
import type { Transitions } from './transitions'

export type Scene = {
  map: SubjectMap
  camera: Camera
  forces: CloudForces
  colors: CloudColors
  highlight: Highlight
  transitions: Transitions
  favoriteSubjectIds: ReadonlySet<string>
  fontFamily: string
}

const radii = { 1: 10, 2: 7, 3: 5 } as const
const mostGroupsWithSubtopicNames = 3

export function findTopicColor({ colors }: Scene, topic: CloudTopic): TopicColor {
  const color = colors.topics.get(topic)
  if (color === undefined) {
    throw new Error('A topic has no color')
  }
  return color
}

export function smoothStep(start: number, end: number, value: number): number {
  const share = Math.max(0, Math.min(1, (value - start) / (end - start)))
  return share * share * (3 - 2 * share)
}

export function measureRadius({ breadth }: CloudSubject, camera: Camera): number {
  return radii[breadth] * Math.min(1, Math.max(0.5, (camera.zoom / 0.65) ** 0.7))
}

export function rateSubtopicDetail({ map, camera }: Pick<Scene, 'map' | 'camera'>): number {
  return map.isSmall && map.groups.length <= mostGroupsWithSubtopicNames
    ? 1
    : smoothStep(1.25, 1.9, camera.nearness)
}

export function rateProminence(
  { map, camera }: Pick<Scene, 'map' | 'camera'>,
  { breadth }: CloudSubject,
): number {
  switch (breadth) {
    case 1:
      return 1
    case 2:
      return Math.max(map.isSmall ? 0.5 : 0, smoothStep(1.15, 1.7, camera.nearness))
    case 3:
      return Math.max(map.isSmall ? 0.32 : 0, smoothStep(1.7, 2.5, camera.nearness))
  }
}

export function findCurveMiddle({ from, to, bend }: CloudConnection) {
  return {
    x: (from.position.x + to.position.x) / 2 - (to.position.y - from.position.y) * bend,
    y: (from.position.y + to.position.y) / 2 + (to.position.x - from.position.x) * bend,
  }
}
