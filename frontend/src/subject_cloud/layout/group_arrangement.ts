import { rateBond } from '../map/relatedness'
import { createFraction, measureDistance, type CloudTopic, type Point } from '../map/subject_map'
import type { CloudForces } from '../settings/cloud_forces'

export type GroupRelation = {
  first: CloudTopic
  second: CloudTopic
  kinship: number
  tie: number
  distance: number
}

export type ScreenShape = 'landscape' | 'portrait'

const attempts = 30
const stepsPerAttempt = 260

export function arrangeGroups(
  groups: CloudTopic[],
  forces: CloudForces,
  screenShape: ScreenShape,
): GroupRelation[] {
  const relations = relateGroups(groups, forces)
  let bestPositions: Point[] = groups.map(() => ({ x: 0, y: 0 }))
  let leastStrain = Infinity
  for (let attempt = 0; attempt < attempts; attempt++) {
    placeOnCircle(groups, attempt, forces.groupPush)
    settleGroups(relations)
    const strain = measureStrain(relations)
    if (strain < leastStrain) {
      leastStrain = strain
      bestPositions = groups.map(({ anchor }) => ({ ...anchor }))
    }
  }
  turnAlong(bestPositions, screenShape).forEach((position, index) => {
    groups[index]!.anchor = position
  })
  return relations
}

export function relateGroups(groups: CloudTopic[], forces: CloudForces): GroupRelation[] {
  const pairs = groups.flatMap((first, index) =>
    groups.slice(index + 1).map((second) => {
      const commonSize = Math.sqrt(first.members.length * second.members.length)
      return { first, second, bond: rateBond(first, second) / commonSize }
    }),
  )
  const strongestBond = Math.max(1e-6, ...pairs.map(({ bond }) => bond))
  const farthest = Math.min(2.4, 0.9 + 0.22 * groups.length) * forces.groupPush
  return pairs.map(({ first, second, bond }) => {
    const kinship = bond / strongestBond
    const tie = Math.min(1, kinship ** 0.8 * forces.groupTie)
    const distance = (first.radius + second.radius) * (0.86 + (farthest - 0.86) * (1 - tie))
    return { first, second, kinship, tie, distance }
  })
}

function placeOnCircle(groups: CloudTopic[], attempt: number, push: number) {
  const order = [...groups].sort(
    (first, second) => createFraction(first.id + attempt) - createFraction(second.id + attempt),
  )
  order.forEach((group, index) => {
    const angle = (index / order.length) * 2 * Math.PI
    group.anchor = { x: Math.cos(angle) * 520 * push, y: Math.sin(angle) * 380 * push }
  })
}

function settleGroups(relations: GroupRelation[]) {
  for (let step = 0; step < stepsPerAttempt; step++) {
    const heat = (1 - step / stepsPerAttempt) * 0.32
    for (const { first, second, kinship, distance } of relations) {
      const horizontal = second.anchor.x - first.anchor.x
      const vertical = second.anchor.y - first.anchor.y
      const current = Math.hypot(horizontal, vertical) || 1
      const strength = current > distance ? 0.08 + 0.92 * kinship * kinship : 0.9
      const shift = ((current - distance) / current) * heat * strength * 0.5
      first.anchor.x += horizontal * shift
      first.anchor.y += vertical * shift
      second.anchor.x -= horizontal * shift
      second.anchor.y -= vertical * shift
    }
  }
}

function measureStrain(relations: GroupRelation[]): number {
  return relations.reduce((sum, { first, second, kinship, distance }) => {
    const deviation = measureDistance(first.anchor, second.anchor) / distance - 1
    const weight = deviation > 0 ? 0.1 + 2.4 * kinship * kinship : 1.2
    return sum + deviation * deviation * weight
  }, 0)
}

function turnAlong(positions: Point[], screenShape: ScreenShape): Point[] {
  const middle = findMiddle(positions)
  let horizontalSpread = 0
  let verticalSpread = 0
  let sharedSpread = 0
  for (const { x, y } of positions) {
    horizontalSpread += (x - middle.x) ** 2
    verticalSpread += (y - middle.y) ** 2
    sharedSpread += (x - middle.x) * (y - middle.y)
  }
  const longestSide = screenShape === 'landscape' ? 0 : Math.PI / 2
  const angle = longestSide - 0.5 * Math.atan2(2 * sharedSpread, horizontalSpread - verticalSpread)
  return positions.map((position) => {
    const x = position.x - middle.x
    const y = position.y - middle.y
    return {
      x: x * Math.cos(angle) - y * Math.sin(angle),
      y: x * Math.sin(angle) + y * Math.cos(angle),
    }
  })
}

export function findMiddle(points: Point[]): Point {
  const count = Math.max(1, points.length)
  return {
    x: points.reduce((sum, { x }) => sum + x, 0) / count,
    y: points.reduce((sum, { y }) => sum + y, 0) / count,
  }
}
