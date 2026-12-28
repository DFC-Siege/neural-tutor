import { updateCenters } from '../layout/cloud_layout'
import type { CloudSubject, SubjectMap } from '../map/subject_map'

const stepInMilliseconds = 4
const mostStepsPerFrame = 6
const homePull = 0.016
const connectionPull = 0.009
const heldPushDistance = 64
const heldPush = 0.035
const restingSpeed = 0.004
const restingDistance = 0.4

export type MotionState = 'moving' | 'resting'

export function moveSubjects(
  map: SubjectMap,
  heldSubject: CloudSubject | null,
  keptSpeed: number,
  elapsedMilliseconds: number,
): MotionState {
  const steps = Math.max(
    1,
    Math.min(mostStepsPerFrame, Math.round(elapsedMilliseconds / stepInMilliseconds)),
  )
  for (let step = 0; step < steps; step++) {
    accelerateSubjects(map, heldSubject)
    for (const subject of map.subjects) {
      if (subject === heldSubject) {
        subject.velocity = { x: 0, y: 0 }
        continue
      }
      subject.velocity.x *= keptSpeed
      subject.velocity.y *= keptSpeed
      subject.position.x += subject.velocity.x
      subject.position.y += subject.velocity.y
    }
  }
  const isMoving = heldSubject !== null || map.subjects.some(isAwayFromRest)
  if (!isMoving) {
    returnHome(map, null)
  }
  updateCenters(map)
  return isMoving ? 'moving' : 'resting'
}

export function returnHome(map: SubjectMap, heldSubject: CloudSubject | null) {
  for (const subject of map.subjects) {
    if (subject !== heldSubject) {
      subject.position = { ...subject.home }
      subject.velocity = { x: 0, y: 0 }
    }
  }
  updateCenters(map)
}

function accelerateSubjects(map: SubjectMap, heldSubject: CloudSubject | null) {
  for (const { position, home, velocity } of map.subjects) {
    velocity.x += (home.x - position.x) * homePull
    velocity.y += (home.y - position.y) * homePull
  }
  for (const { from, to } of map.connections) {
    const x = (to.position.x - to.home.x - from.position.x + from.home.x) * connectionPull
    const y = (to.position.y - to.home.y - from.position.y + from.home.y) * connectionPull
    from.velocity.x += x
    from.velocity.y += y
    to.velocity.x -= x
    to.velocity.y -= y
  }
  if (heldSubject === null) {
    return
  }
  for (const subject of map.subjects) {
    const x = subject.position.x - heldSubject.position.x
    const y = subject.position.y - heldSubject.position.y
    const distance = Math.hypot(x, y) || 1
    if (subject !== heldSubject && distance < heldPushDistance) {
      const push = ((heldPushDistance - distance) * heldPush) / distance
      subject.velocity.x += x * push
      subject.velocity.y += y * push
    }
  }
}

function isAwayFromRest({ position, home, velocity }: CloudSubject): boolean {
  return (
    Math.abs(velocity.x) + Math.abs(velocity.y) > restingSpeed ||
    Math.abs(position.x - home.x) + Math.abs(position.y - home.y) > restingDistance
  )
}
