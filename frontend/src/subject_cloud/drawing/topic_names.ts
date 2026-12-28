import { measureDistance, type CloudTopic, type Point } from '../map/subject_map'
import { createNameBox, isFree, isInside, type Box, type PlacedName } from './name_placement'
import { findTopicColor, rateSubtopicDetail, type Scene } from './scene'

const smallestReadableOpacity = 0.3
const ringDistance = 14
const positionsPerRing = 12
const largestDistanceFromSubject = 48

export function findTopicNames(
  context: CanvasRenderingContext2D,
  scene: Scene,
  takenBoxes: Box[],
): PlacedName[] {
  const { map, camera, fontFamily } = scene
  const names: PlacedName[] = []
  const inOrderOfImportance = [...map.topics].sort(
    (first, second) =>
      Number(isFocused(scene, second)) - Number(isFocused(scene, first)) ||
      second.members.length - first.members.length,
  )
  for (const topic of inOrderOfImportance) {
    const opacity = rateNameOpacity(scene, topic)
    if (opacity < smallestReadableOpacity) {
      continue
    }
    const height = topic.parent === null ? (camera.size.width < 600 ? 17 : 21) : 15
    const font = `700 ${height}px ${fontFamily}`
    context.font = font
    const halfWidth = context.measureText(topic.name).width / 2 + 6
    const position = listPositions(scene, topic).find((candidate) => {
      const box = createNameBox(candidate, halfWidth, height)
      return isInside(box, camera.size) && isFree(box, takenBoxes)
    })
    if (position !== undefined) {
      takenBoxes.push(createNameBox(position, halfWidth, height))
      const underline = findTopicColor(scene, topic).hex
      names.push({ text: topic.name, font, position, opacity, underline })
    }
  }
  return names
}

function isFocused({ highlight }: Scene, topic: CloudTopic): boolean {
  return topic === highlight.topic || (highlight.subject?.topics.includes(topic) ?? false)
}

function rateNameOpacity(scene: Scene, topic: CloudTopic): number {
  const { map, highlight } = scene
  if (isFocused(scene, topic)) {
    return 1
  }
  if (topic.mainMembers.length === 0) {
    return 0
  }
  const detail = rateSubtopicDetail(scene)
  if (topic.parent !== null) {
    const isAlone = topic.mainMembers.length < 2
    const isMuted = highlight.subject !== null || (highlight.topic?.parent ?? null) !== null
    return isAlone || isMuted ? 0 : detail * 0.9
  }
  const hasNamedSubtopics = map.topics.some(
    ({ parent, mainMembers }) => parent === topic && mainMembers.length > 1,
  )
  const opacity = hasNamedSubtopics && detail > 0.5 ? 0 : 0.95 * (1 - detail * 0.5)
  return highlight.leadingGroup === null || highlight.involvedGroups.has(topic)
    ? opacity
    : Math.min(0.35, opacity)
}

function listPositions({ camera }: Scene, topic: CloudTopic): Point[] {
  const subjects = topic.mainMembers.length > 0 ? topic.mainMembers : topic.members
  const places = subjects.map(({ position }) => camera.toScreen(position))
  const center = camera.toScreen(topic.center)
  const largestDistance = topic.parent === null ? 190 : 90
  const positions = [center]
  for (let distance = ringDistance; distance < largestDistance; distance += ringDistance) {
    for (let index = 0; index < positionsPerRing; index++) {
      const angle = (index / positionsPerRing) * 2 * Math.PI
      positions.push({
        x: center.x + Math.cos(angle) * distance * 1.3,
        y: center.y + Math.sin(angle) * distance,
      })
    }
  }
  return positions.filter((position) =>
    places.some((place) => measureDistance(place, position) < largestDistanceFromSubject),
  )
}
