import { measureDistance, type CloudSubject, type Point, type SubjectMap } from '../map/subject_map'
import type { Camera } from './camera'

export const largestPressDistance = 20

const narrowestWidthForSideCard = 700
const sideCardWidth = 340
const bottomCardShare = 0.45
const edgeDistance = 60

export function findSubjectAt(map: SubjectMap, camera: Camera, point: Point): CloudSubject | null {
  let nearest: CloudSubject | null = null
  let nearestDistance = largestPressDistance
  for (const subject of map.subjects) {
    const distance = measureDistance(camera.toScreen(subject.position), point)
    if (distance < nearestDistance) {
      nearest = subject
      nearestDistance = distance
    }
  }
  return nearest
}

export function showBesideCard(camera: Camera, subject: CloudSubject, isAnimated: boolean) {
  const { x, y } = camera.toScreen(subject.home)
  const { width, height } = camera.size
  const hasSideCard = width > narrowestWidthForSideCard
  const cardWidth = hasSideCard ? sideCardWidth : 0
  const cardHeight = hasSideCard ? 0 : height * bottomCardShare
  if (
    x < edgeDistance ||
    y < edgeDistance ||
    x > width - edgeDistance - cardWidth ||
    y > height - edgeDistance - cardHeight
  ) {
    camera.centerOn(subject.home, { x: cardWidth / 2, y: cardHeight / 2 }, isAnimated)
  }
}
