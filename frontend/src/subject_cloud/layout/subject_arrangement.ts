import { rateLikeness } from '../map/relatedness'
import { findGroup, shareTopic, type CloudSubject, type SubjectMap } from '../map/subject_map'
import type { CloudForces } from '../settings/cloud_forces'
import type { GroupRelation } from './group_arrangement'
import { countBridges, type Destination } from './subject_destination'

type Pair = {
  first: Destination
  second: Destination
  attraction: number
  gap: number
}

const mostSteps = 600
const fewestSteps = 200
const mostPairMoves = 1.2e7
const separationSteps = 40
const smallestDistance = 46

export function arrangeSubjects(
  map: SubjectMap,
  destinations: Destination[],
  relations: GroupRelation[],
  forces: CloudForces,
  movableSubjects: ReadonlySet<CloudSubject>,
) {
  const pairs = pairSubjects(map, destinations, relations, forces).filter(
    ({ first, second }) =>
      movableSubjects.has(first.subject) || movableSubjects.has(second.subject),
  )
  const movable = destinations.filter(({ subject }) => movableSubjects.has(subject))
  const steps = Math.max(fewestSteps, Math.min(mostSteps, mostPairMoves / (pairs.length + 1)))
  for (let step = 0; step < steps; step++) {
    for (const destination of movable) {
      pushToDestination(destination, forces)
    }
    for (const pair of pairs) {
      pushPair(pair, forces.spacing)
    }
    const longestMove = 20 * (1 - step / steps) + 0.6
    for (const { subject, push } of movable) {
      const length = Math.hypot(push.x, push.y) || 1
      const share = Math.min(length, longestMove) / length
      subject.home.x += push.x * share
      subject.home.y += push.y * share
    }
  }
  separateSubjects(pairs, movableSubjects)
}

function pairSubjects(
  map: SubjectMap,
  destinations: Destination[],
  relations: GroupRelation[],
  forces: CloudForces,
): Pair[] {
  const ties = new Map(
    relations.flatMap(({ first, second, tie }) => [
      [first.id + second.id, tie],
      [second.id + first.id, tie],
    ]),
  )
  const farBridges = new Map(
    map.subjects.map((subject) => [subject, Math.sqrt(countBridges(subject))]),
  )
  return destinations.flatMap((first, index) =>
    destinations.slice(index + 1).map((second) => {
      const firstSubject = first.subject
      const secondSubject = second.subject
      const areConnected = firstSubject.neighbors.has(secondSubject)
      const areApart = findGroup(firstSubject) !== findGroup(secondSubject)
      const haveSameTopic = firstSubject.mainTopic === secondSubject.mainTopic
      const isBridge = areApart && areConnected
      const tie = areApart
        ? (ties.get(findGroup(firstSubject).id + findGroup(secondSubject).id) ?? 0)
        : 0
      const bridgeCount = Math.max(
        1,
        farBridges.get(firstSubject) ?? 1,
        farBridges.get(secondSubject) ?? 1,
      )

      let affinity = haveSameTopic ? 1 : 0.4
      let distance = haveSameTopic ? 1 : 1.15
      if (isBridge) {
        affinity =
          (2.6 * Math.sqrt(Math.min(firstSubject.breadth, secondSubject.breadth))) / bridgeCount
      } else if (areApart) {
        affinity = 0
        distance = 1.25 + (2.7 * forces.groupPush - 1.25) * (1 - tie)
      }
      if (!areConnected && !shareTopic(firstSubject, secondSubject)) {
        distance *= 1 + (forces.unrelatedPush - 1) * (1 - tie)
      }
      const basicGap = map.isSmall ? 78 : firstSubject.breadth + secondSubject.breadth < 4 ? 72 : 56
      return {
        first,
        second,
        attraction:
          affinity === 0
            ? 0
            : rateLikeness(firstSubject, secondSubject) * forces.relatedPull * affinity,
        gap: basicGap * forces.spacing * distance,
      }
    }),
  )
}

function pushToDestination(
  { subject, point, reach, freedom, push }: Destination,
  { groupHold }: CloudForces,
) {
  const horizontal = point.x - subject.home.x
  const vertical = point.y - subject.home.y
  const distance = Math.hypot(horizontal, vertical) || 1
  const pull = (subject.breadth === 1 ? 0.09 : 0.08) * freedom
  const strength =
    ((distance - reach) * Math.min(0.3, pull * Math.min(1, groupHold ** 0.6))) / distance

  const group = findGroup(subject)
  const toGroupX = group.anchor.x - subject.home.x
  const toGroupY = group.anchor.y - subject.home.y
  const groupDistance = Math.hypot(toGroupX, toGroupY) || 1
  const excess = Math.max(0, groupDistance - group.radius * 0.95 * groupHold ** -0.2)
  const hold = (excess * Math.min(0.45, 0.16 * groupHold)) / groupDistance

  push.x = horizontal * strength + toGroupX * hold
  push.y = vertical * strength + toGroupY * hold
}

function pushPair({ first, second, attraction, gap }: Pair, spacing: number) {
  const horizontal = second.subject.home.x - first.subject.home.x
  const vertical = second.subject.home.y - first.subject.home.y
  const distance = Math.hypot(horizontal, vertical) || 1
  let force = 0
  if (attraction > 0) {
    const restingDistance = (95 * spacing) / Math.sqrt(1 + attraction)
    force += (Math.max(0, distance - restingDistance) * 0.007 * attraction) / distance
  }
  const crowdedDistance = Math.hypot(horizontal / 1.75, vertical * 1.1) || 1
  if (crowdedDistance < gap) {
    force -= ((gap - crowdedDistance) * 0.3) / distance
  }
  first.push.x += horizontal * force
  first.push.y += vertical * force
  second.push.x -= horizontal * force
  second.push.y -= vertical * force
}

function separateSubjects(pairs: Pair[], movableSubjects: ReadonlySet<CloudSubject>) {
  for (let step = 0; step < separationSteps; step++) {
    for (const { first, second } of pairs) {
      const horizontal = second.subject.home.x - first.subject.home.x
      const vertical = second.subject.home.y - first.subject.home.y
      const distance = Math.hypot(horizontal / 1.3, vertical) || 1
      if (distance >= smallestDistance) {
        continue
      }
      const bothMove = movableSubjects.has(first.subject) && movableSubjects.has(second.subject)
      const shift = ((smallestDistance - distance) / distance) * (bothMove ? 0.5 : 1)
      if (movableSubjects.has(first.subject)) {
        first.subject.home.x -= horizontal * shift
        first.subject.home.y -= vertical * shift
      }
      if (movableSubjects.has(second.subject)) {
        second.subject.home.x += horizontal * shift
        second.subject.home.y += vertical * shift
      }
    }
  }
}
