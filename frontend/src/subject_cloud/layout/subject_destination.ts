import { createFraction, findGroup, type CloudSubject, type Point } from '../map/subject_map'
import { findMiddle } from './group_arrangement'

const mainTopicShare = 0.72
const reachByBreadth = { 1: 0.08, 2: 0.36, 3: 0.6 } as const
const reachBetweenTopics = 0.42
const freedomOfBridges = { 1: 0.8, 2: 0.5, 3: 0.36 } as const

export type Destination = {
  subject: CloudSubject
  point: Point
  reach: number
  freedom: number
  push: Point
}

export function findDestination(subject: CloudSubject): Destination {
  const { topics, mainTopic, breadth } = subject
  const middle = findMiddle(topics.map(({ anchor }) => anchor))
  const point: Point = {
    x: mainTopic.anchor.x * mainTopicShare + middle.x * (1 - mainTopicShare),
    y: mainTopic.anchor.y * mainTopicShare + middle.y * (1 - mainTopicShare),
  }
  const share = topics.length > 1 ? reachBetweenTopics : reachByBreadth[breadth]
  const freedom = countBridges(subject) > 0 ? freedomOfBridges[breadth] : 1
  return { subject, point, reach: mainTopic.radius * share, freedom, push: { x: 0, y: 0 } }
}

export function findStart(subject: CloudSubject, point: Point, reach: number): Point {
  const angle = createFraction(subject.id) * 2 * Math.PI
  return {
    x: point.x + Math.cos(angle) * (reach + 20),
    y: point.y + Math.sin(angle) * (reach + 20),
  }
}

export function countBridges(subject: CloudSubject): number {
  return [...subject.neighbors.keys()].filter(
    (neighbor) => findGroup(neighbor) !== findGroup(subject),
  ).length
}
